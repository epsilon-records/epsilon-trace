# Epsilon Ray Tracer gallery

Open the root `index.html` directly or run `python3 -m http.server 8000 --bind 127.0.0.1` from the checkout and visit <http://127.0.0.1:8000/>. The gallery runs offline. The repository links require internet access.

Use the left and right arrow keys to change scenes. Enter opens the focused control. In the viewer, choose 100% and scroll to inspect details. Escape returns to the gallery.

For static hosting, copy only the following paths with their directory layout intact. No compilation or external fonts are required.

- `index.html`, `LICENSE`
- `web/style.css`, `web/gallery.js`, `web/fonts/`
- `docs/images/noir/` for the responsive previews
- `images/noir/` for the original JPEGs

Regenerate previews from the repository root with `cargo run --locked --example contact -- contact.preview.jpg docs/images/noir`. The two preview widths are 960 and 1920 pixels. Barlow Condensed Bold is bundled from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) under the [SIL Open Font License](fonts/OFL.txt).
