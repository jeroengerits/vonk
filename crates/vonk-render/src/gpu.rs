//! Offscreen native GPU rendering for indexed, two-sided triangle lists.
use std::{
    fmt,
    sync::{Arc, mpsc},
    time::Duration,
};
use vonk_math::Matrix4;
use wgpu::util::DeviceExt;

fn wgsl(label: &'static str, source: &'static str) -> wgpu::ShaderModuleDescriptor<'static> {
    wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    }
}

#[derive(Default)]
struct Layers<'a> {
    coverage: &'a [&'a [[u8; 2]]],
    particles: &'a [ParticleDraw],
    world: bool,
}

struct ParticleDraw {
    frame: vonk_particle::Emission,
    rate: u16,
    lifetime: u16,
    seed: u32,
    color: [[u8; 4]; 2],
    motion: [[u32; 4]; 3],
    max_pixels: u16,
}
#[path = "hlod.rs"]
mod hlod;
pub use hlod::{Hlod, HlodStats};
#[path = "film.rs"]
mod film;
pub use film::FilmRenderer;

/// A rejected mesh, unsupported target or native graphics failure.
#[derive(Debug)]
pub struct GpuError(String);
impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GpuError {}
pub(crate) fn error(message: impl fmt::Display) -> GpuError {
    GpuError(message.to_string())
}

/// One triangle primitive paired with its material.
pub struct Surface<M = Material> {
    /// Mesh-local vertices and triangle indices.
    pub mesh: IndexedMesh,
    /// Material used to shade this primitive.
    pub material: M,
}

fn validate_material(base: &Material, pbr: Option<&PbrMaterial>) -> Result<(), GpuError> {
    if base.factor.iter().any(|&v| !v.is_finite() || v < 0.) {
        return Err(error("invalid base color"));
    }
    if let Some(m) = pbr
        && (![m.metallic, m.roughness]
            .into_iter()
            .all(|v| (0.0..=1.0).contains(&v))
            || m.emissive.iter().any(|&v| !v.is_finite() || v < 0.)
            || !m.normal_scale.is_finite())
    {
        return Err(error("invalid PBR factors"));
    }
    Ok(())
}

impl Surface<PbrMaterial> {
    /// Encodes GPU vertex and index bytes, linear factors and decoded RGBA maps.
    ///
    /// # Errors
    /// Rejects invalid material factors or more than `u32::MAX` vertices.
    pub fn cook(&self) -> Result<Vec<u8>, GpuError> {
        let m = &self.material;
        validate_material(&m.base, Some(m))?;
        let mut out = b"VSUR".to_vec();
        out.extend(1u32.to_le_bytes());
        out.extend(
            u32::try_from(self.mesh.vertices.len() / 44)
                .map_err(error)?
                .to_le_bytes(),
        );
        out.extend(self.mesh.count.to_le_bytes());
        out.extend_from_slice(&self.mesh.vertices);
        out.extend_from_slice(&self.mesh.indices);
        for value in m
            .base
            .factor
            .into_iter()
            .chain([m.metallic, m.roughness, m.normal_scale])
            .chain(m.emissive)
        {
            out.extend(value.to_le_bytes());
        }
        for map in [
            &m.base.texture,
            &m.metallic_roughness,
            &m.normal,
            &m.emissive_texture,
        ] {
            let (w, h, bytes) = map
                .as_ref()
                .map(crate::Texture::rgba)
                .unwrap_or((0, 0, &[]));
            out.extend(w.to_le_bytes());
            out.extend(h.to_le_bytes());
            out.extend_from_slice(bytes);
        }
        Ok(out)
    }

    /// Loads a static VSUR v1 primitive without a source model or image decoder.
    ///
    /// # Errors
    /// Rejects unknown formats, invalid geometry, factors or texture extents,
    /// incomplete records and trailing data. Bound the input before loading.
    pub fn from_cooked(mut bytes: &[u8]) -> Result<Self, GpuError> {
        fn take<'a>(
            input: &mut &'a [u8],
            count: usize,
            stride: usize,
        ) -> Result<&'a [u8], GpuError> {
            count
                .checked_mul(stride)
                .and_then(|n| input.split_off(..n))
                .ok_or_else(|| error("invalid cooked length"))
        }
        fn word(input: &mut &[u8]) -> Result<u32, GpuError> {
            Ok(u32::from_le_bytes(
                take(input, 1, 4)?.try_into().map_err(error)?,
            ))
        }
        if take(&mut bytes, 1, 4)? != b"VSUR" || word(&mut bytes)? != 1 {
            return Err(error("unsupported cooked surface"));
        }
        let n = word(&mut bytes)?;
        let count = word(&mut bytes)?;
        let vertices = take(&mut bytes, n as usize, 44)?;
        let indices = take(&mut bytes, count as usize, 4)?;
        if count == 0
            || !count.is_multiple_of(3)
            || indices
                .as_chunks::<4>()
                .0
                .iter()
                .any(|&b| u32::from_le_bytes(b) >= n)
        {
            return Err(error("invalid cooked triangles"));
        }
        for vertex in vertices.as_chunks::<44>().0 {
            let values = vertex.as_chunks::<4>().0;
            if values.iter().any(|&b| !f32::from_le_bytes(b).is_finite()) {
                return Err(error("invalid cooked attribute"));
            }
            let normal_length_squared: f32 = values[6..9]
                .iter()
                .map(|&b| f32::from_le_bytes(b).powi(2))
                .sum();
            if (normal_length_squared - 1.).abs() > 1e-5 {
                return Err(error("invalid cooked normal"));
            }
        }
        let mut scalar = || word(&mut bytes).map(f32::from_bits);
        let factor = [scalar()?, scalar()?, scalar()?];
        let metallic = scalar()?;
        let roughness = scalar()?;
        let normal_scale = scalar()?;
        let emissive = [scalar()?, scalar()?, scalar()?];
        let mut map = || {
            let w = word(&mut bytes)?;
            let h = word(&mut bytes)?;
            if (w, h) == (0, 0) {
                return Ok(None);
            }
            let pixels = (w as usize)
                .checked_mul(h as usize)
                .ok_or_else(|| error("cooked texture overflow"))?;
            crate::Texture::new(w, h, take(&mut bytes, pixels, 4)?.to_vec())
                .map(Some)
                .ok_or_else(|| error("invalid cooked texture"))
        };
        let material = PbrMaterial {
            base: Material {
                factor,
                texture: map()?,
            },
            metallic,
            roughness,
            normal_scale,
            emissive,
            metallic_roughness: map()?,
            normal: map()?,
            emissive_texture: map()?,
        };
        validate_material(&material.base, Some(&material))?;
        if !bytes.is_empty() {
            return Err(error("trailing cooked bytes"));
        }
        Ok(Self {
            mesh: IndexedMesh {
                vertices: vertices.to_vec(),
                indices: indices.to_vec(),
                count,
            },
            material,
        })
    }
}

