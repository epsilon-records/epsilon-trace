# Ray Tracer

![Epsilon — The Cathedral of Light, with a crystal suspended between gilded arches](docs/images/epsilon.jpg)

**Epsilon — The Cathedral of Light** · [Full 3840 × 2160 JPEG](images/epsilon.jpg) · [Scene source](render/render_epsilon.rs)

A native Rust renderer built from a Python implementation of Jamis Buck’s *The Ray Tracer Challenge*. The camera follows the nave past paired bronze spheres toward a refracting crystal. The arches, layered dial and orbiting beads are procedural. The floor reflects the scene through recursive rays.

## Day Studies

Nine scenes use sampled sky light, a diffuse bounce and a thin lens. Blue Divide layers procedural ridges and tree silhouettes. [Compare native-resolution crops](docs/day-studies-crops.jpg).

[Contact sheet](docs/day-studies.jpg) · [Scene definitions](src/folio/mod.rs) · [Rendering notes and measurements](docs/day-studies.md)

**Blue Divide** | **Meridian**
--- | ---
[![Mist settles between ridges at sunrise.](docs/images/folio/blue-divide.jpg)](images/folio/blue-divide.jpg) | [![Slatted light crosses a gallery staircase.](docs/images/folio/meridian.jpg)](images/folio/meridian.jpg)

**Rosso** | **Pressure**
--- | ---
[![A crimson concept coupe on a polished floor.](docs/images/folio/rosso.jpg)](images/folio/rosso.jpg) | [![Copper pipes cross a corridor of steel tanks.](docs/images/folio/pressure.jpg)](images/folio/pressure.jpg)

**Outer Mark** | **Fern House**
--- | ---
[![A white beacon stands on an offshore rock.](docs/images/folio/outer-mark.jpg)](images/folio/outer-mark.jpg) | [![Greenery fills a pitched garden enclosure.](docs/images/folio/fern-house.jpg)](images/folio/fern-house.jpg)

**Westward** | **Bitter Orange**
--- | ---
[![A tower canyon opens into haze.](docs/images/folio/westward.jpg)](images/folio/westward.jpg) | [![Three citrus fruits rest on wood.](docs/images/folio/bitter-orange.jpg)](images/folio/bitter-orange.jpg)

**Coil** | **Trade Winds**
--- | ---
[![A bronze spiral rises from the plaza.](docs/images/folio/coil.jpg)](images/folio/coil.jpg) | [![Turbines recede into sea mist.](docs/images/folio/trade-winds.jpg)](images/folio/trade-winds.jpg)

## Night Signals

~~~sh
git clone https://github.com/epsilon-records/epsilon-trace.git
cd epsilon-trace
~~~

[Open the gallery](index.html) after cloning, or run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and visit <http://127.0.0.1:8000/>. Choose a preview below for the 3840 × 2160 original. [Scene notes and reproduction commands](docs/noir.md) · [Static site files](web/README.md)

| Night Signals | 4K gallery |
|---|---|
| **01 · Last Exit**<br>[![A red coupe waits at the last fuel stop under a striped sunset.](docs/images/noir/last-exit.jpg)](images/noir/last-exit.jpg) | **02 · Ghost Frequency**<br>[![Twin reels turn above a glowing waveform and a bank of faders.](docs/images/noir/ghost-frequency.jpg)](images/noir/ghost-frequency.jpg) |
| **03 · Floodline**<br>[![Train headlights cut across the water below the numbered gates.](docs/images/noir/floodline.jpg)](images/noir/floodline.jpg) | **04 · Seed Vault**<br>[![Violet tendrils cradle a green seed behind a glass lens.](docs/images/noir/seed-vault.jpg)](images/noir/seed-vault.jpg) |
| **05 · Aphelion**<br>[![Blue thrusters light the pad beneath a ringed planet.](docs/images/noir/aphelion.jpg)](images/noir/aphelion.jpg) | **06 · Spin Cycle**<br>[![An abandoned cart catches the blue glow of the washer doors.](docs/images/noir/spin-cycle.jpg)](images/noir/spin-cycle.jpg) |
| **07 · Night Shift**<br>[![Paper lanterns light the empty stools at a late-night noodle counter.](docs/images/noir/night-shift.jpg)](images/noir/night-shift.jpg) | **08 · Iris Assembly**<br>[![Two robotic arms reach toward the pupil of an enormous camera.](docs/images/noir/iris-assembly.jpg)](images/noir/iris-assembly.jpg) |
| **09 · Mirage Club**<br>[![Striped floats drift through a neon reflection in the hotel pool.](docs/images/noir/mirage-club.jpg)](images/noir/mirage-club.jpg) | **10 · Polar Relay**<br>[![Red dishes scan the aurora beyond a cabin on the ice.](docs/images/noir/polar-relay.jpg)](images/noir/polar-relay.jpg) |

## Render locally

