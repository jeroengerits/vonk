//! Programmable indexed geometry and full-screen HDR resolve.
use super::{GpuError, Readback, error, open_target};
use std::time::Duration;
use wgpu::{
    BindingResource, BindingType, BufferUsages, TextureFormat, TextureSampleType, TextureUsages,
};

const ENV_WIDTH: u32 = 128;
const ENV_HEIGHT: u32 = 64;
const UNIFORM_SIZE: u64 = size_of::<[[f32; 4]; 12]>() as u64;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DISPLAY: TextureFormat = TextureFormat::Rgba8Unorm;

/// Renders two-sided indexed triangles through caller-supplied WGSL and returns RGBA8 pixels.
///
/// Group 0 binding 0 holds twelve uniform `vec4f`s. `vs_shadow` writes depth.
/// `vs_scene` and `fs_scene` draw to RGBA16Float with Depth32Float, reading
/// the 1024² shadow depth and comparison sampler at 1 and 2. `vs_full` generates
/// three vertices by index. `fs_post` resolves to RGBA8Unorm with HDR color,
/// scene depth and a linear sampler at 3, 4 and 5. Scene and post can load
/// the unfilterable environment texture at 6 (see [`Self::set_environment`]).
///
/// # Examples
/// ```
/// # fn draw(source: &str, vertices: &[[u32; 4]], indices: &[u32]) -> Result<(), vonk_render::GpuError> {
/// let mut film = vonk_render::FilmRenderer::new(320, 180, source)?;
/// let mut uniforms = [[0.; 4]; 12];
/// uniforms[0][3] = 1.;
/// let pixels = film.render_packed(vertices, indices, &uniforms)?;
/// assert_eq!(pixels.len(), 320 * 180 * 4);
/// # Ok(()) }
/// ```
pub struct FilmRenderer {
    adapter: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    layouts: [wgpu::PipelineLayout; 3],
    pipelines: Pipelines,
    shadow_group: wgpu::BindGroup,
    scene_group: wgpu::BindGroup,
    triangles: Option<(wgpu::BindGroupLayout, Option<wgpu::BindGroup>)>,
    unshadowed_group: wgpu::BindGroup,
    post_group: wgpu::BindGroup,
    environment: wgpu::Texture,
    shadow: wgpu::TextureView,
    hdr: wgpu::TextureView,
    depth: wgpu::TextureView,
    display: wgpu::TextureView,
    color: wgpu::Texture,
    uniforms: wgpu::Buffer,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    readback: Readback,
    elapsed: Option<Duration>,
}

struct Pipelines {
    shadow: wgpu::RenderPipeline,
    scene: wgpu::RenderPipeline,
    post: wgpu::RenderPipeline,
}

fn checked<T>(device: &wgpu::Device, build: impl FnOnce() -> T) -> Result<T, GpuError> {
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let value = build();
    let validation = pollster::block_on(validation.pop());
    let internal = pollster::block_on(internal.pop());
    match validation.or(internal) {
        Some(e) => Err(error(e)),
        None => Ok(value),
    }
}

impl Pipelines {
    fn compile(
        device: &wgpu::Device,
        layouts: &[wgpu::PipelineLayout; 3],
        pull: bool,
        source: &str,
    ) -> Result<Self, GpuError> {
        let module = checked(device, || {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("film"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        })?;
        let buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: 16,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4],
        })];
        let pipeline = |layout,
                        vertex,
                        fragment: Option<&str>,
                        format: Option<TextureFormat>,
                        geometry: bool| {
            let targets = [format.map(Into::into)];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vertex),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: if geometry && !(pull && vertex == "vs_scene") {
                        &buffers
                    } else {
                        &[]
                    },
                },
                fragment: fragment.map(|name| wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                depth_stencil: geometry.then_some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                primitive: Default::default(),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        checked(device, || Self {
            shadow: pipeline(&layouts[0], "vs_shadow", None, None, true),
            scene: pipeline(&layouts[1], "vs_scene", Some("fs_scene"), Some(HDR), true),
            post: pipeline(
                &layouts[2],
                "vs_full",
                Some("fs_post"),
                Some(DISPLAY),
                false,
            ),
        })
    }
}

