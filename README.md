# ray-tracer

A ray tracer written in pure Python, following Jamis Buck's *The Ray Tracer Challenge*. Every feature is specified as a Gherkin scenario and tested with [behave](https://behave.readthedocs.io/).

![Teapot](docs/images/teapot.png)

## Gallery

Each image comes from the script of the same name in `render/`. The 3D scenes were rendered at 800 pixels wide for this page; the scripts' own defaults are larger (most are 1600×800).

| | |
|:---:|:---:|
| ![Cones](docs/images/cones.png)<br>**Cones** · `render_cones.py` | ![Cubes](docs/images/cubes.png)<br>**Cubes** · `render_cubes.py` |
| ![Reflections](docs/images/reflections.png)<br>**Reflections** · `render_reflections.py` | ![Refractions](docs/images/refractions.png)<br>**Refractions** · `render_refractions.py` |
| ![Patterns](docs/images/patterns.png)<br>**Patterns** · `render_patterns.py` | ![Groups](docs/images/groups.png)<br>**Groups (hexagon)** · `render_groups.py` |
| ![Teapot](docs/images/teapot.png)<br>**Utah teapot (OBJ)** · `render_teapot.py` | ![Planes](docs/images/planes.png)<br>**Planes** · `render_planes.py` |
| ![Shadows](docs/images/shawdows.png)<br>**Shadows** · `render_shawdows.py` | ![Scene](docs/images/scene.png)<br>**Scene** · `render_scene.py` |
| ![Sphere](docs/images/sphere.png)<br>**Shaded sphere** · `render_sphere.py` | ![Circle](docs/images/circle.png)<br>**Sphere silhouette** · `render_circle.py` |
| ![Clock](docs/images/clock.png)<br>**Clock** · `render_clock.py`¹ | ![Projectile](docs/images/projectile.png)<br>**Projectile**² |
| ![Stripes](docs/images/stripes.png)<br>**Stripes**² | |

¹ The clock and projectile draw single pixels; their dots are enlarged here so they show up.
² There is no script for these two in the repo. The images are the PPMs already in `images/`, converted to PNG.

## What it does

- **Shapes:** spheres, planes, cubes, cylinders, cones, triangles and groups
- **Models:** Wavefront OBJ files (`v`, `vn`, `f` with polygons and `v/vt/vn` indices), triangulated into a group
- **Shading:** Phong lighting, shadows, reflection, refraction with Schlick's approximation
- **Patterns:** stripes, gradients, rings and checkers
- **Camera:** any resolution and field of view, positioned with a view transform

Not done yet: smooth triangles and CSG. Their specs are waiting in `tmp/`.

## Requirements

Python 3 and the standard library; the renderer has no dependencies. The tests need behave:

```bash
pip install behave
```

## Rendering

Run a script from the repo root, because output paths are relative:

```bash
python3 render/render_sphere.py
python3 render/render_teapot.py          # 200×100 by default
python3 render/render_teapot.py 400 200  # or give a size
```

Each script writes a PPM file to `images/`. macOS Preview opens PPM directly. To get a PNG:

```bash
magick images/teapot.ppm teapot.png                       # ImageMagick
sips -s format png images/teapot.ppm --out teapot.png     # macOS
```

Rendering is slow because it is pure Python and has no acceleration structure. Roughly, at 800×400: the sphere scenes take 1 to 2.5 minutes each, and the teapot at 400×200 takes about 9 minutes. To make a scene faster, lower the size passed to `camera(...)` near the end of its script.

## Tests

```bash
behave
```

This runs all 282 scenarios in `features/`. CI runs the same suite, plus a flake8 check, on pushes and pull requests to master.

## Layout

| Path | Contents |
|---|---|
| `*.py` | The renderer: tuples, matrices, rays, shapes, materials, patterns, world, camera, canvas, OBJ parser |
| `features/` | Gherkin specs, with their step definitions in `features/steps/` |
| `render/` | One script per scene |
| `files/` | Model files: `teapot-low.obj` (240 triangles) and the `triangles.obj` test fixture |
| `images/` | PPM output from the render scripts |
| `docs/images/` | The PNGs on this page |
| `tmp/` | Specs for chapters not built yet |

The low-poly teapot comes from the University of Utah's CS 6620 course materials.
