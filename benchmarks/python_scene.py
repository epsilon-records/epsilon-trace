import sys
import time
from math import pi
from pathlib import Path

from camera import camera, render
from canvas import canvas_to_ppm
from matrix import translation
from sphere import sphere
from tuple import color, point, point_light
from world import world

w = world()
w.light = point_light(point(3, 5, 0), color(1, 1, 1))
for line in Path(sys.argv[1]).read_text().splitlines():
    x, y, z, r, g, b = map(float, line.split())
    s = sphere()
    s.transform = translation(x, y, z)
    s.material.color = color(r, g, b)
    s.material.specular = 0
    w.objects.append(s)

n = int(sys.argv[2])
cam = camera(n, n, pi / 3)
start = time.perf_counter()
frame = render(cam, w)
end = time.perf_counter()
Path("out.ppm").write_text(str(canvas_to_ppm(frame)))
print(end - start, time.perf_counter() - end, file=sys.stderr)
