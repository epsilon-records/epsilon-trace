# Two small CPU renders

Each scene link opens a lossless frame. All six runs per combination
produced identical decoded pixels within that combination. Every foreground
mask matched Python 2021. Mean absolute error (MAE) uses all RGB channels
on a 0–255 scale. Maximum channel error was one level across the suite.

| Renderer | Scene | Wall ms (MAD) | Render ms (MAD) | Encode + write ms (MAD) | RGB MAE |
|---|---|---:|---:|---:|---:|
| Python 2021 | [solo](solo-original.png) | 1447.573 (44.805) | 1244.896 (86.472) | 46.323 (20.692) | 0.000000 |
| Python 2021 | [trio](trio-original.png) | 3881.102 (237.787) | 3654.195 (222.071) | 35.244 (2.848) | 0.000000 |
| Python corrected | [solo](solo-corrected.png) | 1263.067 (73.781) | 1126.591 (118.045) | 21.329 (6.521) | 0.000000 |
| Python corrected | [trio](trio-corrected.png) | 4312.715 (255.523) | 4055.158 (235.751) | 38.351 (12.212) | 0.000000 |
| RayKit · 1 thread | [solo](solo-rust1.png) | 11.732 (1.584) | 6.201 (2.528) | 0.315 (0.007) | 0.000000 |
| RayKit · 1 thread | [trio](trio-rust1.png) | 21.619 (2.253) | 9.559 (2.066) | 0.396 (0.051) | 0.000000 |
| RayKit · 4 threads | [solo](solo-rust4.png) | 13.902 (1.898) | 4.023 (1.870) | 0.264 (0.026) | 0.000000 |
| RayKit · 4 threads | [trio](trio-rust4.png) | 23.250 (2.303) | 9.808 (0.224) | 0.380 (0.052) | 0.000000 |
| Tachyon · 1 thread | [solo](solo-tachyon.png) | 4.668 (0.451) | 0.500 (0.000) | 0.100 (0.000) | 0.084418 |
| Tachyon · 1 thread | [trio](trio-tachyon.png) | 7.299 (2.272) | 0.800 (0.100) | 0.100 (0.000) | 0.213397 |
| POV-Ray · 1 thread | [solo](solo-povray.png) | 771.310 (45.829) | 4.000 (2.000) | — | 0.000000 |
| POV-Ray · 1 thread | [trio](trio-povray.png) | 715.423 (30.739) | 5.000 (0.000) | — | 0.000362 |

## Which Python?

[293eee0](https://github.com/epsilon-records/raykit/commit/293eee036148e45b533431d13c3b6e375b4ca224)
is Nate Houk’s 14 February 2021 “Implement obj_files tests” commit.
It is the direct parent of [Claude’s OBJ parser fix](https://github.com/epsilon-records/raykit/commit/8ee9c067d680cd74472027053d5e619d308c59ce)
from 13 December 2026. Check with `git log -3 --format=fuller 8ee9c06`.
That makes it the last pre-agent version identified in this history.
Metadata cannot establish how each line was written. We extracted unmodified
root Python modules with Git and supplied the same new scene driver to both
snapshots. “Corrected” uses RayKit master at cf71c45, including the later
[d44f6be reference fixes](https://github.com/epsilon-records/raykit/commit/d44f6be1af0d40782706fc4a811530fd4043d01e).
These scenes exercise sphere normals but bypass the OBJ parser, groups and
smooth triangles. Neither the old teapot timings nor the gallery are inputs.

## Shared inputs

[One sphere](solo.txt) and [three spheres](trio.txt) list XYZ center and
linear RGB per unit sphere. The second scene adds overlap and shadow tests.
All use a square 96 × 96 frame, origin looking down −Z, +Y up, image right
−X, 60° field of view, one center ray per pixel, black background, hard
shadows, white light at (3, 5, 0), constant intensity, ambient 0.1 and
Lambert diffuse 0.9. No gloss, reflection or transmission. Depth setting
4 has no effect on these opaque matte surfaces. Tachyon uses a tiny
0.001-radius light and an explicit frustum shifted half a pixel to align
its sample grid (see [camera implementation](https://sources.debian.org/src/tachyon/0.99~b6%2Bdsx-14/src/camera.c/)).
POV-Ray uses linear file gamma. All emit uncompressed 8-bit RGB PPM.

## Measurement

On 22 December 2026, Debian 13.8 x86-64, DO-Premium-Intel VM, CPUs 0–3
allowed, no finite cgroup v2 cpu.max on the process path.
Linux CPU pressure (some, 10-second average) was 82.22% at the start
and 79.27% at the end. Other jobs competed for CPU throughout.
CPython 3.13.5, rustc 1.100.1, Cargo release with committed lockfile and no custom CPU flags.
RayKit uses the library camera with one or four Rayon workers, including
pool startup. One worker is the serial baseline. Both Python versions
use their own serial camera. Independent CPU renderers from signed
Debian trixie amd64 packages, with local builds and downloads excluded:

* [POV-Ray](https://github.com/POV-Ray/povray) 3.7.0.10,
  [Debian 1:3.7.0.10-3+b2](https://packages.debian.org/trixie/povray),
  AGPL-3.0-or-later core, +WT1.
* [John Stone’s Tachyon](https://deb.debian.org/debian/pool/main/t/tachyon/tachyon_0.99~b6+dsx.orig.tar.xz) 0.99,
  [Debian 0.99~b6+dsx-14](https://packages.debian.org/trixie/tachyon-bin-nox),
  BSD-3-Clause core, serial library and -numthreads 1.

[Raw trials](results.json) follow execution order. Each block discards one
warmup then runs five fresh processes sequentially. Wall time runs from
subprocess invocation through exit including startup, parsing, scene setup,
rendering, progress output and file close without fsync. Input conversion
and output checks are outside. Python writes native ASCII P3, the others
binary P6. The second number in each summary pair is median absolute
deviation (MAD), in ms. Fixed order, shared CPU contention, CLI startup
and different writers limit inference, especially on tiny frames.

Render time covers camera call through in-memory frame for Python and Rust.
Encoding includes conversion and write. Tachyon reports Ray Tracing and
Image I/O to 0.1 ms, POV-Ray reports Trace Time to 1 ms without a separate
writer time. These internal boundaries vary by implementation. Use them
for diagnostics only. A zero can indicate rounding.

## Reproduce

From the repository root with full history, stable Rust, Python 3.13,
NumPy 2.5.5 and Pillow 13.0.0, use an empty private directory. On Debian
trixie the following extracts the same packages without system changes.
Have the other shared dependencies installed (check with ldd).

```sh
set -eu
d=$(mktemp -d)
export CARGO_TARGET_DIR="$d/target"
cargo build --locked --release --example benchmark
(
  cd "$d"
  apt-get download povray=1:3.7.0.10-3+b2 tachyon-bin-nox=0.99~b6+dsx-14 \
    libtachyon-serial-0=0.99~b6+dsx-14 libsdl1.2debian libboost-thread1.83.0
  for f in *.deb; do dpkg-deb -x "$f" .; done
  ln -s libtachyon-serial.so.0 usr/lib/x86_64-linux-gnu/libtachyon.so.0
)
mkdir "$d/run"
PATH="$d/usr/bin:$PATH" LD_LIBRARY_PATH="$d/usr/lib/x86_64-linux-gnu" \
  python3 benchmarks/run.py "$d/run"
echo "$d/run"
python3 benchmarks/verify.py  # checks the committed frames and statistics
```
