# Original mesh data

To the extent possible under law, the project dedicates **teapot-low.obj and triangles.obj** to the public domain under [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/legalcode.en). This covers the two generated files only. Copying, modifying, redistributing and rendering them, including commercially, requires no attribution under this dedication.

Run `python3 files/generate.py` from the root to rebuild both from [the construction code](generate.py). It reads no source geometry. The teapot is a new design with a turned profile, loop handle and hollow swept spout, independent of the Newell data. The legacy filename keeps existing commands working. The test fixture folds two triangles along a shared edge in 3D. Group names and face indices follow the parser scenarios from Jamis Buck’s *The Ray Tracer Challenge*.

SHA-256 of UTF-8 files with LF line endings on the build host

```
27c89ca2b7a07bbad3e6556ec39e3c0e6773b1c1e4bae1e64a5b8e3c51c2e410  files/teapot-low.obj
14b0b68e2a2570c8ee616aeca80085fa6bfa785cf9b31bd6655e20546e280281  files/triangles.obj
```
