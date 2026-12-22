# Day Studies

All imagery comes from original procedural Rust code in [folio](../src/folio/mod.rs). No external models, textures, image inputs or environment maps are used.

## Reproduce

From the repository root, build with `cargo build --release --bin folio --example contact`. Each command below is also a wall-time benchmark. Use a fresh process for each row and record child maximum resident set size with Linux wait4. The arguments select scene, width, strata per axis and output path.

```sh
target/release/folio 0 3840 2 images/folio/blue-divide.jpg
target/release/folio 1 3840 3 images/folio/meridian.jpg
target/release/folio 2 3840 2 images/folio/rosso.jpg
target/release/folio 3 3840 2 images/folio/pressure.jpg
target/release/folio 4 3840 2 images/folio/outer-mark.jpg
target/release/folio 5 3840 2 images/folio/fern-house.jpg
target/release/folio 6 3840 2 images/folio/westward.jpg
target/release/folio 7 3840 2 images/folio/bitter-orange.jpg
target/release/folio 8 3840 2 images/folio/coil.jpg
target/release/folio 9 3840 2 images/folio/trade-winds.jpg
target/release/examples/contact docs/day-studies.jpg docs/images/folio folio
cargo test --release
```

## Lighting and camera

The original gallery uses an independent render path. In these revisions, scenes 1–9 sample a cosine-weighted hemisphere at each visible lighting probe. Rays that escape sample a procedural sky. Rays that hit a sunlit surface return a Lambertian bounce in the surface color, with a visibility ray toward the sun. This replaces the constant ambient term and short occlusion tests. The estimate uses 16 directions, raised to 128 for Meridian. The cache uses a four-pixel spacing at UHD and two pixels below 1000 pixels wide. A 5 × 5 depth and normal filter precedes bilateral interpolation. The regression test changes a red wall to black and checks that only red indirect light drops on a nearby floor.

Direct response uses GGX, Smith masking and Schlick reflectance with RGB normal-incidence reflectance for metals. The diffuse component diminishes with metal content. Camera samples originate on a disk with radius 3–6 mm assuming metre-scale scenes. Each focuses on the plane through the camera target perpendicular to the optical axis. The lens uses cosine-fourth falloff and a fitted film curve. The deterministic four rays per pixel (nine for Meridian) give modest blur. Blue Divide remains a separate image-space landscape with explicit conifer profiles, varied tree spacing and textured near ridges.

## Visual review

[Paired 1:1 crops](day-studies-crops.jpg) show the baseline at left and the revision at right in gallery order. To rebuild, extract the original JPEGs from commit a64b8db, then run `cargo run --release --example compare -- OLD_DIRECTORY images/folio docs/day-studies-crops.jpg`. The sheet copies 640 × 320 decoded pixel regions and encodes the result at quality 98 without resizing.

Render both commits with width 400 and two strata per axis for the preview comparison, except three for the revised Meridian. Values below use decoded 8-bit luma, with population standard deviation for contrast and mean absolute pixel difference for change. These measurements describe the edits and cannot establish photographic realism. Meridian initially fell to a mean of 59.2, prompting a 2.1× exposure adjustment. Pressure fell to 85.5 and received a 1.35× adjustment. The water ripple amplitude falls with squared distance beyond 20 metres to reduce horizon aliasing.

Scene | Old mean | Old SD | New mean | New SD | Mean difference
---|---:|---:|---:|---:|---:
blue-divide  |  157.6 | 73.0 | 159.3 | 71.5 | 2.2
meridian  |  94.9 | 31.4 | 93.6 | 41.9 | 24.5
rosso  |  108.9 | 60.6 | 107.0 | 62.1 | 14.7
pressure  |  128.3 | 37.9 | 101.1 | 45.1 | 30.9
outer-mark  |  174.7 | 49.7 | 158.1 | 56.4 | 20.1
fern-house  |  134.3 | 52.3 | 121.7 | 55.9 | 18.4
westward  |  139.2 | 31.2 | 116.4 | 37.2 | 23.1
bitter-orange  |  45.4 | 36.4 | 50.3 | 40.4 | 7.5
coil  |  163.6 | 33.1 | 139.5 | 50.5 | 25.9
trade-winds  |  197.6 | 13.5 | 175.4 | 22.4 | 22.6

## Remaining limits

In the Meridian wall crop (x 1140–1249, y 800–909), increasing from four camera samples and 64 lighting samples to nine and 128 reduced luma standard deviation from 8.31 to 7.95. This includes surface variation as well as sampling noise. The first UHD pass showed regular spikes on the Blue Divide ridges, so the final pass rounds the crown profile and increases branch variation. Small silhouette gaps and speckle around reflective edges are still visible.

The transport model stops after one diffuse bounce. Secondary reflections omit the diffuse cache. Probe interpolation can miss fine occluders and show blotching in deep shade. The bounce uses base colors and omits the detailed surface textures. The GGX direct term and sharp reflected rays do not form a fully energy-conserving rough reflection integral. Distance fog omits volumetric scattering. There is no spectral refraction, caustic solver or calibrated sensor response.

* Blue Divide has irregular conifer crowns, but repeated slopes remain planar and lack true parallax.
* Meridian has stair posts, tiled flooring and bench slats. Steps retain sharp corners and the room lacks detailed joinery.
* Rosso adds wing mirrors, grille bars, wheel fasteners, sills and seams. Its shell still uses intersecting ellipsoids and lacks interior and glazing thickness.
* Pressure adds flange collars, gauges and streaked metal. Fittings repeat and the gauges lack lettering.
* Outer Mark adds rail posts, broken rock faces and rippled reflections. Its sea is flat geometry and the rocks still show primitive intersections.
* Fern House adds beds, flower stems, petals and leaf veins. Foliage remains opaque with repeated leaf forms.
* Westward adds divided window bays, roadway markings and lamps. Glass does not reveal interiors and the street is empty.
* Bitter Orange adds scattered grains and warm bounce. Peel detail perturbs normals without changing the silhouette.
* Coil adds metal edging and a plinth. The discs intersect and lack brushed anisotropy.
* Trade Winds adds nacelles, tower bands, footings and field texture. Blades have no aerodynamic twist and the ground has no individual grass geometry.

## Measurements

Each 3840 × 2160 original uses four camera samples per pixel (Meridian uses nine) and quality 98 with 4:4:4 chroma. Wall times include the lighting pass, encoding and Rust validation on a shared four-CPU host. Linux child maximum RSS excludes the independent Pillow decode. The latter checks dimensions and all three component sampling factors.

Scene | Seconds | Peak KiB | Bytes
---|---:|---:|---:
blue-divide | 100.36 | 77992 | 1769695
meridian | 161.47 | 106956 | 2667039
rosso | 36.21 | 106520 | 1969865
pressure | 95.24 | 108852 | 4220827
outer-mark | 40.58 | 106724 | 2041097
fern-house | 144.82 | 109592 | 3806018
westward | 319.36 | 107248 | 1650184
bitter-orange | 22.75 | 106120 | 1801822
coil | 26.86 | 107220 | 2604034
trade-winds | 24.97 | 106284 | 1562155
