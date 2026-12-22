# Scaling and secondary rays

Run the [same setup](../README.md#reproduce) with a fresh empty output
directory and append `--extended` to the run.py command on Linux. Compare
the resulting PNGs and [raw trials](results.json) with this directory.
Run `python3 benchmarks/extended/report.py` to validate the published data
and regenerate the table. Use Python with assertions enabled.

One warmup precedes three measured process launches per row, run serially in
table order on a shared four-vCPU DO-Premium-Intel host. Wall includes
startup, parsing, scene and optional BVH construction, rendering and PPM
output. Trace uses each renderer’s internal timer as in the first suite.
Parentheses show median absolute deviation from the median. CPU pressure
is the median ratio of Linux system-wide CPU PSI “some” microseconds to
elapsed microseconds around each launch. This counts time when at least
one runnable task waited, including unrelated jobs and the benchmark’s own
threads. Short windows can be noisy. PSI updates in batches and the clock excludes counter reads, so very short trials can report 0% or exceed 100%. These timings cannot isolate scaling
from changes in host load.

* Mirror and glass use 40 × 40 pixels, two coloured neighbours and a
  sphere with reflection 0.8 or transmission 0.8 and index 1.5. Tachyon’s
  scene adapter lacks bending by index and skips glass. POV-Ray uses
  rgbt transmission. Material, shadow and recursion conventions vary.
* Patch uses 32 triangles at 20 × 20. Mesh uses 4,608 at 96 × 96.
  Both sample the same paraboloid. Rust tree rows enable the BVH.
  Other Rust rows scan objects directly. Suffixes indicate thread count.
* Large repeats the first suite’s trio at 1,440 × 1,440 (2.07 megapixels).
  Python runs the smaller matched workloads only to bound runtime.
  External engines use one thread each.

Each link shows the warmup frame. All measured frames must decode identically
to it. Errors compare RGB bytes to historical Python where run and otherwise
to single-thread brute-force Rust. Mask Δ counts pixels changing between
black and nonblack. All Rust variants must agree byte for byte.

| Scene | Frame | Wall ms (MAD) | Trace ms (MAD) | CPU pressure | MAE | Max | Mask Δ |
|---|---|---:|---:|---:|---:|---:|---:|
| mirror | [original](mirror-original.png) | 1627.439 (157.969) | 1276.252 (162.774) | 85% | 0.00000 | 0 | 0 |
| mirror | [corrected](mirror-corrected.png) | 1182.483 (8.635) | 930.857 (54.932) | 89% | 0.00000 | 0 | 0 |
| mirror | [rust1](mirror-rust1.png) | 8.034 (0.342) | 0.713 (0.006) | 86% | 0.00000 | 0 | 0 |
| mirror | [rust4](mirror-rust4.png) | 10.320 (1.793) | 2.427 (0.937) | 95% | 0.00000 | 0 | 0 |
| mirror | [tachyon](mirror-tachyon.png) | 4.359 (1.602) | 0.100 (0.000) | 102% | 0.12771 | 1 | 0 |
| mirror | [povray](mirror-povray.png) | 844.612 (10.217) | 1.000 (0.000) | 87% | 0.00021 | 1 | 0 |
| glass | [original](glass-original.png) | 1155.008 (57.830) | 992.785 (70.775) | 90% | 0.00000 | 0 | 0 |
| glass | [corrected](glass-corrected.png) | 1685.416 (90.330) | 1418.429 (144.750) | 90% | 0.00000 | 0 | 0 |
| glass | [rust1](glass-rust1.png) | 2.722 (0.050) | 0.829 (0.035) | 0% | 0.00000 | 0 | 0 |
| glass | [rust4](glass-rust4.png) | 11.403 (1.095) | 3.879 (1.036) | 99% | 0.00000 | 0 | 0 |
| glass | [povray](glass-povray.png) | 905.058 (35.119) | 6.000 (3.000) | 88% | 2.79833 | 42 | 0 |
| patch | [original](patch-original.png) | 2322.589 (7.368) | 2001.232 (64.093) | 79% | 0.00000 | 0 | 0 |
| patch | [corrected](patch-corrected.png) | 2492.606 (486.675) | 2387.281 (541.403) | 84% | 0.00000 | 0 | 0 |
| patch | [rust1](patch-rust1.png) | 10.615 (1.039) | 1.915 (0.323) | 75% | 0.00000 | 0 | 0 |
| patch | [rust-tree1](patch-rust-tree1.png) | 10.263 (2.892) | 0.555 (0.051) | 82% | 0.00000 | 0 | 0 |
| patch | [rust4](patch-rust4.png) | 17.919 (8.522) | 9.618 (8.901) | 85% | 0.00000 | 0 | 0 |
| patch | [rust-tree4](patch-rust-tree4.png) | 10.357 (3.428) | 5.421 (2.240) | 85% | 0.00000 | 0 | 0 |
| patch | [tachyon](patch-tachyon.png) | 10.990 (0.363) | 0.100 (0.000) | 79% | 0.23583 | 1 | 0 |
| patch | [povray](patch-povray.png) | 763.193 (6.168) | 1.000 (0.000) | 73% | 0.00083 | 1 | 0 |
| mesh | [rust1](mesh-rust1.png) | 3743.242 (211.808) | 3716.755 (214.265) | 75% | 0.00000 | 0 | 0 |
| mesh | [rust-tree1](mesh-rust-tree1.png) | 64.430 (14.610) | 41.427 (15.935) | 66% | 0.00000 | 0 | 0 |
| mesh | [rust4](mesh-rust4.png) | 973.370 (30.610) | 948.112 (25.270) | 80% | 0.00000 | 0 | 0 |
| mesh | [rust-tree4](mesh-rust-tree4.png) | 35.173 (4.579) | 10.631 (0.392) | 70% | 0.00000 | 0 | 0 |
| mesh | [tachyon](mesh-tachyon.png) | 52.739 (16.907) | 11.500 (2.100) | 34% | 0.24172 | 1 | 0 |
| mesh | [povray](mesh-povray.png) | 833.660 (4.890) | 47.000 (3.000) | 43% | 0.00061 | 1 | 0 |
| large | [rust1](large-rust1.png) | 1007.374 (107.737) | 915.142 (76.231) | 66% | 0.00000 | 0 | 0 |
| large | [rust4](large-rust4.png) | 569.125 (49.227) | 461.682 (85.228) | 87% | 0.00000 | 0 | 0 |
| large | [tachyon](large-tachyon.png) | 422.481 (84.061) | 346.400 (48.300) | 73% | 0.21548 | 143 | 0 |
| large | [povray](large-povray.png) | 4099.201 (388.909) | 2399.000 (401.000) | 82% | 0.00050 | 144 | 0 |
