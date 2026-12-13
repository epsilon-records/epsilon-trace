from group import add_child, group
from triangle import triangle
from tuple import point, vector


def obj_to_group(parser):
    g = group()
    for grp in parser.groups.values():
        for tri in grp:
            # add_child sets tri.parent, so transforms applied to the
            # returned group reach the triangles' normals (world_to_object /
            # normal_to_world walk the parent chain).
            add_child(g, tri)
    return g


def fan_triangulation(vertices):
    # `vertices` is the list of points for ONE face, in order.
    triangles = []
    for i in range(1, len(vertices) - 1):
        triangles.append(triangle(vertices[0], vertices[i], vertices[i + 1]))
    return triangles


def _vertex_index(token, count):
    # Face tokens may be "v", "v/vt", "v//vn" or "v/vt/vn"; only v is used.
    # Negative indices are relative to the end of the vertex list.
    i = int(token.split("/")[0])
    return i if i > 0 else count + i


def parse_obj_file(file):
    p = parser()
    group = "default_group"
    for line in file.splitlines():
        # split() with no argument handles repeated spaces, tabs, trailing
        # whitespace and \r from CRLF files.
        parts = line.split()
        if not parts:
            p.ignored += 1
            continue
        keyword = parts[0]
        if keyword == "v" and len(parts) >= 4:
            p.vertices.append(point(float(parts[1]), float(parts[2]), float(parts[3])))
        elif keyword == "vn" and len(parts) >= 4:
            p.normals.append(vector(float(parts[1]), float(parts[2]), float(parts[3])))
        elif keyword == "f" and len(parts) >= 4:
            count = len(p.vertices)
            face = [p.vertices[_vertex_index(t, count)] for t in parts[1:]]
            p.groups.setdefault(group, []).extend(fan_triangulation(face))
        elif keyword == "g" and len(parts) >= 2:
            group = " ".join(parts[1:])
        else:
            # vt, s, o, usemtl, mtllib, comments, bare "g", etc.
            p.ignored += 1
    return p


class parser:
    def __init__(self):
        self.ignored = 0
        self.vertices = [point(0, 0, 0)]  # OBJ indices are 1-based
        self.normals = [vector(0, 0, 0)]
        self.groups = {"default_group": []}