/// Object-space position and linear RGB vertex color.
#[derive(Debug, Clone, Copy)]
pub struct GpuVertex {
    /// Coordinates before the model-view-projection transform.
    pub position: [f32; 3],
    /// RGB channels interpolated across the face and clamped on output.
    pub color: [f32; 3],
}

/// Vertex carrying object-space illumination and texture attributes.
#[derive(Clone, Copy, Debug)]
pub struct LitVertex {
    /// Position and linear tint.
    pub vertex: GpuVertex,
    /// Nonzero object-space surface normal.
    pub normal: [f32; 3],
    /// Texture coordinates with the origin at top left.
    pub uv: [f32; 2],
}

/// Opaque diffuse material with a linear tint and optional sRGB albedo map.
pub struct Material {
    /// RGB multiplier in linear space.
    pub factor: [f32; 3],
    /// Nearest-filtered RGBA8 texture, repeating in both directions. Alpha is ignored.
    pub texture: Option<crate::Texture>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            factor: [1.; 3],
            texture: None,
        }
    }
}

/// Opaque metallic-roughness surface using glTF channel conventions.
pub struct PbrMaterial {
    /// Linear base factor and optional sRGB albedo.
    pub base: Material,
    /// Metallic multiplier in `[0,1]`.
    pub metallic: f32,
    /// Perceptual roughness multiplier in `[0,1]`.
    pub roughness: f32,
    /// Linear data with roughness in green and metallic in blue.
    pub metallic_roughness: Option<crate::Texture>,
    /// Tangent-space normal map in linear RGB, positive green along increasing V.
    pub normal: Option<crate::Texture>,
    /// Multiplier for the normal's tangent-plane components.
    pub normal_scale: f32,
    /// Light-independent linear RGB emission.
    pub emissive: [f32; 3],
    /// Optional sRGB multiplier for emission.
    pub emissive_texture: Option<crate::Texture>,
}

impl Default for PbrMaterial {
    fn default() -> Self {
        Self {
            base: Material::default(),
            metallic: 0.,
            roughness: 1.,
            metallic_roughness: None,
            normal: None,
            normal_scale: 1.,
            emissive: [0.; 3],
            emissive_texture: None,
        }
    }
}

/// Directional depth projection into a shadow map at output resolution.
#[derive(Clone, Copy, Debug)]
pub struct DirectionalShadow {
    /// Orthographic light projection, with depth increasing away from the light.
    pub projection: Matrix4,
    /// Receiver depth offset in normalized `[0,1]` units.
    pub bias: f32,
}

/// Camera and light in world space for scenes or mesh space for a single mesh.
#[derive(Debug, Clone, Copy)]
pub struct PbrView {
    /// World-to-clip transform for scenes, or mesh-to-clip for [`Gpu3::render_pbr`].
    pub transform: Matrix4,
    /// Camera position used for the specular reflection.
    pub eye: [f32; 3],
    /// Ambient and direct illumination.
    pub light: Lighting,
    /// Optional depth pass for the directional source.
    pub shadow: Option<DirectionalShadow>,
}

/// Linear RGB ambient and directional illumination.
#[derive(Debug, Clone, Copy)]
pub struct Lighting {
    /// Constant light independent of the normal.
    pub ambient: [f32; 3],
    /// Color and strength of the directional source.
    pub directional: [f32; 3],
    /// Nonzero direction from surface to light in the same space as the normals.
    pub to_light: [f32; 3],
}

fn unit(vector: [f32; 3]) -> Result<[f32; 3], GpuError> {
    let length = vector
        .into_iter()
        .map(|x| f64::from(x).powi(2))
        .sum::<f64>()
        .sqrt();
    if length == 0. || !length.is_finite() {
        return Err(error("expected a finite nonzero direction"));
    }
    Ok(vector.map(|x| (f64::from(x) / length) as f32))
}

/// Validated, tightly packed vertex and index data reusable across devices.
pub struct IndexedMesh {
    vertices: Vec<u8>,
    indices: Vec<u8>,
    count: u32,
}

impl IndexedMesh {
    pub(crate) fn vertex_count(&self) -> usize {
        self.vertices.len() / 44
    }
    /// Packs an indexed triangle list for upload.
    ///
    /// # Errors
    /// Rejects empty or incomplete faces, nonfinite attributes, invalid indices
    /// and index counts outside the draw range.
    pub fn new(vertices: Vec<GpuVertex>, indices: Vec<u32>) -> Result<Self, GpuError> {
        Self::pack(
            vertices.into_iter().map(|vertex| LitVertex {
                vertex,
                normal: [0., 0., 1.],
                uv: [0.; 2],
            }),
            indices,
        )
    }

    /// Packs a triangle list with normalized normals and texture coordinates.
    ///
    /// # Errors
    /// Rejects zero normals, nonfinite attributes and invalid triangle indices.
    pub fn lit(vertices: Vec<LitVertex>, indices: Vec<u32>) -> Result<Self, GpuError> {
        Self::pack(vertices.into_iter(), indices)
    }

