#![no_std]
#![doc = include_str!("../README.md")]

/// Instanced mesh, directional shadow, PBR and HDR passes.
pub const MESH: &str = include_str!("mesh.wgsl");

/// Skinning compute pass. Dispatch `deform` in groups of 64 vertices.
pub const SKIN: &str = include_str!("skin.wgsl");

/// Screen and world particle vertices with a shared `shade` fragment.
pub const PARTICLES: &str = include_str!("particles.wgsl");

/// Binding-free `vs_full` vertex stage. Draw three vertices starting at zero.
pub const FULLSCREEN: &str = include_str!("fullscreen.wgsl");

/// HDR `resolve` fragment with [`FULLSCREEN`] already included.
pub const POST: &str = concat!(
    include_str!("fullscreen.wgsl"),
    "\n",
    include_str!("post.wgsl")
);
