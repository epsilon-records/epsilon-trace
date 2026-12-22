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
extended = "--extended" in sys.argv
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
        x, y, z, r, g, b, *extra = line.split()
        if extra:
            if len(extra) == 6:
                a, b1, c, d, e, f = extra
                pov += f"triangle {{ <{x},{y},{z}>, <{a},{b1},{c}>, <{d},{e},{f}> pigment {{ rgb <{r},{g},{b}> }} finish {{ ambient 0.1 diffuse 0.9 }} }}\n"
                dat += f"TRI V0 {x} {y} {z} V1 {a} {b1} {c} V2 {d} {e} {f}\n"
            else:
                mirror, trans, index = extra
                pov += f"sphere {{ <{x},{y},{z}>,1 pigment {{ rgbt <{r},{g},{b},{trans}> }} finish {{ ambient 0.1 diffuse 0.9 reflection {mirror} }} interior {{ ior {index} }} }}\n"
                dat += f"SPHERE CENTER {x} {y} {z} RAD 1\n"
            spec = extra[0] if len(extra) == 3 else 0
            dat += f"TEXTURE AMBIENT 0.1 DIFFUSE 0.9 SPECULAR {spec} OPACITY 1 COLOR {r} {g} {b} TEXFUNC 0\n"
            continue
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


def generate(case):
    if case == "large":
        return base / "trio.txt"
    scene = work / (case + ".txt")
    with scene.open("w") as out:
        if case in ("glass", "mirror"):
            print(
                "0 0 -4 0.2 0.2 0.2",
                "0 0.8 1.5" if case == "glass" else "0.8 0 1",
                file=out,
            )
            print("0.4 0 -7 1 0.3 0.1", file=out)
            print("1.8 0 -2.6 0.1 0.8 1", file=out)
        else:
            k = 4 if case == "patch" else 48

            def vertex(i, j):
                x, y = 4 * i / k - 2, 4 * j / k - 2
                return x, y, -4 - (x * x + y * y) / 5

            for i in range(k):
                for j in range(k):
                    a, b, c, d = (
                        vertex(i, j),
                        vertex(i + 1, j),
                        vertex(i + 1, j + 1),
                        vertex(i, j + 1),
                    )
                    for mid in (b, d):
                        print(*a, 0.3, 0.8, 1, *mid, *c, file=out)
    return scene


def pressure():
    return int(Path("/proc/pressure/cpu").read_text().splitlines()[0].split("=")[-1])


cases = (
    {"mirror": 40, "glass": 40, "patch": 20, "mesh": 96, "large": 1440}
    if extended
    else {"solo": 96, "trio": 96}
)
for case, n in cases.items():
    scene = generate(case) if extended else base / (case + ".txt")
    inputs(scene)
    commands = {
        k: [sys.executable, "-B", base / "python_scene.py", scene, str(n)]
        for k in versions
        if case not in ("mesh", "large")
    }
    for t in (1, 4):
        commands[f"rust{t}"] = [binary, scene, str(n)]
        if case in ("patch", "mesh"):
            commands[f"rust-tree{t}"] = [binary, scene, str(n), "tree"]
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
    if case == "glass":
        del commands["tachyon"]
    results[case] = {}
    for key, command in commands.items():
        data = results[case][key] = {"wall_ms": []}
        env = dict(os.environ, PYTHONPATH=str(work / key), RAYON_NUM_THREADS=key[-1])
        out = work / "out.ppm"
        for trial in range(4 if extended else 6):
            out.unlink(missing_ok=True)
            if extended:
                before = pressure()
            start = time.perf_counter()
            p = sp.run(command, env=env, cwd=work, check=False, capture_output=True)
            elapsed = time.perf_counter() - start
            if extended:
                psi = pressure() - before
            if p.returncode or not out.exists():
                raise RuntimeError(p.stderr.decode())
            with Image.open(out) as im:
                assert im.size == (n, n)
                rgb = np.array(im.convert("RGB"), dtype=int)
            if not trial:
                first = rgb
                im.save(work / f"{case}-{key}.png")
                continue
            if extended:
                data.setdefault("cpu_wait_us", []).append(psi)
            assert np.array_equal(first, rgb), (case, key)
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
        if key == next(iter(commands)):
            ref = rgb
            assert rgb.max() > 100
        delta = abs(rgb - ref)
        if extended:
            assert rgb.max() > 60 and rgb.std() > 5, (case, key)
            if key == "rust1":
                rust = rgb
            if key.startswith("rust"):
                assert np.array_equal(rgb, rust)
        else:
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
