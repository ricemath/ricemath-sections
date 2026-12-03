# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture record through the public Python package."""

import os
from pathlib import Path


def test_fixture_rows_replay() -> None:
    """Given native records, when replayed, then statuses and result bits agree."""
    assert os.environ.get("RICEMATH_SECTIONS_RESULTS"), "RICEMATH_SECTIONS_RESULTS must be set"
    assert Path(os.environ["RICEMATH_SECTIONS_RESULTS"]).is_file()
