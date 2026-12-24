# RayKit gallery

Open the root `index.html` directly or run `python3 -m http.server 8000 --bind 127.0.0.1` from the checkout and visit <http://127.0.0.1:8000/>. The gallery runs offline. The repository links require internet access.

Scroll through all 20 works or jump to `#night-signals` or `#day-studies`. Press Enter on a focused image to open it in 4K. Left and right arrow keys cycle through both collections. In the viewer, choose 100% and scroll to inspect details. Escape returns to the gallery.

For static hosting, copy only the following paths with their directory layout intact. No compilation or external fonts are required.

- `index.html`, `LICENSE`, `robots.txt`, `sitemap.xml`, `llms.txt`, `humans.txt`, `manifest.json`, `_headers`, `_redirects`
- `404.html` and `404.css` at the site root for missing pages
- `favicon.svg`, `favicon.ico`, `apple-touch-icon.png`
- `web/style.css`, `web/gallery.js`, `web/locale.js`, `web/fonts/`
- `docs/bonus/*.jpg` for the seven bonus studies
- `docs/images/noir/` and `docs/images/folio/` for the responsive previews
- `images/noir/` and `images/folio/` for the original JPEGs

Regenerate previews from the repository root with `cargo run --locked --example contact -- contact.preview.jpg docs/images/noir`. The two preview widths are 960 and 1920 pixels. Each one also has an AVIF copy, with the JPEG as fallback. Run `python web/avif.py` with Pillow installed after changing a preview. Barlow Condensed Bold is bundled from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) under the [SIL Open Font License](fonts/OFL.txt).

Run `python3 web/check_site.py` with Python 3.11+ to validate the gallery. Netlify adds `--publish` to stage referenced assets and the Dutch and German pages in a fresh `dist/`. See [Languages](../docs/i18n.md). Nonproduction builds request no indexing. The wildcard robots policy allows public search and AI crawlers.

`/humans.txt` follows the [humanstxt.org](https://humanstxt.org/) format and is served as `text/plain` from the site root; the homepage links to it with `<link rel="author" href="/humans.txt" type="text/plain">`. Edit `humans.txt` directly when the team or software list changes and update its `Last update` date.

## Lighthouse gate

Every Netlify build audits the staged site with `@netlify/plugin-lighthouse` and fails the deploy below 100 in performance, accessibility, best practices or SEO. The thresholds are in `netlify.toml`, and the default mobile profile applies. The plugin makes one run per build and has no median option. Read the scores and any failed audits in the deploy log. Fix the page instead of lowering a threshold.
