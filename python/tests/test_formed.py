"""Generated references exercise every root and taper constructor in both layers."""

from pathlib import Path

import pyrmathsections as sections


def test_generated_roots_and_tapers() -> None:
    """Given O/S reference rows, when called, then six fields meet the Rust bound."""
    root = Path(__file__).resolve().parents[2]
    count = 0
    for filename, fillet in (("fillets.tsv", True), ("tapered.tsv", False)):
        for line in (root / "tests/data" / filename).read_text().splitlines():
            if not line or line.startswith("#"):
                continue
            fields = line.split()
            precision, shape = fields[:2]
            p = [float(v) for v in fields[3:8]]
            if fillet:
                name = shape + "_filleted"
                args = [p[1], p[0], p[2], p[4]] if shape == "angle" else p
            else:
                name = "i_shape_symmetric_tapered" if shape == "i" else "channel_tapered"
                args = p
            suffix = "_f32" if precision == "f32" else ""
            function = getattr(sections, name + suffix)
            result = function(*args)
            epsilon = 2**-23 if suffix else 2**-52
            for i, field in enumerate(("area", "cx", "cy", "ixx", "iyy", "ixy")):
                expected = float(fields[8 + i])
                scale = result.ixx + result.iyy if i == 5 else abs(expected)
                assert abs(getattr(result, field) - expected) <= 128 * epsilon * scale
            if args[-1] > 0:
                assert result.zpx is None and result.zpy is None
            try:
                function(*args[:-1], -1.0)
            except sections.InvalidInputError:
                pass
            else:
                raise AssertionError("negative root or slope accepted")
            count += 1
    assert count == 70
