//! Static glTF mesh primitives in mesh-local coordinates.
use crate::{GpuError, GpuVertex, IndexedMesh, LitVertex, Material, Surface, Texture, gpu::error};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::borrow::Cow;

fn embedded(uri: &str) -> Result<Vec<u8>, GpuError> {
    let (_, payload) = uri
        .strip_prefix("data:")
        .and_then(|s| s.split_once(";base64,"))
        .ok_or_else(|| error("expected embedded base64 data"))?;
    STANDARD.decode(payload).map_err(error)
}

fn texture(source: gltf::image::Source<'_>, buffers: &[Vec<u8>]) -> Result<Texture, GpuError> {
    let data = match source {
        gltf::image::Source::View { view, .. } => {
            let start = view.offset();
            Cow::Borrowed(&buffers[view.buffer().index()][start..start + view.length()])
        }
        gltf::image::Source::Uri { uri, .. } => Cow::Owned(embedded(uri)?),
    };
    let image = image::load_from_memory(&data).map_err(error)?.into_rgba8();
    let (w, h) = image.dimensions();
    Texture::new(w, h, image.into_raw()).ok_or_else(|| error("invalid albedo dimensions"))
}

/// Imports mesh primitives from self-contained glTF 2.0 JSON or GLB bytes.
///
/// Returns one surface per primitive in mesh order, ignoring scene instances,
/// skinning, morph targets and node transforms. Supports embedded PNG/JPEG
/// base colors, vertex tints and a single UV set selected by each material.
/// Use trusted assets: decoded textures and geometry allocate separately from input bytes.
///
/// # Errors
/// Rejects invalid buffers, sparse accessors, external references, unsupported
/// topologies, missing normals, missing required UVs and non-opaque materials.
pub fn import_gltf(bytes: &[u8]) -> Result<Vec<Surface>, GpuError> {
    Ok(load(bytes, false)?
        .into_iter()
        .map(|s| Surface {
            mesh: s.mesh,
            material: s.material.base,
        })
        .collect())
}

/// Imports opaque metallic-roughness primitives with normal and emission maps.
///
/// # Errors
/// Applies the same restrictions as [`import_gltf`] and requires all mapped
/// properties on each primitive to use the same texture coordinate set.
pub fn import_pbr(bytes: &[u8]) -> Result<Vec<Surface<crate::PbrMaterial>>, GpuError> {
    load(bytes, true)
}

fn load(bytes: &[u8], physical: bool) -> Result<Vec<Surface<crate::PbrMaterial>>, GpuError> {
    let (document, buffers) = parse(bytes)?;
    surfaces(&document, &buffers, physical)
}

pub(crate) fn parse(bytes: &[u8]) -> Result<(gltf::Document, Vec<Vec<u8>>), GpuError> {
    let gltf::Gltf { document, mut blob } = gltf::Gltf::from_slice(bytes).map_err(error)?;
    let mut buffers = Vec::new();
    for buffer in document.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => {
                blob.take().ok_or_else(|| error("missing binary buffer"))?
            }
            gltf::buffer::Source::Uri(uri) => embedded(uri)?,
        };
        if data.len() < buffer.length() {
            return Err(error("truncated buffer"));
        }
        buffers.push(data);
    }
    for view in document.views() {
        let end = view
            .offset()
            .checked_add(view.length())
            .ok_or_else(|| error("view overflow"))?;
        if end > view.buffer().length() {
            return Err(error("view exceeds declared buffer"));
        }
    }
    for accessor in document.accessors() {
        let view = accessor
            .view()
            .ok_or_else(|| error("missing accessor view"))?;
        let stride = view.stride().unwrap_or(accessor.size());
        let end = accessor
            .count()
            .checked_sub(1)
            .and_then(|n| n.checked_mul(stride))
            .and_then(|n| n.checked_add(accessor.size()))
            .and_then(|n| n.checked_add(accessor.offset()));
        if accessor.sparse().is_some()
            || stride < accessor.size()
            || end.is_none_or(|n| n > view.length())
        {
            return Err(error("invalid or sparse accessor"));
        }
    }
    Ok((document, buffers))
}

