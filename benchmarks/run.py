"""Run from repo root with a private empty working directory as argument."""

import json
import os
import re
import statistics
import subprocess as sp
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

base = Path(__file__).resolve().parent
work = Path(sys.argv[1]).resolve()
if any(work.iterdir()):
    raise SystemExit("Pass an empty directory for benchmark outputs")
binary = (
    Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
    / "release/examples/benchmark"
)
n = 96
versions = {
    "original": "293eee036148e45b533431d13c3b6e375b4ca224",
    "corrected": "cf71c45f08cf0869794739effe573284a79bad41",
}
for name, rev in versions.items():
    folder = work / name
    folder.mkdir(exist_ok=True)
    for file in sp.check_output(
        ["git", "ls-tree", "--name-only", rev], text=True
    ).splitlines():
        if file.endswith(".py"):
            (folder / file).write_bytes(
                sp.check_output(["git", "show", f"{rev}:{file}"])
            )


def inputs(scene):
    pov = """#version 3.7;
global_settings { assumed_gamma 1 max_trace_level 4 ambient_light rgb 1 }
camera { location 0 right -x up y direction -z angle 60 }
light_source { <3,5,0> rgb 1 }
"""
    half = 1 / 3**0.5
    lo, hi = -half - half / n, half - half / n
    dat = f"""BEGIN_SCENE
RESOLUTION {n} {n}
CAMERA
ZOOM 0.8660254037844386
ASPECTRATIO 1
ANTIALIASING 0
RAYDEPTH 4
CENTER 0 0 0
VIEWDIR 0 0 -1
UPDIR 0 1 0
FRUSTUM {lo} {hi} {lo} {hi}
END_CAMERA
LIGHT CENTER 3 5 0 RAD 0.001 COLOR 1 1 1
"""
    for line in scene.read_text().splitlines():
        x, y, z, r, g, b = line.split()
        pov += (
            f"sphere {{ <{x},{y},{z}>,1 pigment {{ rgb <{r},{g},{b}> }} "
            "finish { ambient 0.1 diffuse 0.9 } }\n"
        )
        dat += (
            f"SPHERE CENTER {x} {y} {z} RAD 1\n"
            f"TEXTURE AMBIENT 0.1 DIFFUSE 0.9 SPECULAR 0 OPACITY 1 COLOR {r} {g} {b} TEXFUNC 0\n"
        )
    (work / "test.dat").write_text(dat + "END_SCENE\n")
    (work / "test.pov").write_text(pov)


results = {}
for case in ("solo", "trio"):
    scene = base / (case + ".txt")
    inputs(scene)
    commands = {
        k: [sys.executable, "-B", base / "python_scene.py", scene, str(n)]
        for k in versions
    }
    for t in (1, 4):
        commands[f"rust{t}"] = [binary, scene, str(n)]
    commands["tachyon"] = [
        "tachyon-nox",
        "test.dat",
        "-numthreads",
        "1",
        "-format",
        "PPM",
        "-o",
        "out.ppm",
    ]
    commands["povray"] = (
        f"povray test.pov +W{n} +H{n} -A -D +WT1 +FP +Oout.ppm File_Gamma=1.0".split()
    )
    results[case] = {}
    for key, command in commands.items():
        data = results[case][key] = {"wall_ms": []}
        env = dict(os.environ, PYTHONPATH=str(work / key), RAYON_NUM_THREADS=key[-1])
        out = work / "out.ppm"
        for trial in range(6):
            out.unlink(missing_ok=True)
            start = time.perf_counter()
            p = sp.run(command, env=env, cwd=work, check=False, capture_output=True)
            elapsed = time.perf_counter() - start
            if p.returncode or not out.exists():
                raise RuntimeError(p.stderr.decode())
            with Image.open(out) as im:
                assert im.size == (n, n)
                rgb = np.array(im.convert("RGB"), dtype=int)
            if not trial:
                first = rgb
                im.save(work / f"{case}-{key}.png")
                continue
            assert np.array_equal(first, rgb)
            data["wall_ms"].append(round(elapsed * 1000, 6))
            if key in versions or key.startswith("rust"):
                for field, value in zip(
                    ("render_ms", "encode_write_ms"),
                    p.stderr.splitlines()[-1].split(),
                    strict=True,
                ):
                    data.setdefault(field, []).append(round(float(value) * 1000, 6))
            elif key == "tachyon":
                for field, label in [
                    ("render_ms", "Ray Tracing"),
                    ("encode_write_ms", "Image I/O"),
                ]:
                    seconds = re.search(
                        label + r" Time:\s+([0-9.]+)", p.stdout.decode()
                    )[1]
                    data.setdefault(field, []).append(round(float(seconds) * 1000, 6))
            else:
                seconds = re.search(
                    r"Trace Time:.*?\(([0-9.]+) seconds", p.stderr.decode()
                )[1]
                data.setdefault("render_ms", []).append(round(float(seconds) * 1000, 6))
        if key == "original":
            ref = rgb
            assert rgb.max() > 100
        delta = abs(rgb - ref)
        assert delta.max() <= 1 and np.array_equal(rgb.any(2), ref.any(2)), key
        data.update(
            mae=float(delta.mean()),
            max_error=int(delta.max()),
            mask_difference=int(np.sum(rgb.any(2) != ref.any(2))),
        )
        for field in list(data):
            if field.endswith("_ms"):
                samples = data[field]
                median = statistics.median(samples)
                data[field[:-3] + "_median_mad_ms"] = [
                    median,
                    round(statistics.median(abs(x - median) for x in samples), 6),
                ]
        print(
            case,
            key,
            data["wall_median_mad_ms"],
            data["mae"],
            data["mask_difference"],
            flush=True,
        )
(work / "results.json").write_text(json.dumps(results, indent=2) + "\n")
