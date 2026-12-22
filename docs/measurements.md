# Renderer validation and run report

The original measurements below used a retired 240-triangle teapot. See [current assets](../files/README.md) for the replacement. Teapot and Epsilon rows below record historical runs.

## Reference changes

The previous loader kept vertex positions and a separate list of normals but discarded face attributes, accepted invalid indices and used a fan for concave faces. It already handled negative position indices and whitespace. The corrected parsers validate each attribute pool, retain corner data and project polygons for ear clipping. See [the supported subset](reference.md). The retired teapot contained 137 positions, 138 normals, 78 texture coordinates and 128 faces yielding 240 smooth triangles. It was the only script using OBJ.

The Python reference now retains hit coordinates and interpolates shading normals through the parent chain. Secondary rays start on the appropriate side of the geometric surface. The static mesh path avoids testing every triangle. A separate linear cone root correction replaces an erroneous factor of two. The historical cone render has no exactly parallel ray requiring that case.

## Teapot benchmark

Linux x86-64, DO-Premium-Intel, four logical CPUs available, Python 3.13.5, stable rustc 1.100.1, Cargo release defaults. Same Z-up mesh, camera, light, ceramic and reflective plane, 320 × 160, one center sample, depth 4. Python uses its static mesh tree. Each row is an individual observation on a shared host. Timing varied substantially across runs.

| Run | Trace ms | Encode ms | Total ms |
|---|---:|---:|---:|
| Python, one thread | 15910 | 85.42 | 16059 |
| Rust, one thread, linear | 641.55 | 5.78 | 649.57 |
| Rust, one thread, BVH | 60.86 | 5.95 | 68.50 |
| Rust, two threads, BVH | 32.84 | 5.79 | 40.59 |
| Rust, four threads, BVH | 16.88 | 6.04 | 24.51 |

Python total includes process startup and writing the PPM. Rust bench total starts after thread pool and input initialization and includes setup, BVH, rendering, encoding and validation decode without disk write. Compare trace columns for speedup. The final observations give **261×** and **943×** versus Python at one and four threads, **10.5×** for the single-thread BVH over linear traversal, and **3.61×** from one to four Rust threads. Initial Python reference time was 34.04 s plus 100 ms serialization. Another loaded Rust run took 140.51 ms and 58.20 ms for one and four threads. No ray counter was enabled.

The reference PPM is 529,657 bytes. The matching 320 × 160 JPEG was 20,696 bytes. Measured Python child peak RSS was 26,640 KiB. Maximum child RSS across the four Rust runs was 10,992 KiB. Criterion quick estimates for the 240-triangle model were 216.14 µs to parse, 41.88 µs to build the BVH, and 6.63 µs linear versus 1.91 µs accelerated for a center ray collecting all hits.

Reproduce with `python3 render/render_teapot.py 320 160` and `cargo run --release -- bench teapot --width 320 --height 160 --threads 1`. Repeat with 2 and 4 threads. Add `--brute` for the linear baseline. Run `cargo bench --bench trace -- --quick` for isolated kernels.

## Production gallery

Files are paired under `images/<name>.jpg` and `docs/images/<name>.jpg`. Four threads, 4:4:4, quality 98. Gallery ray scenes use depth 4 and one sample except teapot (four samples) and epsilon (four samples, depth 3, gamma). Plot times for clock and projectile cover direct pixel drawing.

| Name | Resolution | Render | Encode | Total | Bytes |
|---|---|---:|---:|---:|---:|
| epsilon | 3840 × 2160 | 186.251877139s | 985.394572ms | 187.381071975s | 4193911 |
| teapot | 1600 × 800 | 5.125666896s | 322.792493ms | 5.474390943s | 207489 |
| cones | 800 × 400 | 135.008159ms | 38.849633ms | 181.175053ms | 248264 |
| cubes | 800 × 400 | 105.706935ms | 46.628718ms | 158.240178ms | 93007 |
| groups | 800 × 400 | 19.27062ms | 29.303287ms | 52.479375ms | 15142 |
| patterns | 800 × 400 | 64.092553ms | 33.685116ms | 102.038789ms | 66888 |
| planes | 800 × 400 | 48.858405ms | 32.477202ms | 85.995528ms | 60360 |
| reflections | 800 × 400 | 94.160802ms | 40.703213ms | 139.496436ms | 99152 |
| refractions | 800 × 400 | 85.045755ms | 35.054124ms | 126.632406ms | 188682 |
| scene | 800 × 400 | 93.391923ms | 35.292819ms | 132.91069ms | 60948 |
| shawdows | 800 × 400 | 93.070627ms | 35.858739ms | 133.47132ms | 60948 |
| sphere | 400 × 400 | 17.449424ms | 14.379662ms | 34.171314ms | 34085 |
| circle | 400 × 400 | 18.151474ms | 10.598685ms | 30.810764ms | 24729 |
| clock | 600 × 600 | 2.529714ms | 21.336702ms | 27.470323ms | 11930 |
| projectile | 900 × 550 | 4.440379ms | 34.867992ms | 44.436824ms | 34476 |
| stripes | 800 × 400 | 32.907763ms | 28.161799ms | 65.382475ms | 56274 |

