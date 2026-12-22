# Implementation checklist
- [x] Audit. Behave baseline 282 scenarios. Original 12×6 teapot 1.32 s on DO-Premium-Intel. Only render_teapot consumes OBJ. Its 128 faces include textured quads and explicit normals. Parser drops attributes and smoothing, accepts invalid relative indices and always fans. Triangle hits lose barycentrics. Group traversal inverts every child transform per ray. CI runs Behave and flake8.
- [x] OBJ and smooth shading
- [x] Python validation, PPM and commit. Behave 284, unittest 5, blocking lint clean. 80×40 preview 2.2 s, 320×160 render 34.04 s, PPM write 0.100 s. All 15 P3 files checked.
- [x] Native renderer, raw 24×12 Python comparison at 1e-8. Follow-up completed 284 named Rust scenarios. Four PPM-only checks remain in Python.
- [x] Optimization, CLI, benchmarks and validation commit
- [x] JPEG gallery. 15 decoded pairs, stripes recovered from d11ffd9.
- [x] Original Cathedral previews and 4K. 2435 objects, 186.252 s tracing, 0.985 s encoding. Decoded and inspected. Raw parity now covers nine Python scenes.
- [x] CI, documentation and final report. Local validation passed. See docs/measurements.md for limitations.
- [x] Follow-up audit. All 288 expanded scenarios mapped in docs/coverage.md. Changed Python files lint clean. Local Linux CI commands passed.
- [ ] Hosted macOS, Windows and Linux CI unobserved. Local commits only.

The initial Python commit preceded Rust. The archived smooth-triangle specification and the linear cone fix came after Rust work started. Exhaustive scenario mapping followed the gallery. The commit history records this sequencing deviation.
- [x] Item 381. Adopted MITNC-1.0 at c66f1c7 for first-party material. Prior notices and provenance caveats are in the README appendix.
- [x] Item 379. Ten original scenes rendered, inspected and decoded at UHD. Settings, measured timings and review notes are in docs/noir.md. The first Polar Relay attempt ended without output and a clean retry succeeded.
- [x] Item 382. Restored canonical standalone MITNC text. Scoped historical grants and Jamis Buck credits appear in README.
- [x] Items 384–385. Compared both old meshes with primary downloads, then replaced them with independently generated CC0 geometry. Regenerated the reference pixels and affected renders. See files/README.md.
- [x] Item 380. Offline gallery and linked README previews tested in Chromium at 320, 390, 768 and 1440 pixels wide.