fn texture_type(sample_type: TextureSampleType) -> BindingType {
    BindingType::Texture {
        sample_type,
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn layout(device: &wgpu::Device, bindings: &[(u32, BindingType)]) -> wgpu::BindGroupLayout {
    let entries = bindings
        .iter()
        .map(|&(binding, ty)| wgpu::BindGroupLayoutEntry {
            binding,
            ty,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            count: None,
        })
        .collect::<Vec<_>>();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &entries,
    })
}

fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    bindings: &[(u32, BindingResource<'_>)],
) -> wgpu::BindGroup {
    let entries = bindings
        .iter()
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding: *binding,
            resource: resource.clone(),
        })
        .collect::<Vec<_>>();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

fn buffer(device: &wgpu::Device, size: u64, usage: BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &mut wgpu::Buffer,
    words: &[u32],
) -> Result<(), GpuError> {
    let Some(size) = wgpu::BufferSize::new(size_of_val(words) as u64) else {
        return Ok(());
    };
    if size.get() > target.size() {
        *target = buffer(
            device,
            size.get()
                .max(target.size().saturating_add(target.size() / 4))
                .next_multiple_of(65536)
                .min(if target.usage().contains(BufferUsages::STORAGE) {
                    u64::from(device.limits().max_storage_buffer_binding_size)
                } else {
                    device.limits().max_buffer_size
                }),
            target.usage(),
        );
    }
    let mut dst = queue
        .write_buffer_with(target, 0, size)
        .ok_or_else(|| error("GPU upload failed"))?;
    dst.slice(..)
        .write_iter(words.iter().copied().flat_map(u32::to_le_bytes));
    Ok(())
}

fn depth_attachment(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(1.),
            store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
    }
}

fn color_attachment(view: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
            store: wgpu::StoreOp::Store,
        },
    })
}

impl FilmRenderer {
    /// Opens a fixed-size offscreen target with a black environment.
    ///
    /// # Errors
    /// Returns [`GpuError`] for unsupported dimensions, adapter or device failure,
    /// invalid WGSL or a pipeline incompatible with the binding and vertex layouts.
    pub fn new(width: u32, height: u32, source: &str) -> Result<Self, GpuError> {
        Self::open(width, height, source, false)
    }

    /// Gives `vs_scene` access to all three corners for stable per-face normals.
    ///
    /// Group 1 contains read-only storage arrays of packed `vec4u` vertices
    /// and `u32` indices at bindings 0 and 1. `vertex_index` addresses the
    /// index array. The shadow pass keeps the indexed vertex layout.
    ///
    /// # Errors
    /// Returns [`GpuError`] for the failures of [`Self::new`] or insufficient storage bindings.
    pub fn with_triangle_access(width: u32, height: u32, source: &str) -> Result<Self, GpuError> {
        Self::open(width, height, source, true)
    }

