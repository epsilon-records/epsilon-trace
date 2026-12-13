import os.path
import sys

sys.path.insert(
    0,
    os.path.abspath(os.path.join(os.path.dirname(__file__), os.path.pardir))
)
import time
from math import pi

from camera import camera, render
from canvas import canvas_to_ppm
from matrix import rotation_x, scaling, view_transform
from parser import obj_to_group, parse_obj_file
from plane import plane
from tuple import color, point, point_light, vector
from world import world

# Usage: python3 render/render_teapot.py [width height]
# Default 200x100 (about 2-3 minutes). The teapot has 240 triangles, so larger sizes take a while.

if __name__ == "__main__":
    width = int(sys.argv[1]) if len(sys.argv) > 2 else 200
    height = int(sys.argv[2]) if len(sys.argv) > 2 else 100

    root = os.path.abspath(os.path.join(os.path.dirname(__file__), os.path.pardir))
    with open(os.path.join(root, "files", "teapot-low.obj")) as f:
        teapot = obj_to_group(parse_obj_file(f.read()))

    # The model is Z-up and about 40 units wide: stand it up and scale it down.
    teapot.transform = rotation_x(-pi / 2) * scaling(0.1, 0.1, 0.1)
    for tri in teapot.children:
        tri.material.color = color(0.9, 0.55, 0.3)
        tri.material.diffuse = 0.7
        tri.material.specular = 0.4
        tri.material.shininess = 100

    floor = plane()
    floor.material.color = color(0.9, 0.9, 0.85)
    floor.material.specular = 0

    w = world()
    w.light = point_light(point(-10, 10, -10), color(1, 1, 1))
    w.objects.append(floor)
    w.objects.append(teapot)

    cam = camera(width, height, pi / 3)
    cam.transform = view_transform(point(0, 2.5, -5.5), point(0, 0.7, 0), vector(0, 1, 0))

    start = time.time()
    print("Starting render...")
    canvas = render(cam, w)
    print("Finished render in " + str(round(time.time() - start, 2)) + "s")

    canvas_to_ppm(canvas).write_file(os.path.join(root, "images", "teapot.ppm"))
