# Day Studies

All imagery comes from original procedural Rust code in [folio](../src/folio/mod.rs). No external models, textures, image inputs or environment maps are used.

## Reproduce

From the repository root, build with `cargo build --release --bin folio --example contact`. Each command below is also a wall-time benchmark. Use a fresh process for each row and record child maximum resident set size with Linux wait4. The arguments select scene, width, strata per axis and output path.

```sh
target/release/folio 0 3840 2 images/folio/blue-divide.jpg
target/release/folio 1 3840 2 images/folio/meridian.jpg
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

## Renderer audit

The original recursive shader supports refraction and point lights. Its Phong highlights and hard shadows limit rough surface response. Day Studies keeps that path intact and reuses the camera, transformed primitives, BVH and intersection code. Blue Divide instead evaluates ten procedural depth layers in image space. It has no underlying terrain mesh.

The other nine scenes use a GGX distribution with Smith masking, Schlick dielectric reflectance and reduced diffuse weight. Tests cover reciprocity, the normal-incidence white furnace integral and film response. Reflections are a separate Fresnel blend limited to two secondary levels. This is an approximation, especially for metals. The sky fill and short normal visibility probe approximate indirect illumination and contact darkening. Four stratified camera samples vary the sun direction. A fitted film curve compresses highlights.

## Limits

These are stylized studies. The low sample count can show shadow steps and fine edge aliasing. There is no diffuse bounce transport, refractive caustic solver, physical volume scattering, thin lens, adaptive sampling or denoiser. The mist uses distance extinction. Bitter Orange adds eight short occlusion rays, wood grain and peel normal variation. Its direct GGX shading omits the secondary reflection blend. The pinhole camera keeps all distances sharp.

* Blue Divide has noisy silhouettes in place of individual trees.
* Meridian has unrounded step edges and simplified joinery.
* Rosso uses intersecting ellipsoids. It lacks body seams, true glazing and tire tread.
* Pressure has repeated fittings and no weld detail.
* Outer Mark has smooth boulders and a flat sea.
* Fern House uses repeated leaf shapes without veins or translucency.
* Westward lacks window interiors and street activity.
* Bitter Orange has spherical fruit with perturbed normals but no displaced peel geometry.
* Coil uses overlapping polished discs without anisotropic brushing.
* Trade Winds has simplified hubs, blades and ground.

## Measurements

Each 3840 × 2160 original uses four samples per pixel and quality 98 with 4:4:4 chroma. Times include encoding and Rust validation. They reflect shared host load.

Scene | Seconds | Peak KiB | Bytes
---|---:|---:|---:
blue-divide | 78.64 | 77360 | 1562697
bitter-orange | 37.57 | 78304 | 1964371
meridian | 71.76 | 79088 | 3009836
rosso | 126.82 | 77944 | 2036207
outer-mark | 49.03 | 77308 | 1121735
coil | 45.21 | 78788 | 2706037
trade-winds | 41.73 | 77556 | 1229195
pressure | 117.55 | 79340 | 3427839
westward | 157.2 | 78724 | 1539423
fern-house | 135.8 | 80492 | 3608211
