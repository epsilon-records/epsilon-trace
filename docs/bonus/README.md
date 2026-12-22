# Three bonus chapters in native RayKit

These studies follow Jamis Buck’s online chapters for *The Ray Tracer Challenge*.
The examples use original geometry, generated textures and the repository’s
[CC0 mesh](../../files/README.md). Python remains unchanged.

Run these commands at the repository root with stable Rust. Choose a new
directory because the example replaces files with the same names.

```sh
cargo test --locked --test bonus
cargo run --release --locked --example bonus -- target/bonus
```

[Scene source](../../examples/bonus.rs) · [Integration tests](../../tests/bonus.rs)

The example traces four samples per pixel at 480 × 270 with recursion depth
three. Before writing each frame it checks finite values, contrast, JPEG
decoding and dimensions. JPEGs use gamma correction. Compare the studies
below to see which effect each change produces.

## Soft shadows

[Chapter](http://raytracerchallenge.com/bonus/area-light.html) · [Implementation](../../src/area.rs)

![Small source with hard-edged shadows](compact.jpg)
![Wide regular grid with visible bands](grid.jpg)
![Wide jittered light with smooth shadows](soft.jpg)

The same three spheres sit under a 0.3-unit square source with four samples,
a four-unit square with nine regular samples, then the wide source with 49
jittered samples. Look at the small sphere’s shadow on the left. A larger
emitter lets light reach more of the floor behind the sphere. The grid
leaves distinct bands, while jitter trades them for fine noise.

| Requirement | Implementation and evidence |
|---|---|
| Point visibility, partial intensity, ambient term | Existing point shadows now also expose a segment query through World::visibility. The partial_occlusion_and_phong test checks a blocker halfway across an emitter, including the unattenuated ambient term. |
| Rectangular light and per-cell samples | Push AreaLight::new(corner, u, columns, v, rows, intensity) onto World::emitters. The edge vectors span the whole rectangle. stratification_and_replay checks center, cell order, cyclic offsets and reproducibility. |
| Random positions and highlights | Sampling::Jitter hashes the shading position with a seed. Sampling::Cycle takes a nonempty sequence in [0,1). World::trace averages diffuse and specular contributions across the rectangle, then multiplies by the visible fraction. An object with casts_shadow disabled can represent visible lamp geometry. |

## Bounding boxes and hierarchies

[Chapter](http://raytracerchallenge.com/bonus/bounding-boxes.html) · [Implementation](../../src/bounds.rs)

![One thousand spheres in ten layers](lattice.jpg)
![Two original teapot meshes on a tabletop](tea.jpg)

The lattice groups 10 × 10 × 10 spheres with a subdivision threshold of six.
The tabletop groups two independently transformed 4,428-triangle OBJ models
at threshold eight. For measured BVH costs see the [second benchmark
suite](../../benchmarks/extended/), which uses the existing median BVH.
These illustrations exercise the chapter’s spatial split algorithm.

| Requirement | Implementation and evidence |
|---|---|
| Empty box, points, union, inclusion, transform, split and slab intersections | Bounds supports infinite extents and skips zero coefficients when transforming them. intervals_and_splits checks boundary rays, all three long axes and X priority on ties. |
| Primitive and parent bounds | Shape::bounds covers spheres, cubes, planes, triangles including smooth normals, cylinders and cones. Object::parent_bounds transforms to parent space. primitive_boxes includes finite and unbounded cases. The unit sphere serves as the unit-box test fixture. |
| Nested groups and CSG | Group::hierarchy composes transforms into leaves. Node::bounds unions child boxes. World::insert caches each box and rejects misses before descending for primary, recursive and shadow rays. boolean_boundaries_and_shadows covers union, intersection and difference. The sky study below uses a subtraction. |
| Partition and divide | Node::partition retains straddlers and returns the two contained sets. Node::divide wraps nonempty sets in groups, recurses below the threshold into existing children and both CSG operands, and leaves primitives alone. subdivision_preserves_hits checks nesting and intersections. |

Assemble geometry before insertion. Keep object indices and geometry stable
afterward because branches cache both. Use World::add for additional standalone
objects. World::accelerate can still index those separately. A box with an
infinite longest axis stays unsplit. Put unbounded floors outside finite groups.

## Texture mapping

[Chapter](http://raytracerchallenge.com/bonus/texture-mapping.html) · [Implementation](../../src/texture.rs)

![Spherical and cylindrical checks, planar floor and cube corner markers](projections.jpg)
![Image sphere and mirrored carved cube against a six-image sky](sky.jpg)

The floor repeats in X and Z. On the cylinder, the pattern repeats vertically
while the sphere stretches it toward the poles. The second scene generates
seven small P3 images in memory. Six form the environment, visible directly
and in the concave mirror. The seventh wraps around the sphere.

| Requirement | Implementation and evidence |
|---|---|
| UV checks and projections | Assign Texture::Map to Object::texture. Object and pattern inverses apply before projection. uv_and_transforms checks the sphere, plane, cylinder and negative coordinates. |
| Face selection, orientation and alignment | Texture::Cube takes left, front, right, back, up, down. six_faces_and_corners checks all face orientations, the five alignment colors and World::skybox miss sampling. |
| Image loading and sampling | Image::ppm accepts ASCII P3 with comments, arbitrary whitespace and a scale up to 65535. image_scale_origin_and_filter checks malformed data, top-row origin, nearest rounding and bilinear interpolation. |
| Further experiments | Camera::textured_pixel supersamples textured center hits. obj::textured supports usemtl, newmtl, Kd and plain map_Kd filenames with caller-supplied images and interpolated vt coordinates. diffuse_material_library_and_selective_sampling exercises both. This diffuse subset ignores unrelated MTL directives and does not resolve files or map options. |
