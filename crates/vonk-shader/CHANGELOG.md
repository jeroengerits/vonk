# vonk-shader changelog

## Unreleased

### Changed

- Validate the shared WGSL sources against Naga 31, matching the renderer's shader frontend.

### Changed

- Validate WGSL with Naga 31 to match the renderer.

### Added

- Optional edge smoothing and focus blur in `POST`. Direct shader users must extend binding 3 to 32 bytes: append `[-1., 0., 0., 0.]` and keep the first vector's fourth lane zero to preserve the original output.

- Mesh PBR evaluates a hemispherical probe and a spherical source along reflected and refracted rays.

- Optional clear coat for the mesh shader, controlled by the fourth component of `Scene.factor`.

- Embedded WGSL for meshes, skinning, particles, HDR resolve and custom fullscreen passes.
