# Python reference

Run `python3 -m pip install behave flake8`, `behave`, `python3 -m unittest test_obj` and `python3 render/render_teapot.py`. The renderer itself uses only the standard library.

OBJ accepts three-component v and vn, one to three vt components, f with position, position/texture, position//normal or position/texture/normal, signed relative or one-based absolute references, g membership lists, o names and s on/off or nonnegative group numbers. Unknown directives count as ignored. No MTL, UV shading, curves or holes. Groups index shared faces. Conversion attaches each face once to a flat root. Logical lines support comments and backslash continuation.

Ear clipping uses oriented areas projected along the normalized polygon area vector, with polygon scale normalized before edge tests. Simple planar polygons only. The optional warped_quads mode splits nonplanar quads on a fixed diagonal. The current bundled teapot contains triangles only. Zero area and invalid references raise line-numbered errors. Explicit normals override area-weighted smoothing by object, smoothing number and position index. Barycentric weights (1-u-v,u,v) interpolate before inverse-transpose transformation. Geometric normals offset secondary rays.

Only the teapot script consumes OBJ. Its static bounds assume immutable triangles with identity local transforms. The mesh root can be transformed. Reference settings are 320×160, one center sample, depth four, one point light, 240 triangles, one CPU thread.
