from shape import intersect, shape


def add_child(group, shape):
    shape.parent = group
    group.children.append(shape)


class group(shape):
    def __init__(self):
        super().__init__()
        self.children = []

    def local_intersect(self, cube, ray):
        xs = []
        for child in self.children:
            for intersection in intersect(child, ray):
                xs.append(intersection)
        xs = sorted(xs, key=lambda x: x.t)
        return xs

    def local_normal_at(self, cube, point):
        raise Exception


class static_mesh(group):
    """Bounds in mesh space for immutable, untransformed triangles."""

    def build(self):
        def partition(items):
            vertices = [p for t in items for p in (t.p1, t.p2, t.p3)]
            bounds = [
                (min(axis), max(axis))
                for axis in ([getattr(p, k) for p in vertices] for k in "xyz")
            ]
            if len(items) <= 5:
                return bounds, items, ()
            k = "xyz"[max(range(3), key=lambda i: bounds[i][1] - bounds[i][0])]
            items = sorted(
                items, key=lambda t: sum(getattr(p, k) for p in (t.p1, t.p2, t.p3))
            )
            mid = len(items) // 2
            return bounds, (), (partition(items[:mid]), partition(items[mid:]))

        self.tree = partition(self.children)

    def local_intersect(self, mesh, ray):
        hits = []
        axes = [(getattr(ray.origin, k), getattr(ray.direction, k)) for k in "xyz"]
        stack = [self.tree]
        while stack:
            bounds, items, children = stack.pop()
            near, far = -float("inf"), float("inf")
            for (lo, hi), (o, d) in zip(bounds, axes):
                if d == 0:
                    if o < lo or o > hi:
                        break
                    continue
                a, b = (lo - o) / d, (hi - o) / d
                near, far = max(near, min(a, b)), min(far, max(a, b))
                if near > far:
                    break
            else:
                stack.extend(children)
                for t in items:
                    hits.extend(t.local_intersect(t, ray))
        return sorted(hits, key=lambda h: h.t)