    fn open(width: u32, height: u32, source: &str, pull: bool) -> Result<Self, GpuError> {
        let (adapter, device, queue, stride) = open_target(width, height)?;
        if pull && device.limits().max_storage_buffers_per_shader_stage < 2 {
            return Err(error("triangle access requires two storage bindings"));
        }
        let triangles = pull.then(|| {
            let storage = BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            };
            (layout(&device, &[(0, storage), (1, storage)]), None)
        });
        let uniform = (
            0,
            BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE),
            },
        );
        let env = (
            6,
            texture_type(TextureSampleType::Float { filterable: false }),
        );
        let shadow_layout = layout(&device, &[uniform]);
        let scene_layout = layout(
            &device,
            &[
                uniform,
                (1, texture_type(TextureSampleType::Depth)),
                (
                    2,
                    BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
                env,
            ],
        );
        let post_layout = layout(
            &device,
            &[
                uniform,
                (
                    3,
                    texture_type(TextureSampleType::Float { filterable: true }),
                ),
                (4, texture_type(TextureSampleType::Depth)),
                (5, BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                env,
            ],
        );
        let pipeline_layout = |bindings: &[&wgpu::BindGroupLayout]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &bindings.iter().copied().map(Some).collect::<Vec<_>>(),
                immediate_size: 0,
            })
        };
        let layouts = [
            pipeline_layout(&[&shadow_layout]),
            match &triangles {
                Some((geometry, _)) => pipeline_layout(&[&scene_layout, geometry]),
                None => pipeline_layout(&[&scene_layout]),
            },
            pipeline_layout(&[&post_layout]),
        ];
        let pipelines = Pipelines::compile(&device, &layouts, pull, source)?;
        let texture = |width, height, format, usage| {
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
        let sampled = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
        let view = |w, h, format| texture(w, h, format, sampled).create_view(&Default::default());
        let shadow = view(1024, 1024, DEPTH);
        let dummy = view(1, 1, DEPTH);
        let mut init = device.create_command_encoder(&Default::default());
        init.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(depth_attachment(&dummy)),
            ..Default::default()
        });
        queue.submit([init.finish()]);
        let hdr = view(width, height, HDR);
        let depth = view(width, height, DEPTH);
        let color = texture(
            width,
            height,
            DISPLAY,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        );
        let display = color.create_view(&Default::default());
        let environment = texture(
            ENV_WIDTH,
            ENV_HEIGHT,
            TextureFormat::Rgba32Float,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let sky = environment.create_view(&Default::default());
        let sampler = |compare| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                compare,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        };
        let comparison = sampler(Some(wgpu::CompareFunction::LessEqual));
        let linear = sampler(None);
        let uniforms = buffer(&device, UNIFORM_SIZE, BufferUsages::UNIFORM);
        let shadow_group = group(
            &device,
            &shadow_layout,
            &[(0, uniforms.as_entire_binding())],
        );
        let scene = |map| {
            group(
                &device,
                &scene_layout,
                &[
                    (0, uniforms.as_entire_binding()),
                    (1, BindingResource::TextureView(map)),
                    (2, BindingResource::Sampler(&comparison)),
                    (6, BindingResource::TextureView(&sky)),
                ],
            )
        };
        let scene_group = scene(&shadow);
        let unshadowed_group = scene(&dummy);
        let post_group = group(
            &device,
            &post_layout,
            &[
                (0, uniforms.as_entire_binding()),
                (3, BindingResource::TextureView(&hdr)),
                (4, BindingResource::TextureView(&depth)),
                (5, BindingResource::Sampler(&linear)),
                (6, BindingResource::TextureView(&sky)),
            ],
        );
        let extra = if pull {
            BufferUsages::STORAGE
        } else {
            BufferUsages::empty()
        };
        Ok(Self {
            triangles,
            vertices: buffer(&device, 16, BufferUsages::VERTEX | extra),
            indices: buffer(&device, 4, BufferUsages::INDEX | extra),
            readback: Readback::new(&device, stride, height, true),
            adapter,
            device,
            queue,
            layouts,
            pipelines,
            shadow_group,
            scene_group,
            unshadowed_group,
            post_group,
            environment,
            shadow,
            hdr,
            depth,
            display,
            color,
            uniforms,
            elapsed: None,
        })
    }

    /// Returns the native adapter's display name for diagnostics.
    #[must_use]
    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }

    /// Returns GPU microseconds from the first active pass through post, excluding readback.
    ///
    /// Returns `None` before rendering or when timestamps are unavailable or invalid.
    #[must_use]
    pub fn gpu_us(&self) -> Option<u64> {
        self.elapsed
            .and_then(|time| time.as_micros().try_into().ok())
    }

    /// Replaces all three pipelines together while retaining targets and the environment.
    ///
    /// # Errors
    /// Returns [`GpuError`] on shader or pipeline failure and keeps the previous pipelines.
    pub fn reload(&mut self, source: &str) -> Result<(), GpuError> {
        self.pipelines = Pipelines::compile(
            &self.device,
            &self.layouts,
            self.triangles.is_some(),
            source,
        )?;
        Ok(())
    }

    /// Uploads a row-major 128×64 linear HDR RGBA32Float environment for `textureLoad`.
    ///
    /// # Errors
    /// Returns [`GpuError`] for an incorrect texel count or nonfinite channel.
    pub fn set_environment(&self, pixels: &[[f32; 4]]) -> Result<(), GpuError> {
        if pixels.len() != (ENV_WIDTH * ENV_HEIGHT) as usize
            || pixels.as_flattened().iter().any(|v| !v.is_finite())
        {
            return Err(error("expected 128x64 finite RGBA texels"));
        }
        let bytes = pixels
            .as_flattened()
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>();
        self.queue.write_texture(
            self.environment.as_image_copy(),
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ENV_WIDTH * 16),
                rows_per_image: None,
            },
            self.environment.size(),
        );
        self.queue.submit([]);
        Ok(())
    }

    /// Draws indexed triangles and returns tightly packed top-down RGBA8 rows.
    ///
    /// Each vertex contains three `f32::to_bits` position words at location 0
    /// and `u32::from_le_bytes([r,g,b,material])` at location 1 (`Unorm8x4`).
    /// `uniforms[0][3] < 1` skips shadow drawing and binds a 1×1 fully lit map.
    ///
    /// # Errors
    /// Returns [`GpuError`] for incomplete triangles, invalid indices, oversized buffers,
    /// nonfinite positions or uniforms, or failed upload or readback.
    pub fn render_packed(
        &mut self,
        vertices: &[[u32; 4]],
        indices: &[u32],
        uniforms: &[[f32; 4]; 12],
    ) -> Result<Vec<u8>, GpuError> {
        let limits = self.device.limits();
        let limit = if self.triangles.is_some() {
            u64::from(limits.max_storage_buffer_binding_size)
        } else {
            limits.max_buffer_size
        };
        let resize = self.vertices.size() < size_of_val(vertices) as u64
            || self.indices.size() < size_of_val(indices) as u64;
        let count = u32::try_from(indices.len()).map_err(error)?;
        if size_of_val(vertices) as u64 > limit
            || size_of_val(indices) as u64 > limit
            || !indices.len().is_multiple_of(3)
            || indices.iter().any(|&i| i as usize >= vertices.len())
            || vertices
                .iter()
                .any(|v| v[..3].iter().any(|&x| !f32::from_bits(x).is_finite()))
            || uniforms.as_flattened().iter().any(|x| !x.is_finite())
        {
            return Err(error("invalid film geometry or uniforms"));
        }
        if resize && let Some((_, binding)) = &mut self.triangles {
            *binding = None;
        }
        upload(
            &self.device,
            &self.queue,
            &mut self.vertices,
            vertices.as_flattened(),
        )?;
        upload(&self.device, &self.queue, &mut self.indices, indices)?;
        let triangle_group = self.triangles.as_mut().map(|(layout, binding)| {
            binding.get_or_insert_with(|| {
                group(
                    &self.device,
                    layout,
                    &[
                        (0, self.vertices.as_entire_binding()),
                        (1, self.indices.as_entire_binding()),
                    ],
                )
            })
        });
        upload(
            &self.device,
            &self.queue,
            &mut self.uniforms,
            uniforms.map(|v| v.map(f32::to_bits)).as_flattened(),
        )?;
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let shadows = uniforms[0][3] >= 1.;
        let draw = |mut pass: wgpu::RenderPass<'_>,
                    pipeline: &wgpu::RenderPipeline,
                    group: &wgpu::BindGroup,
                    geometry: Option<&wgpu::BindGroup>| {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            if let Some(binding) = geometry {
                pass.set_bind_group(1, binding, &[]);
                pass.draw(0..count, 0..1);
                return;
            }
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..count, 0, 0..1);
        };
        if shadows {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(depth_attachment(&self.shadow)),
                timestamp_writes: self.readback.timestamps(true, false),
                ..Default::default()
            });
            draw(pass, &self.pipelines.shadow, &self.shadow_group, None);
        }
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[color_attachment(&self.hdr)],
            depth_stencil_attachment: Some(depth_attachment(&self.depth)),
            timestamp_writes: if shadows {
                None
            } else {
                self.readback.timestamps(true, false)
            },
            ..Default::default()
        });
        draw(
            pass,
            &self.pipelines.scene,
            if shadows {
                &self.scene_group
            } else {
                &self.unshadowed_group
            },
            triangle_group.as_deref(),
        );
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&self.display)],
                timestamp_writes: self.readback.timestamps(false, true),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipelines.post);
            pass.set_bind_group(0, &self.post_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.elapsed = None;
        self.readback.finish(
            &self.device,
            &self.queue,
            encoder,
            &self.color,
            Some(&mut self.elapsed),
        )
    }
}
