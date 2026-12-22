from math import isfinite
from tuple import cross, dot, normalize, magnitude
from group import add_child, group, static_mesh
from triangle import triangle
from tuple import point, vector


def obj_to_group(parser, static=False):
    g = static_mesh() if static else group()
    for tri in parser.faces:
        add_child(g, tri)
    if static and g.children:
        g.build()
    return g


def fan_triangulation(vertices):
    # `vertices` is the list of points for ONE face, in order.
    triangles = []
    for i in range(1, len(vertices) - 1):
        triangles.append(triangle(vertices[0], vertices[i], vertices[i + 1]))
    return triangles


def triangulate(points, warped=False):
    origin = points[0]
    offsets = [p - origin for p in points]
    size = max(map(magnitude, offsets))
    if not size:
        raise ValueError("collapsed face")
    q = [v * (1 / size) for v in offsets]
    normal = vector(0, 0, 0)
    for i, v in enumerate(q):
        normal += cross(q[i - 1], v)
    eps = 1e-12
    if magnitude(normal) <= eps:
        raise ValueError("zero area")
    n = normalize(normal)
    if max(abs(dot(n, v)) for v in q) > 1e-7:
        if warped and len(q) == 4:
            return [(0, 1, 2), (0, 2, 3)]
        raise ValueError("nonplanar face")
    ids = list(range(len(q)))

    def turn(a, b, c):
        return dot(n, cross(q[b] - q[a], q[c] - q[a]))

    _check_edges(ids, q, turn, eps)
    return _clip(ids, turn, eps)


def _check_edges(ids, q, turn, eps):
    def touches(a, b, c):
        return abs(turn(a, b, c)) <= eps and dot(q[c] - q[a], q[c] - q[b]) <= eps

    for a in ids:
        b = (a + 1) % len(q)
        for c in ids:
            d = (c + 1) % len(q)
            if c != a and c != b and touches(a, b, c):
                raise ValueError("touching edges")
            if turn(a, b, c) * turn(a, b, d) < 0 and turn(c, d, a) * turn(c, d, b) < 0:
                raise ValueError("crossing edges")


def _clip(ids, turn, eps):
    result = []
    while len(ids) > 3:
        for i in range(len(ids)):
            a, b, c = (ids[j % len(ids)] for j in (i, i + 1, i + 2))
            if turn(a, b, c) > eps and not any(
                min(turn(a, b, k), turn(b, c, k), turn(c, a, k)) >= -eps
                for k in ids
                if k not in (a, b, c)
            ):
                result.append((a, b, c))
                ids.remove(b)
                break
        else:
            raise ValueError("no valid ear")
    return result + [tuple(ids)]


def reference(token, p):
    fields = token.split("/")
    if len(fields) > 3 or not fields[0] or not fields[-1]:
        raise ValueError("bad face token")
    indices = []
    for field, pool in zip(fields + [""] * 2, (p.vertices, p.textures, p.normals)):
        if not field:
            indices.append(None)
            continue
        i = int(field)
        if i < 0:
            i += len(pool)
        if not 0 < i < len(pool):
            raise ValueError("bad index " + token)
        indices.append(i)
    return indices


class parser:
    def __init__(self):
        self.vertices = [point(0, 0, 0)]
        self.normals = [vector(0, 0, 0)]
        self.textures = [None]
        self.groups = {"default_group": []}
        self.faces = []
        self.ignored = 0


def _records(file):
    pending = ""
    for line, raw in enumerate(file.splitlines(), 1):
        if not pending:
            start = line
        raw = pending + raw.partition("#")[0].rstrip()
        if raw.endswith("\\"):
            pending = raw[:-1] + " "
            continue
        pending = ""
        key, *args = raw.split() or [""]
        yield start, key, args
    if pending:
        raise ValueError(f"line {start}: unfinished continuation")


def _attribute(p, key, args):
    values = tuple(map(float, args))
    if (
        not all(map(isfinite, values))
        or not (1 if key == "vt" else 3) <= len(values) <= 3
    ):
        raise ValueError("invalid coordinates")
    if key == "v":
        p.vertices.append(point(*values))
    elif key == "vt":
        p.textures.append(values)
    else:
        if not magnitude(vector(*values)):
            raise ValueError("zero normal")
        p.normals.append(vector(*values))


def _face(p, args, warped_quads, obj, smooth, names, sums):
    refs = [reference(t, p) for t in args]
    pts = [p.vertices[r[0]] for r in refs]
    for ids in triangulate(pts, warped_quads):
        t = triangle(*(pts[i] for i in ids))
        t.object_name, t.smoothing = obj, smooth
        t.refs = [refs[i] for i in ids]
        t.uv = [p.textures[j] if j else None for _, j, _ in t.refs]
        p.faces.append(t)
        for name in names:
            p.groups.setdefault(name, []).append(t)
        if smooth:
            for i, _, _ in t.refs:
                k = obj, smooth, i
                sums[k] = sums.get(k, vector(0, 0, 0)) + cross(t.e1, t.e2)


def _smoothing(name):
    value = {"off": "0", "on": "1"}.get(name, name)
    group_number = int(value)
    if group_number < 0:
        raise ValueError("negative smoothing group")
    return group_number


def parse_obj_file(file, *, warped_quads=False):
    p = parser()
    names, obj, smooth = ["default_group"], "", None
    sums = {}
    for start, key, args in _records(file):
        try:
            if key in ("v", "vt", "vn"):
                _attribute(p, key, args)
            elif key == "g":
                names = list(dict.fromkeys(args)) or ["default_group"]
            elif key == "o" and args:
                obj = " ".join(args)
            elif key == "s" and len(args) == 1:
                smooth = _smoothing(args[0])
            elif key == "f" and len(args) >= 3:
                _face(p, args, warped_quads, obj, smooth, names, sums)
            elif key in ("s", "o", "f"):
                raise ValueError("missing or extra arguments")
            else:
                p.ignored += 1
        except (ValueError, ArithmeticError) as error:
            raise ValueError(f"line {start}: {error}") from error
    return _finish(p, sums)


def _finish(p, sums):
    for t in p.faces:
        normals = []
        for i, _, j in t.refs:
            v = sums.get((t.object_name, t.smoothing, i))
            normals.append(
                p.normals[j] if j else normalize(v) if v and magnitude(v) else -t.normal
            )
        if t.smoothing or any(j for _, _, j in t.refs):
            t.n1, t.n2, t.n3 = normals
    return p
