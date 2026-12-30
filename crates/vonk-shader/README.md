# vonk-shader

`POST` binding 3 takes two `vec4f` values. The first carries exposure,
bloom, occlusion and an edge smoothing flag. The second begins with
projected focus depth (negative disables blur); the remaining lanes are padding.

In the PBR mesh shader, `Scene.factor.rgb` multiplies the base color.
Set `factor.w` to zero for the base surface or one for a dielectric clear coat.
The last four vectors of the 320-byte mesh uniform hold sky RGB and enable
flag, ground RGB and transmission, source center and radius, and source RGB
with padding. A zero enable flag bypasses probe lighting.

Embedded WGSL for Rust projects. The crate has no runtime dependencies.
Use `vonk-shader.workspace = true` in a workspace member or a path dependency
on `crates/vonk-shader` from another checkout. Vonk games with `gpu3d` can
import `vonk_core::render::shader` through their existing core dependency.

## Custom fullscreen pass

Append a fragment to `FULLSCREEN` and draw a triangle list with vertices
`0..3`, one instance and no vertex buffer. The vertex stage `vs_full` needs
no bindings. For `FilmRenderer`, include the scene and shadow stages too.

```rust
let fragment = "@fragment fn fs_post() -> @location(0) vec4f { return vec4f(1.0); }";
let source = [vonk_shader::FULLSCREEN, fragment].join("\n");
assert!(source.contains("fn vs_full("));
```

## Renderer modules

Compile each of these separately. Their bindings and vertex layouts match
`vonk-render` at the same workspace revision. See the declarations in `src/`
when supplying buffers and textures from another renderer.

| Source | Entry points |
| --- | --- |
| `MESH` | `vertex` with `fragment`, `physical` or `hdr`; `light_vertex` for depth or `faded_light_vertex` with `shadow_coverage` |
| `SKIN` | `deform` reads rest vertices, influences and a joint palette and writes skinned vertices |
| `PARTICLES` | `particle` or `world_particle` with `shade` |
| `POST` | `vs_full` with `resolve` for lit color, ambient color, depth and settings at group 0, bindings 0–3 |