Install stable Rust with [rustup](https://rustup.rs/). Run from the repository root. Cargo fetches dependencies using the committed lockfile. No Python runtime or image converter is required.

```sh
cargo build --locked --release
cargo run --release -- render teapot --width 1600 --height 800 --samples 4 --output images/teapot.jpg
cargo run --release -- render epsilon --width 3840 --height 2160 --samples 4 --depth 3 --gamma --quality 98 --progress --output images/epsilon.jpg
```

For a quick composition check, use `cargo run --release -- render epsilon --width 400 --height 225 --depth 3 --gamma --output composition.preview.jpg`.

| Argument | Behavior |
|---|---|
| `render NAME` or `bench NAME` | Render saves a JPEG. Bench times the same pipeline through decode without writing. |
| `--width W --height H` | Default 800 × 400. Each dimension is a positive 16-bit integer. Allow 24 bytes per pixel for the frame plus encoding buffers. |
| `--samples N` | Default one center ray. Use square counts such as 4 or 9 for a regular grid. Sampling is deterministic with no random seed. |
| `--depth N` | Secondary ray limit, default 4, range 0–32. |
| `--quality Q --output PATH` | Quality 1–100, default 98. Defaults to `images/NAME.jpg`. Use a pre-existing directory. Existing files are replaced. |
| `--gamma --tone` | Independent opt-ins. Reinhard compression precedes a power of 1/2.2 when both are enabled. |
| `--threads N --brute --progress` | Rayon chooses its thread count by default. Brute disables the BVH. Progress prints completed rows as a percentage and an ETA. |
| `--obj FILE` | Replace the mesh in the teapot scene. Uses the same Z-up orientation and 0.1 scale. |

## Gallery

![Jade ceramic teapot](docs/images/teapot.jpg)

| Geometry | Light | Studies |
|---|---|---|
| ![Cones](docs/images/cones.jpg) | ![Reflections](docs/images/reflections.jpg) | ![Patterns](docs/images/patterns.jpg) |
| ![Cubes](docs/images/cubes.jpg) | ![Refractions](docs/images/refractions.jpg) | ![Stripes](docs/images/stripes.jpg) |
| ![Groups](docs/images/groups.jpg) | ![Shadows](docs/images/shawdows.jpg) | ![Planes](docs/images/planes.jpg) |
| ![Sphere](docs/images/sphere.jpg) | ![Scene](docs/images/scene.jpg) | ![Circle](docs/images/circle.jpg) |
| [![Clock](docs/images/clock.png)](docs/images/clock.jpg) | [![Projectile](docs/images/projectile.png)](docs/images/projectile.jpg) | |

Use the exact scene names below. The historical spelling `shawdows` is intentional. The original scene and shadows scripts build the same world with the current lighting model. The stripes definition was recovered from `d11ffd9:render_patterns.py`. Clock and projectile plot points directly into the framebuffer.

```sh
for scene in cones cubes groups patterns planes reflections refractions scene shawdows stripes; do
  cargo run --release -- render "$scene"
done
for scene in circle sphere; do
  cargo run --release -- render "$scene" --width 400 --height 400
done
cargo run --release -- render clock --width 600 --height 600
cargo run --release -- render projectile --width 900 --height 550
cp images/*.jpg docs/images/
```

## From scene to JPEG

1. Compose affine group transforms, cache inverse and inverse-transpose matrices, and precompute triangle edges. Finite world-space boxes form a median-split BVH. Infinite objects are tested separately.
2. Rayon schedules independent scanlines. The camera casts perspective rays. Shadow traversal stops at an occluder. Transparent hits collect sorted intersections to track changes of refractive index.
3. Phong shading evaluates transformed stripes, gradients, rings and checkers. Reflection and refraction use geometric offsets, total internal reflection and Schlick weighting.
4. Linear RGB stays in double precision until export. After optional display transforms, channels are clamped and rounded. The Rust encoder writes 4:4:4 JPEG directly from RGB8. The CLI decodes and checks dimensions before saving.

Both parsers handle indexed positions, normals, texture coordinates, groups, objects, smoothing and projected ear clipping. Smooth normals use `(1-u-v)N1 + uN2 + vN3`. UVs are metadata. Material libraries and UV texture shading are unsupported. See [the OBJ contract and Python reference](docs/reference.md). The CLI enables warped-quad compatibility mode. Library callers can use `obj::parse(text, false)` for strict planarity.

## Measurement and validation

With the previous 240-triangle model on four DO-Premium-Intel logical CPUs, the Python teapot took 15.91 s in the final run and 34.04 s in the initial run to trace at 320 × 160. Rust took 60.86 ms on one thread and 16.88 ms on four with acceleration. These individual measurements exclude serialization. See [the run report](docs/measurements.md) for settings, limitations, timings and Epsilon feature coverage.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo bench --bench trace -- --quick
cargo run --release -- bench teapot --width 320 --height 160 --threads 1 --brute
```

The Python modules at repository root and `render/*.py` remain the mathematical reference. Historical and regenerated `images/*.ppm` are Python outputs. Run `python3 tests/reference_pixels.py` to refresh linear RGB fixtures. Rust integration tests compare nine scenes at absolute tolerance 1e-8 per channel, independently of JPEG compression.

## Credits

© 2020 Nate Houk. First-party work is source-available under the [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE). See [scope and third-party notices](#license-scope-and-third-party-material).

[Scenario coverage](docs/coverage.md) maps all 288 Behave cases to 284 named Rust checks and four PPM-only Python checks.

## License scope and third-party material

The [root license](LICENSE) covers original first-party work for which the project holds the necessary rights. It uses [MIT + NO CLAUDE License 1.0](https://github.com/the-shop/mitnc/blob/c60939f0d38bcd3368c16680de33d2cf96adb87a/LICENSE) with the existing copyright attribution. It is source-available. The custom identifier is `LicenseRef-MITNC-1.0`.

Both original OBJ assets are dedicated under [CC0 1.0](files/README.md).

Third-party material retains its existing terms and notices. This includes the following material identified in the project history at `dfa02e9` and corresponding excerpts in later tests and documentation.

- Book scenarios in `features/*.feature` and `tmp/*.feature` and third-party excerpts in `features/steps/` draw on Jamis Buck’s *The Ray Tracer Challenge*. The coverage index and Rust fixtures quote scenario names and example values.
- Barlow Condensed is bundled under the [SIL Open Font License](web/fonts/OFL.txt).
- Cargo and Python dependencies retain their respective licenses.

The current license does not purport to change grants made for earlier versions. The following historical MIT notice is preserved for material previously supplied under those terms.

```text
MIT License

Copyright (c) 2020 Nate Houk

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