## Epsilon feature coverage

The 400 × 225 composition preview took 0.488 s. Lower ambient intensity and a ribbed ceiling addressed bright highlights and visible gaps. The 960 × 540 preview took 2.994 s. A gold core and axial finials completed the crystal for the 1920 × 1080 pass (11.655 s). Each preview used one sample. The final 8,294,400-pixel image used 33,177,600 primary samples. The final JPEG and all previews were inspected. The 4K run was the production target. No 8K version was generated.

- [x] 1 plane with diagonal checkers and reflections, 1,519 cubes for arches, inlays, stripes, backdrop gradient and radial details.
- [x] 385 cylinders for fluted columns, trim and platform tiers. Four cones for ring-patterned stands and axial ornaments.
- [x] 22 spheres including polished bronze satellites, a refractive ellipsoid and its core. The glass uses index 1.52, recursive transmission, Schlick weighting and a total internal reflection branch. No count of total internal reflection events was recorded.
- [x] 24 sheared dial triangles and 8,856 smooth triangles in two instances of the new ceramic teapot. Repeated parent and local transforms compose translation, scale and rotation before insertion.
- [x] Three colored point lights, Phong highlights, hard shadows, reflective floor, transformed patterns and 2 × 2 supersampling.

## Verification and limits

The initial Python baseline passed 282 scenarios. The final run passed 288 scenarios across 21 features, 1,554 steps, and five unit tests. Blocking flake8 checks found zero errors. The advisory lint run reported 1,641 findings in unchanged Python files after follow-up cleanup. Rust formatting, strict Clippy, release build, 284 specification tests, 24 integration tests and four Criterion smoke cases passed locally on Linux. Hosted CI has not run.

Tests compare 3,936 raw channels across nine Python scenes at absolute tolerance 1e-8. Direct Gherkin table checks cover 36 cube, cone and cylinder cases. Four hundred teapot rays matched brute force, and one- and four-thread frames agreed exactly. All 15 PPMs have the expected channel counts and ranges. All 16 JPEGs decoded with the correct dimensions and identical gallery copies. Rerunning the 15 legacy scenes reproduced their JPEGs byte for byte. The HD Cathedral rerun also matched.

[Coverage](coverage.md) maps all 288 expanded scenarios. The four PPM serialization checks stay in Python because Rust emits JPEG. No soft shadows, CSG, material libraries or UV sampling are provided. The low-poly teapot retains a faceted silhouette. The OBJ loader rejects invalid geometry instead of attempting repairs. The standalone clock and projectile are sparse single-pixel studies. Measurements describe this machine and workload.

## Local history

- `33d60db` Python OBJ and PPM reference
- `552c564` linear cone correction
- `eeaccd4` archived smooth triangle scenarios
- `1fc0520` native engine and initial parity tests
- `e30a476` JPEG gallery
- `7485955` Epsilon and expanded parity tests

## Follow-up audit

The original Python milestone had 284 passing scenarios and five unit tests. I started Rust before activating four archived smooth-triangle cases and before fixing the separate linear cone root. I also rendered the original gallery and Cathedral before the full Rust scenario port. These departures from the requested order remain visible in history. The follow-up verified all 288 expanded scenarios. Four check the P3 header, text samples, line wrapping and final newline, which have no JPEG equivalent.

Run `python tests/spec_coverage.py` with Behave and Cargo available. It matches expanded source line numbers and titles to actual Cargo test names and verifies feature file hashes. Review fixture changes before using `--refresh`. Tests use the Python tolerance of 0.0001 for rounded book examples. Rust represents parenthood through group ownership and composed transforms. Its tests inspect membership and inherited transforms instead of Python object pointers. Material component checks isolate the secondary contribution by subtracting a depth-zero frame sample. Rust exposes raw OBJ attributes and ignored directives, including files with no faces.

The local Linux checks passed with strict Clippy, formatting, all targets, locked release build, JPEG smoke render, Behave, unittest, regenerated raw fixture equality and flake8 on all changed Python files. No push or hosted run was requested. Remaining engineering limits include string-based OBJ errors, no seed-dependent sampling, no secondary-ray counter, no direct per-host timing on macOS or Windows, and no separate 8K render. The renderer uses classic Phong illumination, not a path-integrated physical light transport model.

## Regenerated CC0 mesh runs

Using the same camera settings and a new 4,428-triangle pot, the Python 320 × 160 trace took 24.48 s and PPM serialization took 0.143 s. The accelerated release Rust trace at that size took 124.34 ms on one thread and 67.99 ms on four. These measurements overlapped the Cathedral job and are unsuitable for isolated speedup estimates.

| New render | Objects | Trace | JPEG | Total | Bytes |
|---|---:|---:|---:|---:|---:|
| Teapot 1600 × 800 | 4,429 | 3.131 s | 0.149 s | 3.306 s | 210080 |
| Epsilon 3840 × 2160 | 10,811 | 225.843 s | 1.024 s | 227.029 s | 4196141 |

Both used the release commands in the README. Preview inspection caught a discontinuity in the first handle sweep. Aligning each section with its local tangent fixed the silhouette. The ten Night Signals scenes do not load these meshes.
