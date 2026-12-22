# Night Signals

Ten original scenes, traced natively from geometry in [src/noir](../src/noir). Each original is a 3840 × 2160 RGB JPEG at quality 98 with 4:4:4 sampling. The measured release runs used four logical DO-Premium-Intel CPUs, four deterministic primary samples per pixel and recursion depth four. Render time includes lens diffusion. JPEG time includes display mapping and quantization. Total includes scene assembly, BVH construction, rendering, encoding, full decode verification and writing. Host load varied.

## Reproduce the series

Run from the root with stable Rust. To preserve the committed originals, this shell example writes to the ignored preview directory. The production files are under `images/noir/`.

```sh
mkdir -p previews
cargo build --release --locked
for scene in last-exit ghost-frequency floodline seed-vault aphelion spin-cycle night-shift iris-assembly mirage-club polar-relay; do
  cargo run --release --locked -- render "$scene" --width 3840 --height 2160 --samples 4 --depth 4 --threads 4 --gamma --tone --quality 98 --output "previews/$scene.jpg"
done
cargo run --locked --example contact -- previews/contact.jpg
```

The contact command reads the committed originals. It validates every decode and takes reduced-resolution JPEG samples to assemble a new sheet. Supply a second directory argument to save 960- and 1920-pixel viewing copies. The original renders never pass through an external image converter.

## Visual methods and limits

The reflective surfaces and glass trace secondary rays. Transmission follows Snell’s law, with Schlick weighting for reflective glass and total internal reflection handling. The light model remains stylized. Phong point lights cast hard shadows. Luminous sign geometry has constant radiance and enters reflections. There is no global illumination solver or volumetric light scattering. Color fades exponentially with ray distance. Wet surfaces use a spatially varying shading normal. The aurora, sun and planet are analytic shading functions. Three scales of separable blur spread bright samples over a linear frame before Reinhard tone mapping and gamma encoding.

Each scene received a 640 × 360 composition pass and a refined UHD render. Last Exit also received a 768 × 432 check. Visual review used reduced decodes of the final files, with separate full-resolution decode and dimension checks. Small lettering, cables and narrow highlights can alias at reduced sizes. The first delivered Last Exit is unchanged.

## Measurements

| Original | Objects | Render | JPEG | Total | Bytes |
|---|---:|---:|---:|---:|---:|
| [Last Exit](../images/noir/last-exit.jpg) | 2600 | 57.944486133s | 1.002597751s | 59.066558507s | 3101234 |
| [Ghost Frequency](../images/noir/ghost-frequency.jpg) | 1596 | 74.439408783s | 1.004607888s | 75.562560907s | 3080065 |
| [Floodline](../images/noir/floodline.jpg) | 1358 | 139.624786309s | 1.008211938s | 140.765558521s | 2524354 |
| [Seed Vault](../images/noir/seed-vault.jpg) | 1906 | 102.493621526s | 991.022648ms | 103.621079721s | 4163805 |
| [Aphelion](../images/noir/aphelion.jpg) | 1642 | 97.458120814s | 983.919314ms | 98.575453971s | 3049789 |
| [Spin Cycle](../images/noir/spin-cycle.jpg) | 2141 | 176.936365547s | 984.624506ms | 178.053893607s | 4091164 |
| [Night Shift](../images/noir/night-shift.jpg) | 1762 | 115.011648741s | 1.047848819s | 116.169498022s | 2404713 |
| [Iris Assembly](../images/noir/iris-assembly.jpg) | 790 | 78.18216382s | 1.045959638s | 79.339864406s | 2462700 |
| [Mirage Club](../images/noir/mirage-club.jpg) | 2058 | 84.716148901s | 976.230069ms | 85.817674455s | 3436248 |
| [Polar Relay](../images/noir/polar-relay.jpg) | 2316 | 45.781993721s | 974.262442ms | 46.874034717s | 2936873 |

## Review notes

**Last Exit** — The first composition cropped the lettering. Lowered the canopy, moved the sign onto the fascia, shifted the sun between the palms, corrected duplicated car trim and added distant antenna lights. The preserved UHD frame shows all the text and clean tail lamp bands. The foreground ripples break their reflection into short red streaks.

**Ghost Frequency** — The first console obscured its own fader tracks. Raised the viewpoint, added calibration marks, thickened scope grid lines and reduced interior haze.

**Ghost Frequency final** — The fader banks, reel spokes and waveform all read clearly. Bright dots along the scope are real screen geometry.

**Floodline** — Reduced the green veil, moved the train forward, numbered gates and added a cab grille. The final headlight streaks and descending numbers lead toward the train. Lanterns are deliberately cropped at the top.

**Seed Vault** — Added six curved tendrils, separated the petals from the glass surface and reduced the luminous kernel. The finished core refracts the green seed into a larger disc. Violet edges and the instrument panel stay distinct.

**Aphelion** — Replaced the overlapping lunar silhouettes with a single banded sphere and inclined rings. The final crescent clears the gantry, APX7 is legible, and the blue engines reflect below the launch pad.

**Spin Cycle** — Raised and tightened the sign, extended the laundry bank and reduced the soap sphere count. The final drum reflections repeat the tile grid and cyan lights. The cart cuts across the numbered machines.

**Night Shift** — The preview had a wall cutting through the rear shelves and identical signs down the alley. Set the alley back, varied its signs and filled the counter with numbered menu boards. The final row of lanterns, bowls and empty stools contrasts with blue reflected lettering.

**Iris Assembly** — Pulled both status displays inward and reduced the glowing pupil to expose the lens. The completed image resolves the aperture ticks, paired manipulators and cable loops against the striped wall.

**Mirage Club** — Framed both striped floats, added palms and deck lamps, and kept the stepped façade clear of the palms. The pool ripples carry the sign and warm edge lighting down to the lower frame.

**Polar Relay** — Added a backing behind the call sign, braces, window mullions and an antenna cable. The final image separates the lettering from the distant receiver. The red dishes, warm cabin and aurora all reflect in the ice. The first UHD process stopped before output. Timing covers the complete retry.