    fn pack(
        vertices: impl ExactSizeIterator<Item = LitVertex>,
        indices: Vec<u32>,
    ) -> Result<Self, GpuError> {
        let count = u32::try_from(indices.len()).map_err(error)?;
        if count == 0
            || !count.is_multiple_of(3)
            || indices.iter().any(|&i| i as usize >= vertices.len())
        {
            return Err(error("expected complete triangles with valid indices"));
        }
        let mut bytes = Vec::with_capacity(vertices.len() * 44);
        for LitVertex { vertex, normal, uv } in vertices {
            for value in vertex
                .position
                .into_iter()
                .chain(vertex.color)
                .chain(unit(normal)?)
                .chain(uv)
            {
                if !value.is_finite() {
                    return Err(error("nonfinite vertex attribute"));
                }
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        Ok(Self {
            vertices: bytes,
            indices: indices.into_iter().flat_map(u32::to_le_bytes).collect(),
            count,
        })
    }
}

/// Indexed geometry resident on the renderer that uploaded it.
pub struct GpuMesh {
    owner: Arc<()>,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

/// Persistent bind vertices, joint data and one reusable GPU deformation target.
pub struct GpuSkin {
    mesh: GpuMesh,
    palette: wgpu::Buffer,
    pipeline: wgpu::ComputePipeline,
    group: wgpu::BindGroup,
    groups: u32,
    joints: usize,
}

impl Gpu3 {
    /// Uploads the first primitive and allocates one independently animated instance.
    ///
    /// # Errors
    /// Rejects inconsistent vertex counts and device buffer or dispatch limit violations.
    pub fn upload_skin(&self, skin: &crate::Skin) -> Result<GpuSkin, GpuError> {
        self.upload_skin_primitive(skin, 0)
    }

    /// Uploads one primitive in [`crate::Skin::surfaces`] order.
    ///
    /// Pass the same sampled palette to [`Self::skin_mesh`] for each primitive
    /// and pair each resulting mesh with its own surface material.
    ///
    /// # Errors
    /// Rejects missing primitives, inconsistent geometry and device limit violations.
    pub fn upload_skin_primitive(
        &self,
        skin: &crate::Skin,
        index: usize,
    ) -> Result<GpuSkin, GpuError> {
        use wgpu::BufferUsages as U;
        let device = &self.device;
        let limits = device.limits();
        let (surface, influences) = skin.primitive(index)?;
        let source = &surface.mesh;
        let count = influences.len() / 32;
        let groups = u32::try_from(count.div_ceil(64)).map_err(error)?;
        let joints = skin.joints.len();
        let size = joints * 128;
        if source.vertices.len() != count * 44
            || groups > limits.max_compute_workgroups_per_dimension
            || [size, source.vertices.len(), influences.len()]
                .iter()
                .any(|&s| s > limits.max_storage_buffer_binding_size as usize)
            || source.indices.len() as u64 > limits.max_buffer_size
        {
            return Err(error("invalid skin size or device limit exceeded"));
        }
        let upload = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        let allocate = |size: usize, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        let bind = upload(&source.vertices, U::STORAGE);
        let weights = upload(influences, U::STORAGE);
        let palette = allocate(size, U::STORAGE | U::COPY_DST);
        let mesh = GpuMesh {
            owner: self.owner.clone(),
            vertices: allocate(source.vertices.len(), U::VERTEX | U::STORAGE),
            indices: upload(&source.indices, U::INDEX),
            count: source.count,
        };
        let shader = device.create_shader_module(wgsl("skin.wgsl", vonk_shader::SKIN));
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("joint deformation"),
            layout: None,
            module: &shader,
            entry_point: Some("deform"),
            compilation_options: Default::default(),
            cache: None,
        });
        let entries = [
            (0, &bind),
            (1, &weights),
            (2, &palette),
            (3, &mesh.vertices),
        ]
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        });
        Ok(GpuSkin {
            mesh,
            palette,
            pipeline,
            group,
            groups,
            joints,
        })
    }

    /// Deforms bind vertices on the GPU for the next scene and shadow draws.
    ///
    /// Pass the palette from [`crate::Skin::pose`]. Reuse the returned mesh for
    /// instances sharing a pose. Upload a separate target for a different pose.
    ///
    /// # Errors
    /// Rejects foreign devices, wrong joint counts, nonfinite, projective or singular matrices.
    pub fn skin_mesh<'a>(
        &self,
        skin: &'a mut GpuSkin,
        pose: &[Matrix4],
    ) -> Result<&'a GpuMesh, GpuError> {
        if !Arc::ptr_eq(&self.owner, &skin.mesh.owner) || pose.len() != skin.joints {
            return Err(error("incompatible skin or palette"));
        }
        let mut bytes = Vec::with_capacity(pose.len() * 128);
        for &matrix in pose {
            if !matrix.is_finite() || matrix.rows[3] != Matrix4::IDENTITY.rows[3] {
                return Err(error("expected affine joint"));
            }
            let inverse = matrix
                .try_inverse()
                .ok_or_else(|| error("singular joint"))?;
            for col in matrix.transpose().rows.into_iter().chain(inverse.rows) {
                for x in col.to_array() {
                    bytes.extend(x.to_le_bytes());
                }
            }
        }
        self.queue.write_buffer(&skin.palette, 0, &bytes);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&skin.pipeline);
            pass.set_bind_group(0, &skin.group, &[]);
            pass.dispatch_workgroups(skin.groups, 1, 1);
        }
        self.queue.submit([encoder.finish()]);
        Ok(&skin.mesh)
    }
}

/// A world-space hemispherical light probe with a spherical radiance source.
#[derive(Clone, Copy, Debug, Default)]
pub struct LightProbe {
    /// Linear RGB above the horizon.
    pub sky: [f32; 3],
    /// Linear RGB below the horizon.
    pub ground: [f32; 3],
    /// World position of the source, independent of camera visibility.
    pub center: [f32; 3],
    /// World radius. Zero disables the source.
    pub radius: f32,
    /// Linear source radiance.
    pub radiance: [f32; 3],
    /// Fraction of light transmitted through a thin dielectric, in 0..=1.
    pub transmission: f32,
}

/// A renderer-local snapshot of material factors, sampler and texture views.
pub struct GpuMaterial {
    /// Optional indirect lighting, reflection and thin glass environment.
    pub probe: Option<LightProbe>,
    /// Enables a smooth dielectric top layer under direct PBR lighting. Disabled on upload.
    pub clear_coat: bool,
    owner: Arc<()>,
    factor: [f32; 3],
    texture: wgpu::TextureView,
    sampler: wgpu::Sampler,
    maps: Option<[wgpu::TextureView; 3]>,
    emissive: [f32; 3],
    surface: [f32; 4],
}

/// A single indexed draw per pass, sharing a mesh and material across instances.
pub struct GpuBatch<'a> {
    /// Persistent vertex and index buffers.
    pub mesh: &'a GpuMesh,
    /// Persistent PBR material shared by this batch.
    pub material: &'a GpuMaterial,
    /// Invertible affine local-to-world transforms. An empty slice draws nothing.
    pub transforms: &'a [Matrix4],
}

