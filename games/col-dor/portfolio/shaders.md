# Col d’Or rendering checks

![Original on the left and High on the right, from top to bottom: Provence, Col des Pins in rain and Riviera](shader-comparison.png)

The original release binary and the High preset rendered frame zero at
1024×576, at 650, 1050 and 650 metres respectively. The course, distance and
camera match. A concurrent change to the effort controls changed the lower HUD.
Compare the world above the controls. The preset test compares identical HUD
regions within the same build.

## Release preview, Apple M4 Max

The dry timing runs used 650 metres for **all** stages, 100 successive frames
each. The rain runs started at 1050 metres and advanced 300 frames per preset.
All values are milliseconds. Each row excludes the first draw. GPU medians
exclude unavailable timestamps; the last column counts valid GPU samples.

| Scene | Original draw p50 / p95 | New draw p50 / p95 | CPU scene p50 | GPU p50 | GPU samples |
|---|---:|---:|---:|---:|---:|
| Provence High | 11.73 / 13.02 | 5.82 / 7.18 | 1.30 | 1.72 | 98/99 |
| Col des Pins High | 12.12 / 12.99 | 5.92 / 6.44 | 1.45 | 1.65 | 69/99 |
| Riviera High | 13.00 / 14.63 | 6.24 / 7.35 | 1.57 | 1.73 | 55/99 |
| Rain Low | — | 6.38 / 6.72 | 1.71 | 0.66 | 294/299 |
| Rain Medium | — | 5.99 / 6.52 | 1.60 | 1.50 | 197/299 |
| Rain High | — | 7.39 / 7.89 | 1.61 | 2.04 | 271/299 |
| Rain Ultra | — | 7.53 / 8.00 | 1.62 | 2.42 | 296/299 |

The slowest of 1,493 warm draws took 9.02 ms. First draws reached 17.92 ms.
This measures drawing including readback. It excludes simulation, image export
and window presentation. Low uses projected rider meshes, which cost more CPU
time than Medium in this sample. Compare runs on the same machine and account
for background activity and changes to the game between builds.

## Shader checks

With the [live shader directory](../README.md#race-rendering) set to a temporary
copy, disabling one effect at a time changed these RGB channel counts at frame
zero on High:

- Provence: panorama 395,752; fog 685,770; shafts 335,702; shadow map 542,227;
  contact shadows 27,766; SSAO 193,745; normal detail 208,976; anisotropy 5,661;
  coat 11,511; emission 2,890; bloom 36,205; focus 256,699; motion 656,299;
  AA 94,722; procedural noise 895,812.
- Col des Pins in rain: reflection tracing 116,764; first rain layer 11,752.
- Riviera: wave displacement 16,161; mirrored eye 62; refraction 152.
  The sea occupies a small area at this camera angle.

Invalid WGSL produced a validation error and zero changed channels. The
Provence jersey at 1050 m recovered from 51 to 1,751 qualifying yellow pixels
after adjusting fabric and helmet lighting. The regression threshold remains 500.
