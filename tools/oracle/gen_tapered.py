"""Generate tapered references by vertical area strips and independent boundary integration."""

from gen_fillets import POWERS, Scalar, generate, mp, outline


def strips(kind: str, p: list) -> list:
    """Route O: integrate the vertical filled intervals, with no polygon sums."""
    d, b, t, w, slope = p
    left, right = (0, w) if kind == "channel" else ((b - w) / 2, (b + w) / 2)
    result = []
    for px, py in POWERS:
        total = mp.mpf(0)
        for start, end, side in ((0, left, -1), (left, right, 0), (right, b, 1)):
            if start == end:
                continue

            def integrand(x: Scalar, side: int = side, px: int = px, py: int = py) -> Scalar:
                if side == 0:
                    return x**px * d ** (py + 1) / (py + 1)
                height = t + slope * (x if side == -1 else b - x)
                return (
                    x**px
                    * (height ** (py + 1) + d ** (py + 1) - (d - height) ** (py + 1))
                    / (py + 1)
                )

            total += mp.quad(integrand, [start, end])
        result.append(total)
    return result


def boundary(kind: str, p: list) -> list:
    """Route S: integrate the straight outline as a closed boundary."""
    d, b, t, w, slope = p
    left, right = (0, w) if kind == "channel" else ((b - w) / 2, (b + w) / 2)
    root = t + slope * (b - right)
    vertices = [
        (0, 0),
        (b, 0),
        (b, t),
        (right, root),
        (right, d - root),
        (b, d - t),
        (b, d),
        (0, d),
    ]
    if kind == "i":
        vertices += [(0, d - t), (left, d - root), (left, root), (0, t)]
    return outline(vertices)


if __name__ == "__main__":
    generate("gen_tapered", ("i", "channel"), strips, boundary)