struct Prepared<'a> {
    mesh: &'a GpuMesh,
    instances: wgpu::Buffer,
    count: u32,
    bindings: wgpu::BindGroup,
    maps: Option<wgpu::BindGroup>,
    shadow: Option<wgpu::BindGroup>,
}

impl Prepared<'_> {
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.mesh.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.mesh.count, 0, 0..self.count);
    }
}

/// Exponential distance fog in linear scene space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fog {
    /// Horizon radiance in the half-float range, also used to clear the sky.
    pub color: [f32; 3],
    /// Nonnegative extinction per world unit. Zero disables fog and sky.
    pub density: f32,
}

/// Optional screen-space controls for [`Gpu3::render_lens`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lens {
    /// Smooth high-contrast edges with a spatial filter.
    pub edge_aa: bool,
    /// Projected depth in 0..=1 that remains sharp, or `None` for all depths.
    pub focus_depth: Option<f32>,
}

/// Linear lighting controls for [`Gpu3::render_hdr`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hdr {
    /// Multiplier before Reinhard tone mapping, greater than zero and at most 64.
    pub exposure: f32,
    /// Glow from channels above unit intensity, from zero to four.
    pub bloom: f32,
    /// Screen-space ambient occlusion strength, from zero to one.
    pub occlusion: f32,
}
impl Default for Hdr {
    fn default() -> Self {
        Self {
            exposure: 1.,
            bloom: 0.25,
            occlusion: 0.8,
        }
    }
}

/// An offscreen RGBA8 renderer with a reusable pipeline and 32-bit depth target.
pub struct Gpu3 {
    owner: Arc<()>,
    adapter: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    physical: wgpu::RenderPipeline,
    hdr: wgpu::RenderPipeline,
    resolve: wgpu::RenderPipeline,
    particles: std::sync::OnceLock<wgpu::RenderPipeline>,
    world_particles: std::sync::OnceLock<wgpu::RenderPipeline>,
    layers: std::sync::OnceLock<[wgpu::TextureView; 2]>,
    shadow: wgpu::RenderPipeline,
    faded_shadow: wgpu::RenderPipeline,
    shadow_map: wgpu::TextureView,
    color: wgpu::Texture,
    depth: wgpu::Texture,
    stride: u32,
}

fn open_target(
    width: u32,
    height: u32,
) -> Result<(String, wgpu::Device, wgpu::Queue, u32), GpuError> {
    if width == 0 || height == 0 {
        return Err(error("empty GPU target"));
    }
    let instance = wgpu::Instance::default();
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .map_err(error)?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
        ..Default::default()
    }))
    .map_err(error)?;
    let limits = device.limits();
    if width.max(height) > limits.max_texture_dimension_2d {
        return Err(error("target exceeds device dimensions"));
    }
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let stride = (width * 4).div_ceil(align) * align;
    if u64::from(stride) * u64::from(height) > limits.max_buffer_size {
        return Err(error("target exceeds readback limit"));
    }
    Ok((adapter.get_info().name, device, queue, stride))
}

