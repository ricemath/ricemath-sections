# Copyright (c) 2026 Kevin J. Rice
"""Run the trusted first-steps notebook without Jupyter and compare its text outputs.

Numbers use 1e-12 relative tolerance, with no absolute tolerance. Text and output
kinds must match. Nine table results are independently checked against the
existing generated rectangle fixtures; no fixture value is duplicated here.
"""

import argparse
import csv
import json
import math
import re
import sys
from pathlib import Path
from typing import Any

from gen_notebook import NOTEBOOK, ROOT, execute

NUMBER = re.compile(r"(?<![\w.])[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?(?![\w.])")


def same_text(expected: str, actual: str) -> bool:
    """Compare all nonnumeric text exactly and finite numbers relatively."""
    if NUMBER.sub("<number>", expected) != NUMBER.sub("<number>", actual):
        return False
    left, right = NUMBER.findall(expected), NUMBER.findall(actual)
    return len(left) == len(right) and all(
        math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=0.0)
        for a, b in zip(left, right, strict=True)
    )


def output_text(output: dict[str, Any]) -> str:
    """Extract the only supported text representation, rejecting image outputs."""
    if output.get("output_type") == "stream" and output.get("name") == "stdout":
        value = output["text"]
    elif output.get("output_type") == "execute_result" and set(output["data"]) == {"text/plain"}:
        value = output["data"]["text/plain"]
    else:
        message = "unsupported output; only stdout and text/plain are stored"
        raise ValueError(message)
    return value if isinstance(value, str) else "".join(value)


def check_references(namespace: dict[str, Any]) -> int:
    """Compare nine table entries with generated fixtures, not the library's formulas."""
    path = ROOT / "tests/fixtures/sections.tsv"
    with path.open(encoding="utf-8") as stream:
        rows = list(
            csv.DictReader((line for line in stream if not line.startswith("#")), delimiter="\t")
        )
    count = 0
    for width, height, result in namespace["table"]:
        row = next(
            row
            for row in rows
            if row["item"] == "rectangle"
            and row["error"] == "-"
            and tuple(map(float, row["params"].split(","))) == (width, height)
        )
        for field in ("area", "ixx", "iyy"):
            if not math.isclose(getattr(result, field), float(row[field]), rel_tol=1e-12):
                message = f"table: fixture {row['case']} {field} differs"
                raise ValueError(message)
            count += 1
    if count < 5:
        message = "table: fewer than five fixture comparisons"
        raise ValueError(message)
    return count


def check_cell(cell: dict[str, Any], namespace: dict[str, Any], ids: set[str]) -> None:
    """Validate one cell's id and compare every stored output with execution."""
    cell_id = cell["id"]
    if not re.fullmatch(r"[A-Za-z0-9_-]{1,64}", cell_id) or cell_id in ids:
        message = "missing, duplicate or invalid cell id"
        raise ValueError(message)
    ids.add(cell_id)
    if cell["cell_type"] == "markdown":
        return
    if cell["cell_type"] != "code":
        message = "only code and Markdown cells are supported"
        raise ValueError(message)
    actual = execute("".join(cell["source"]), namespace, cell_id)
    stored = cell["outputs"]
    if len(actual) != len(stored):
        message = "output count differs"
        raise ValueError(message)
    for expected, observed in zip(stored, actual, strict=True):
        if expected["output_type"] != observed["output_type"] or not same_text(
            output_text(expected), output_text(observed)
        ):
            message = f"stored text differs: {output_text(expected)!r} != {output_text(observed)!r}"
            raise ValueError(message)


def check(path: Path) -> int:
    """Run every code cell in order and name any cell whose output disagrees."""
    book = json.loads(path.read_text(encoding="utf-8"))
    if (book["nbformat"], book["nbformat_minor"]) != (4, 5):
        message = "expected nbformat 4.5"
        raise ValueError(message)
    namespace = {"__name__": "__main__"}
    ids: set[str] = set()
    table_id = "table"
    for index, cell in enumerate(book["cells"], 1):
        cell_id = cell.get("id", f"missing-id-{index}")
        try:
            check_cell(cell, namespace, ids)
            if "table = []" in "".join(cell["source"]):
                table_id = cell_id
        except Exception as error:
            message = f"cell {index} ({cell_id}): {error}"
            raise ValueError(message) from error
    try:
        return check_references(namespace)
    except (KeyError, StopIteration, ValueError) as error:
        message = f"cell ({table_id}): {error}"
        raise ValueError(message) from error


def main() -> int:
    """Check the default notebook or a supplied path, exiting nonzero on mismatch."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("notebook", type=Path, nargs="?", default=NOTEBOOK)
    args = parser.parse_args()
    try:
        count = check(args.notebook)
    except (OSError, ValueError) as error:
        print(f"check_notebook: {error}", file=sys.stderr)
        return 1
    print(f"check_notebook: all stored outputs match; {count} fixture values match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