pub(crate) fn surfaces(
    document: &gltf::Document,
    buffers: &[Vec<u8>],
    physical: bool,
) -> Result<Vec<Surface<crate::PbrMaterial>>, GpuError> {
    let mut surfaces = Vec::new();
    for primitive in document.meshes().flat_map(|mesh| mesh.primitives()) {
        if primitive.mode() != gltf::mesh::Mode::Triangles {
            return Err(error("expected triangle list"));
        }
        let material = primitive.material();
        if material.alpha_mode() != gltf::material::AlphaMode::Opaque {
            return Err(error("expected opaque material"));
        }
        let pbr = material.pbr_metallic_roughness();
        let [r, g, b, _] = pbr.base_color_factor();
        let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
        let positions = reader
            .read_positions()
            .ok_or_else(|| error("missing positions"))?;
        let normals = reader
            .read_normals()
            .ok_or_else(|| error("missing normals"))?;
        let count = positions.len();
        if normals.len() != count {
            return Err(error("normal count differs from position count"));
        }
        let mut vertices: Vec<_> = positions
            .zip(normals)
            .map(|(position, normal)| LitVertex {
                vertex: GpuVertex {
                    position,
                    color: [1.; 3],
                },
                normal,
                uv: [0.; 2],
            })
            .collect();
        if let Some(colors) = reader.read_colors(0) {
            let colors = colors.into_rgb_f32();
            if colors.len() != count {
                return Err(error("inconsistent vertex colors"));
            }
            for (v, color) in vertices.iter_mut().zip(colors) {
                v.vertex.color = color;
            }
        }
        let base = pbr.base_color_texture();
        let packed = pbr.metallic_roughness_texture().filter(|_| physical);
        let normal = material.normal_texture().filter(|_| physical);
        let emission = material.emissive_texture().filter(|_| physical);
        let mut sets = [
            base.as_ref().map(|t| t.tex_coord()),
            packed.as_ref().map(|t| t.tex_coord()),
            normal.as_ref().map(|t| t.tex_coord()),
            emission.as_ref().map(|t| t.tex_coord()),
        ]
        .into_iter()
        .flatten();
        if let Some(set) = sets.next() {
            if sets.any(|other| other != set) {
                return Err(error("material requires multiple UV sets"));
            }
            let uv = reader
                .read_tex_coords(set)
                .ok_or_else(|| error("missing material UV set"))?
                .into_f32();
            if uv.len() != count {
                return Err(error("inconsistent texture coordinates"));
            }
            for (v, texcoord) in vertices.iter_mut().zip(uv) {
                v.uv = texcoord;
            }
        }
        let decode = |tex: gltf::Texture<'_>| texture(tex.source().source(), buffers);
        let indices = match reader.read_indices() {
            Some(data) => data.into_u32().collect(),
            None => (0..u32::try_from(count).map_err(error)?).collect(),
        };
        surfaces.push(Surface {
            mesh: IndexedMesh::lit(vertices, indices)?,
            material: crate::PbrMaterial {
                base: Material {
                    factor: [r, g, b],
                    texture: base.map(|t| decode(t.texture())).transpose()?,
                },
                metallic: pbr.metallic_factor(),
                roughness: pbr.roughness_factor(),
                metallic_roughness: packed.map(|t| decode(t.texture())).transpose()?,
                normal_scale: normal.as_ref().map_or(1., |t| t.scale()),
                normal: normal.map(|t| decode(t.texture())).transpose()?,
                emissive: material.emissive_factor(),
                emissive_texture: emission.map(|t| decode(t.texture())).transpose()?,
            },
        });
    }
    if surfaces.is_empty() {
        return Err(error("model contains no mesh primitives"));
    }
    Ok(surfaces)
}
