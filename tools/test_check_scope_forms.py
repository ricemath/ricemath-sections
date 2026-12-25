"""Test tools/check_scope_forms.py (run: python3 -I tools/test_check_scope_forms.py)."""

import importlib
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
checker = importlib.import_module("check_scope_forms")
ROOT = Path(__file__).resolve().parents[1]
PAGE = (ROOT / "docs" / "uncertainty-scope.md").read_text()
HEADER = (ROOT / "capi" / "include" / "ricemath_sections_uncertain.h").read_text()


class ScopeFormsTest(unittest.TestCase):
    """The page and the header agree, and a removed form is found."""

    def test_real_files_agree(self) -> None:
        """The committed page and header have no missing form."""
        assert checker.missing_forms(PAGE, HEADER) == []

    def test_principal_is_checked(self) -> None:
        """The name principal is one of the names that the check reads."""
        assert "principal" in checker.scope_names(PAGE)

    def test_removed_form_fails(self) -> None:
        """Removing a _u or a _propagate declaration gives its name."""
        for name in ("rm_sections_principal_f32_u", "rm_sections_rotate_propagate"):
            prefix = f"int32_t {name}("
            cut = "\n".join(ln for ln in HEADER.splitlines() if not ln.startswith(prefix))
            assert checker.missing_forms(PAGE, cut) == [name]


if __name__ == "__main__":
    unittest.main()