impl Gpu3 {
    /// Opens a native adapter without creating a window.
    ///
    /// # Errors
    /// Fails for zero or unsupported dimensions, missing adapters and device creation errors.
    pub fn new(width: u32, height: u32) -> Result<Self, GpuError> {
        let (adapter, device, queue, stride) = open_target(width, height)?;
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let color = target(
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let depth = target(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let shader = device.create_shader_module(wgsl("mesh.wgsl", vonk_shader::MESH));
        let shadow_map = target(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let make_pipeline = |vertex: &str, fragment: Option<&str>| {
            let targets = if fragment == Some("shadow_coverage") {
                Vec::new()
            } else if fragment == Some("hdr") {
                vec![Some(wgpu::TextureFormat::Rgba16Float.into()); 2]
            } else {
                vec![Some(color.format().into())]
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Vonk indexed triangles"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(vertex),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 44,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32x2],
                }),Some(wgpu::VertexBufferLayout {
                    array_stride:112,
                    step_mode:wgpu::VertexStepMode::Instance,
                    attributes:&wgpu::vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4,8=>Float32x4,9=>Float32x4,10=>Float32x4],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth.format(),
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: fragment.map(|name|wgpu::FragmentState {
                module: &shader,
                entry_point: Some(name),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
        };
        let pipeline = make_pipeline("vertex", Some("fragment"));
        let physical = make_pipeline("vertex", Some("physical"));
        let hdr = make_pipeline("vertex", Some("hdr"));
        let post = device.create_shader_module(wgsl("post.wgsl", vonk_shader::POST));
        let resolve = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HDR resolve"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &post,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &post,
                entry_point: Some("resolve"),
                targets: &[Some(color.format().into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let shadow = make_pipeline("light_vertex", None);
        let faded_shadow = make_pipeline("faded_light_vertex", Some("shadow_coverage"));
        Ok(Self {
            adapter,
            owner: Arc::new(()),
            shadow_map,
            device,
            queue,
            pipeline,
            physical,
            hdr,
            resolve,
            particles: Default::default(),
            world_particles: Default::default(),
            layers: Default::default(),
            shadow,
            faded_shadow,
            color,
            depth,
            stride,
        })
    }

    /// Identifies the selected graphics adapter for diagnostics.
    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }

    /// Draws against opaque black and synchronously returns tightly packed top-down RGBA8.
    ///
    /// Pass `projection * view * model`. Depth clears to one; strictly smaller
    /// depth wins, so the first fragment wins ties and the far plane is excluded.
    ///
    /// # Errors
    /// Returns an error for nonfinite transforms, oversized buffers or failed readback.
    pub fn render(&self, mesh: &IndexedMesh, transform: Matrix4) -> Result<Vec<u8>, GpuError> {
        self.render_lit(
            mesh,
            transform,
            &Material::default(),
            Lighting {
                ambient: [1.; 3],
                directional: [0.; 3],
                to_light: [0., 0., 1.],
            },
        )
    }

    /// Draws an opaque mesh with interpolated normals, linear ambient and directional light.
    ///
    /// The transform affects positions only. Supply light direction in mesh space.
    /// Returns linear RGBA8 pixels in the same order as [`Self::render`].
    ///
    /// # Errors
    /// Also rejects invalid light directions, negative or nonfinite intensities and
    /// textures exceeding the device limits.
    pub fn render_lit(
        &self,
        mesh: &IndexedMesh,
        transform: Matrix4,
        material: &Material,
        light: Lighting,
    ) -> Result<Vec<u8>, GpuError> {
        let mesh = self.upload_mesh(mesh)?;
        let material = self.material(material, None)?;
        self.draw(
            &[GpuBatch {
                mesh: &mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            PbrView {
                transform,
                light,
                eye: [0.; 3],
                shadow: None,
            },
            &self.pipeline,
            None,
            None,
            Layers::default(),
        )
    }

    /// Renders one indexed mesh with GGX direct lighting and optional self-shadowing.
    ///
    /// Normals use a derivative tangent frame. Output is linear RGBA8.
    ///
    /// # Errors
    /// Rejects invalid factors, nonfinite view parameters and the same resource
    /// and readback failures as [`Self::render_lit`].
    pub fn render_pbr(
        &self,
        mesh: &IndexedMesh,
        material: &PbrMaterial,
        view: PbrView,
    ) -> Result<Vec<u8>, GpuError> {
        let mesh = self.upload_mesh(mesh)?;
        let material = self.upload_material(material)?;
        self.render_scene(
            &[GpuBatch {
                mesh: &mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            view,
        )
    }

    /// Uploads immutable mesh buffers once for repeated scene draws.
    ///
    /// # Errors
    /// Rejects buffers larger than this device supports.
    pub fn upload_mesh(&self, mesh: &IndexedMesh) -> Result<GpuMesh, GpuError> {
        let device = &self.device;
        let limit = device.limits().max_buffer_size;
        if mesh.vertices.len() as u64 > limit || mesh.indices.len() as u64 > limit {
            return Err(error("mesh exceeds device buffer limit"));
        }
        let upload = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        Ok(GpuMesh {
            owner: self.owner.clone(),
            vertices: upload(&mesh.vertices, wgpu::BufferUsages::VERTEX),
            indices: upload(&mesh.indices, wgpu::BufferUsages::INDEX),
            count: mesh.count,
        })
    }

    /// Uploads a snapshot of all PBR textures and factors to this renderer.
    ///
    /// # Errors
    /// Rejects unsupported texture sizes and invalid material factors.
    pub fn upload_material(&self, m: &PbrMaterial) -> Result<GpuMaterial, GpuError> {
        self.material(&m.base, Some(m))
    }

    fn material(
        &self,
        material: &Material,
        pbr: Option<&PbrMaterial>,
    ) -> Result<GpuMaterial, GpuError> {
        let device = &self.device;
        validate_material(material, pbr)?;
        let map = |input: Option<&crate::Texture>, format| -> Result<wgpu::TextureView, GpuError> {
            let (width, height, rgba) =
                input.map(crate::Texture::rgba).unwrap_or((1, 1, &[255; 4]));
            if width.max(height) > device.limits().max_texture_dimension_2d {
                return Err(error("material texture exceeds device limit"));
            }
            let texture = device.create_texture_with_data(
                &self.queue,
                &wgpu::TextureDescriptor {
                    label: Some("material map"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                },
                wgpu::util::TextureDataOrder::LayerMajor,
                rgba,
            );
            Ok(texture.create_view(&Default::default()))
        };
        let texture = map(
            material.texture.as_ref(),
            wgpu::TextureFormat::Rgba8UnormSrgb,
        )?;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            ..Default::default()
        });
        let maps = if let Some(m) = pbr {
            Some([
                map(
                    m.metallic_roughness.as_ref(),
                    wgpu::TextureFormat::Rgba8Unorm,
                )?,
                map(m.normal.as_ref(), wgpu::TextureFormat::Rgba8Unorm)?,
                map(
                    m.emissive_texture.as_ref(),
                    wgpu::TextureFormat::Rgba8UnormSrgb,
                )?,
            ])
        } else {
            None
        };
        Ok(GpuMaterial {
            clear_coat: false,
            probe: None,
            owner: self.owner.clone(),
            factor: material.factor,
            texture,
            sampler,
            maps,
            emissive: pbr.map_or([0.; 3], |m| m.emissive),
            surface: pbr.map_or([0.; 4], |m| {
                [
                    m.metallic,
                    m.roughness,
                    m.normal_scale,
                    f32::from(m.normal.is_some()),
                ]
            }),
        })
    }

    /// Draws persistent batches into one color target with a shared directional shadow map.
    ///
    /// Supply world-space lighting and eye, world-to-clip camera and light matrices.
    /// All batches cast and receive shadows when enabled. Equal depths keep the first draw.
    ///
    /// # Errors
    /// Rejects foreign resources, singular or non-affine models, invalid views,
    /// oversized instance buffers and failed readback.
    pub fn render_scene(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
    ) -> Result<Vec<u8>, GpuError> {
        self.draw(batches, view, &self.physical, None, None, Layers::default())
    }

    /// Renders batches with independent 8×8 coverage masks per instance.
    ///
    /// Supply one slice per batch. An empty slice keeps the entire batch visible.
    /// Otherwise each transform takes one half-open rank interval in `0..64`.
    /// Use `[0, split]` and `[split, 64]` to partition overlapping geometry.
    /// Directional shadows apply the same intervals in shadow-map texels.
    ///
    /// # Errors
    /// Rejects mismatched counts, invalid intervals and scene errors.
    pub fn render_faded(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        coverage: &[&[[u8; 2]]],
    ) -> Result<Vec<u8>, GpuError> {
        if coverage.len() != batches.len()
            || coverage.iter().zip(batches).any(|(masks, batch)| {
                (!masks.is_empty() && masks.len() != batch.transforms.len())
                    || masks.iter().any(|&[lo, hi]| lo > hi || hi > 64)
            })
        {
            return Err(error("expected valid coverage intervals for each instance"));
        }
        self.draw(
            batches,
            view,
            &self.physical,
            None,
            None,
            Layers {
                coverage,
                ..Default::default()
            },
        )
    }

    /// Composites screen-space emitters over a lit scene at an absolute 60 Hz tick.
    ///
    /// The GPU evaluates each instance, blending oldest first in emitter order.
    /// No scene depth test is applied to particles.
    ///
    /// # Errors
    /// Returns scene errors, invalid emitter settings, or a frame budget error
    /// above 256 emitters, 65,536 instances or 64 Mi pixels of potential coverage.
    pub fn render_particles(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        emitters: &[crate::Emitter],
        tick: u64,
    ) -> Result<Vec<u8>, GpuError> {
        self.particle_scene(
            batches,
            view,
            false,
            emitters.iter().map(|e| {
                Some(ParticleDraw {
                    frame: e.frame(tick)?,
                    rate: e.rate,
                    lifetime: e.lifetime,
                    seed: e.seed,
                    color: e.color,
                    motion: [
                        [
                            e.origin[0],
                            e.origin[1],
                            e.velocity[0].into(),
                            e.velocity[1].into(),
                        ]
                        .map(i32::cast_unsigned),
                        [e.spread[0], e.spread[1], e.size[0], e.size[1]].map(u32::from),
                        [0; 4],
                    ],
                    max_pixels: e.size[0].max(e.size[1]),
                })
            }),
        )
    }

    /// Projects world-space billboards and tests them against opaque scene depth.
    ///
    /// Each square faces the camera, with its projected size capped by the emitter.
    /// Equal depths keep the scene. Particles blend oldest first in emitter order
    /// without writing depth. Supply the same world-to-clip view as [`Self::render_scene`].
    ///
    /// # Errors
    /// Rejects invalid emitters and scene inputs, more than 256 emitters or
    /// 65,536 instances, or over 64 Mi pixels at the configured pixel caps.
    pub fn render_world_particles(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        emitters: &[crate::WorldEmitter],
        tick: u64,
    ) -> Result<Vec<u8>, GpuError> {
        let packed = |[x, y, z]: [f32; 3], w: f32| [x, y, z, w].map(f32::to_bits);
        self.particle_scene(
            batches,
            view,
            true,
            emitters.iter().map(|e| {
                Some(ParticleDraw {
                    frame: e.frame(tick)?,
                    rate: e.rate,
                    lifetime: e.lifetime,
                    seed: e.seed,
                    color: e.color,
                    motion: [
                        packed(e.origin, e.size[0]),
                        packed(e.velocity, e.size[1]),
                        packed(e.spread, f32::from(e.max_pixels)),
                    ],
                    max_pixels: e.max_pixels,
                })
            }),
        )
    }

    fn particle_scene(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        world: bool,
        emitters: impl ExactSizeIterator<Item = Option<ParticleDraw>>,
    ) -> Result<Vec<u8>, GpuError> {
        if emitters.len() > 256 {
            return Err(error("too many emitters"));
        }
        let mut particles = Vec::with_capacity(emitters.len());
        let mut instances = 0;
        let mut pixels = 0_u64;
        for e in emitters {
            let e = e.ok_or_else(|| error("invalid particle emitter"))?;
            let frame = e.frame;
            if frame.count == 0 {
                continue;
            }
            instances += frame.count;
            pixels += u64::from(frame.count) * u64::from(e.max_pixels).pow(2);
            if instances > 65_536 || pixels > 64 * 1024 * 1024 {
                return Err(error("particle frame exceeds budget"));
            }
            particles.push(e);
        }
        self.draw(
            batches,
            view,
            &self.physical,
            None,
            None,
            Layers {
                particles: &particles,
                world,
                ..Default::default()
            },
        )
    }

    fn overlay(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        display: &wgpu::TextureView,
        particles: &[ParticleDraw],
        depth: Option<&wgpu::TextureView>,
        transform: &[u8],
    ) {
        let device = &self.device;
        let (cache, entry) = if depth.is_some() {
            (&self.world_particles, "world_particle")
        } else {
            (&self.particles, "particle")
        };
        let pipeline = cache.get_or_init(|| {
            let shader =
                device.create_shader_module(wgsl("particles.wgsl", vonk_shader::PARTICLES));
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(entry),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("shade"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.color.format(),
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: depth.map(|_| wgpu::DepthStencilState {
                    format: self.depth.format(),
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: depth.map(|view| wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: None,
                stencil_ops: None,
            }),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: display,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        let layout = pipeline.get_bind_group_layout(0);
        for e in particles {
            let frame = e.frame;
            let words = [
                [
                    self.color.width(),
                    self.color.height(),
                    e.rate.into(),
                    e.lifetime.into(),
                ],
                [frame.count, frame.phase, frame.births, e.seed],
                e.motion[0],
                e.motion[1],
                e.color[0].map(u32::from),
                e.color[1].map(u32::from),
                e.motion[2],
            ];
            let data = words.map(|row| row.map(u32::to_le_bytes));
            let mut uniform = [0; 176];
            uniform[..112].copy_from_slice(data.as_flattened().as_flattened());
            uniform[112..].copy_from_slice(transform);
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: &uniform,
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..6, 0..frame.count);
        }
    }

    /// Renders the same pixels as [`Self::render_scene`] and times the main color pass.
    ///
    /// Returns `None` for unavailable or invalid device timestamps. The duration
    /// excludes shadow rendering, CPU submission, pixel copies and readback.
    ///
    /// # Errors
    /// Returns the same validation and device errors as [`Self::render_scene`].
    pub fn render_profiled(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
    ) -> Result<(Vec<u8>, Option<Duration>), GpuError> {
        let mut elapsed = None;
        let pixels = self.draw(
            batches,
            view,
            &self.physical,
            None,
            Some(&mut elapsed),
            Layers::default(),
        )?;
        Ok((pixels, elapsed))
    }

    /// Renders linear half-float lighting and returns tone-mapped sRGB RGBA8 pixels.
    ///
    /// Occlusion affects ambient light only. Bloom samples the unoccluded scene
    /// before exposure. Two intermediate textures are retained after first use.
    ///
    /// # Errors
    /// Rejects nonfinite or out-of-range controls and propagates [`Self::render_scene`] errors.
    pub fn render_hdr(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        settings: Hdr,
    ) -> Result<Vec<u8>, GpuError> {
        self.render_fog(batches, view, settings, Fog::default())
    }

    /// Renders HDR batches with fog measured from [`PbrView::eye`] in world space.
    ///
    /// # Errors
    /// Rejects negative or nonfinite fog, colors above 65504 and invalid HDR scenes.
    pub fn render_fog(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        settings: Hdr,
        fog: Fog,
    ) -> Result<Vec<u8>, GpuError> {
        self.render_lens(batches, view, settings, fog, Lens::default())
    }

    /// Renders tone-mapped sRGB RGBA8 with optional depth blur and edge smoothing.
    ///
    /// # Errors
    /// Rejects invalid projected focus depths and propagates HDR and fog errors.
    pub fn render_lens(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        settings: Hdr,
        fog: Fog,
        lens: Lens,
    ) -> Result<Vec<u8>, GpuError> {
        if lens.focus_depth.is_some_and(|z| !(0.0..=1.0).contains(&z)) {
            return Err(error("invalid focus depth"));
        }
        if !fog.density.is_finite()
            || fog.density < 0.
            || !fog.color.iter().all(|v| (0.0..=65504.).contains(v))
        {
            return Err(error("invalid fog"));
        }
        if !(settings.exposure > 0. && settings.exposure <= 64.)
            || !(0.0..=4.).contains(&settings.bloom)
            || !(0.0..=1.).contains(&settings.occlusion)
        {
            return Err(error("invalid HDR controls"));
        }
        self.draw(
            batches,
            view,
            &self.hdr,
            Some((settings, fog, lens)),
            None,
            Layers::default(),
        )
    }

    fn draw(
        &self,
        batches: &[GpuBatch<'_>],
        view: PbrView,
        pipeline: &wgpu::RenderPipeline,
        post: Option<(Hdr, Fog, Lens)>,
        timing: Option<&mut Option<Duration>>,
        Layers {
            coverage,
            particles,
            world,
        }: Layers<'_>,
    ) -> Result<Vec<u8>, GpuError> {
        let device = &self.device;
        let light_projection = view.shadow.map_or(Matrix4::IDENTITY, |s| s.projection);
        let shadow_pipeline = if coverage.is_empty() {
            &self.shadow
        } else {
            &self.faded_shadow
        };
        let bias = view.shadow.map_or(0., |s| s.bias);
        if !(0.0..=1.0).contains(&bias) || !view.eye.iter().all(|v| v.is_finite()) {
            return Err(error("invalid camera or shadow bias"));
        }
        let mut matrix = [0u8; 320];
        let fog = post.map_or(Fog::default(), |(_, f, _)| f);
        let [r, g, b] = fog.color;
        matrix[240..256]
            .copy_from_slice([r, g, b, fog.density].map(f32::to_le_bytes).as_flattened());
        for (offset, values) in [
            (80, view.light.ambient),
            (96, view.light.directional),
            (112, unit(view.light.to_light)?),
            (192, view.eye),
        ] {
            for (j, value) in values.into_iter().enumerate() {
                if !value.is_finite() || (offset < 112 && value < 0.) {
                    return Err(error("invalid lighting"));
                }
                let i = offset + j * 4;
                matrix[i..i + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        matrix[204..208].copy_from_slice(&bias.to_le_bytes());
        matrix[220..224].copy_from_slice(&f32::from(view.shadow.is_some()).to_le_bytes());
        for (start, projection) in [(0, view.transform), (128, light_projection)] {
            for (r, row) in projection.rows.iter().enumerate() {
                for (c, value) in [row.x, row.y, row.z, row.w].into_iter().enumerate() {
                    if !value.is_finite() {
                        return Err(error("nonfinite transform"));
                    }
                    // WGSL uniforms store matrix columns contiguously.
                    let offset = start + (4 * c + r) * 4;
                    matrix[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
                }
            }
        }
        let upload = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        let mut prepared = Vec::new();
        for (index, batch) in batches.iter().enumerate() {
            let masks = coverage.get(index).copied().unwrap_or_default();
            let mesh = batch.mesh;
            let material = batch.material;
            if !Arc::ptr_eq(&self.owner, &mesh.owner) || !Arc::ptr_eq(&self.owner, &material.owner)
            {
                return Err(error("resource belongs to another renderer"));
            }
            if batch.transforms.is_empty() {
                continue;
            }
            let count = u32::try_from(batch.transforms.len()).map_err(error)?;
            if u64::from(count) * 112 > device.limits().max_buffer_size {
                return Err(error("instance buffer exceeds device limit"));
            }
            let mut data = Vec::with_capacity(count as usize * 112);
            for (instance, &model) in batch.transforms.iter().enumerate() {
                if model.rows[3] != Matrix4::IDENTITY.rows[3] {
                    return Err(error("instance transform must be affine"));
                }
                let inverse = model
                    .try_inverse()
                    .ok_or_else(|| error("singular model transform"))?;
                // The normal matrix uses only xyz, leaving two padding lanes for fade ranks.
                let [lo, hi] = masks.get(instance).copied().unwrap_or([0, 64]);
                let mut normals = inverse.rows;
                normals[0].w = f32::from(lo);
                normals[1].w = f32::from(hi);
                for row in model
                    .transpose()
                    .rows
                    .into_iter()
                    .chain(normals.into_iter().take(3))
                {
                    for value in [row.x, row.y, row.z, row.w] {
                        if !value.is_finite() {
                            return Err(error("nonfinite model transform"));
                        }
                        data.extend_from_slice(&value.to_le_bytes());
                    }
                }
            }
            let instances = upload(&data, wgpu::BufferUsages::VERTEX);
            matrix[76..80].copy_from_slice(&f32::from(material.clear_coat).to_le_bytes());
            let probe = material.probe.unwrap_or_default();
            if !probe.center.iter().all(|v| v.is_finite())
                || !(0.0..=1.0).contains(&probe.transmission)
                || !probe
                    .sky
                    .into_iter()
                    .chain(probe.ground)
                    .chain(probe.radiance)
                    .chain([probe.radius])
                    .all(|v| v.is_finite() && v >= 0.)
            {
                return Err(error("invalid light probe"));
            }
            for (start, values) in [
                (64, &material.factor[..]),
                (208, &material.emissive[..]),
                (224, &material.surface[..]),
                (256, &probe.sky[..]),
                (268, &[f32::from(material.probe.is_some())][..]),
                (272, &probe.ground[..]),
                (284, &[probe.transmission][..]),
                (288, &probe.center[..]),
                (300, &[probe.radius][..]),
                (304, &probe.radiance[..]),
            ] {
                for (j, v) in values.iter().enumerate() {
                    let i = start + j * 4;
                    matrix[i..i + 4].copy_from_slice(&v.to_le_bytes());
                }
            }
            let uniform = upload(&matrix, wgpu::BufferUsages::UNIFORM);
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&material.texture),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&material.sampler),
                    },
                ],
            });
            let maps = material.maps.as_ref().map(|views| {
                let entries = views
                    .iter()
                    .chain([&self.shadow_map])
                    .enumerate()
                    .map(|(i, v)| wgpu::BindGroupEntry {
                        binding: i as u32,
                        resource: wgpu::BindingResource::TextureView(v),
                    })
                    .collect::<Vec<_>>();
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &pipeline.get_bind_group_layout(1),
                    entries: &entries,
                })
            });
            let shadow = view.shadow.map(|_| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &shadow_pipeline.get_bind_group_layout(0),
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    }],
                })
            });
            prepared.push(Prepared {
                mesh,
                instances,
                count,
                bindings,
                maps,
                shadow,
            });
        }
        let readback = Readback::new(device, self.stride, self.color.height(), timing.is_some());
        let mut encoder = device.create_command_encoder(&Default::default());
        if view.shadow.is_some() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("directional depth"),
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_map,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(shadow_pipeline);
            for batch in &prepared {
                if let Some(group) = &batch.shadow {
                    pass.set_bind_group(0, group, &[]);
                    batch.draw(&mut pass);
                }
            }
        }
        let display = self.color.create_view(&Default::default());
        let depth = self.depth.create_view(&Default::default());
        let layers = post.map(|(settings, _, _)| {
            (
                settings,
                self.layers.get_or_init(|| {
                    std::array::from_fn(|_| {
                        device
                            .create_texture(&wgpu::TextureDescriptor {
                                label: Some("HDR lighting"),
                                size: self.color.size(),
                                mip_level_count: 1,
                                sample_count: 1,
                                dimension: wgpu::TextureDimension::D2,
                                format: wgpu::TextureFormat::Rgba16Float,
                                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                                    | wgpu::TextureUsages::TEXTURE_BINDING,
                                view_formats: &[],
                                texture_binding_view_dimension: None,
                            })
                            .create_view(&Default::default())
                    })
                }),
            )
        });
        let attachment = |view, sky: bool| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(if sky && fog.density > 0. {
                        wgpu::Color {
                            r: r.into(),
                            g: g.into(),
                            b: b.into(),
                            a: 1.,
                        }
                    } else {
                        wgpu::Color::BLACK
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })
        };
        {
            let attachments = if let Some((_, [lit, ambient])) = layers {
                vec![attachment(lit, true), attachment(ambient, false)]
            } else {
                vec![attachment(&display, false)]
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &attachments,
                timestamp_writes: readback.timestamps(true, true),
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: if post.is_some() || (world && !particles.is_empty()) {
                            wgpu::StoreOp::Store
                        } else {
                            wgpu::StoreOp::Discard
                        },
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            for batch in &prepared {
                pass.set_bind_group(0, &batch.bindings, &[]);
                if let Some(group) = &batch.maps {
                    pass.set_bind_group(1, group, &[]);
                }
                batch.draw(&mut pass);
            }
        }
        if let (Some((s, [lit, ambient])), Some((_, _, lens))) = (layers, post) {
            let data = [
                s.exposure,
                s.bloom,
                s.occlusion,
                f32::from(lens.edge_aa),
                lens.focus_depth.unwrap_or(-1.),
                0.,
                0.,
                0.,
            ]
            .map(f32::to_le_bytes);
            let controls = upload(data.as_flattened(), wgpu::BufferUsages::UNIFORM);
            let texture = |binding, view| wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::TextureView(view),
            };
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.resolve.get_bind_group_layout(0),
                entries: &[
                    texture(0, lit),
                    texture(1, ambient),
                    texture(2, &depth),
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: controls.as_entire_binding(),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attachment(&display, false)],
                ..Default::default()
            });
            pass.set_pipeline(&self.resolve);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        if !particles.is_empty() {
            self.overlay(
                &mut encoder,
                &display,
                particles,
                world.then_some(&depth),
                &matrix[..64],
            );
        }
        readback.finish(device, &self.queue, encoder, &self.color, timing)
    }
}

struct Readback {
    output: wgpu::Buffer,
    queries: Option<(wgpu::QuerySet, wgpu::Buffer)>,
    stride: u32,
    image_size: u64,
}

impl Readback {
    fn new(device: &wgpu::Device, stride: u32, height: u32, timed: bool) -> Self {
        let image_size = u64::from(stride) * u64::from(height);
        let queries = (timed
            && device.features().contains(wgpu::Features::TIMESTAMP_QUERY)
            && image_size + 16 <= device.limits().max_buffer_size)
            .then(|| {
                let set = device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: None,
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                });
                let resolve = device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: 16,
                    usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                });
                (set, resolve)
            });
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: image_size + if queries.is_some() { 16 } else { 0 },
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Self {
            output,
            queries,
            stride,
            image_size,
        }
    }

    fn timestamps(&self, start: bool, end: bool) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.queries
            .as_ref()
            .map(|(query_set, _)| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: start.then_some(0),
                end_of_pass_write_index: end.then_some(1),
            })
    }

    fn finish(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mut encoder: wgpu::CommandEncoder,
        color: &wgpu::Texture,
        timing: Option<&mut Option<Duration>>,
    ) -> Result<Vec<u8>, GpuError> {
        let output = &self.output;
        let image_size = self.image_size;
        encoder.copy_texture_to_buffer(
            color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: output,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            color.size(),
        );
        if let Some((set, resolve)) = &self.queries {
            encoder.resolve_query_set(set, 0..2, resolve, 0);
            encoder.copy_buffer_to_buffer(resolve, 0, output, image_size, 16);
        }
        queue.submit([encoder.finish()]);
        let slice = output.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(error)?;
        rx.recv().map_err(error)?.map_err(error)?;
        let width = color.width() as usize * 4;
        let mut pixels = Vec::with_capacity(width * color.height() as usize);
        let mapped = slice.get_mapped_range().map_err(error)?;
        let (image, stamps) = mapped.split_at(image_size as usize);
        if let (Some(result), [start, end]) = (timing, stamps.as_chunks::<8>().0) {
            let period = f64::from(queue.get_timestamp_period());
            if let Some(ticks) = u64::from_le_bytes(*end).checked_sub(u64::from_le_bytes(*start))
                && period > 0.
                && ticks > 0
            {
                *result = Duration::try_from_secs_f64(ticks as f64 * period * 1e-9).ok();
            }
        }
        for row in image.chunks_exact(self.stride as usize) {
            pixels.extend_from_slice(&row[..width]);
        }
        drop(mapped);
        output.unmap();
        Ok(pixels)
    }
}
