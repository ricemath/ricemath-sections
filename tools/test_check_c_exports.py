"""Unit tests for the header reader of tools/check_c_exports.py.

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib
import sys
import unittest
from pathlib import Path

# With -I the script directory is not on sys.path, so it is added here before the import.
sys.path.insert(0, str(Path(__file__).resolve().parent))
checker = importlib.import_module("check_c_exports")


class ReadDeclarationsTest(unittest.TestCase):
    """Header reader: only file-level rm_ declarations count."""

    def test_name_in_comments_is_not_a_declaration(self) -> None:
        """A name inside a block or line comment is ignored."""
        text = ("/* int32_t rm_commented(double x); */\n"
                "// int32_t rm_line(void);\n"
                "int32_t rm_real(void);\n")
        assert checker.read_declarations(text) == {"rm_real"}

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """A function pointer parameter named rm_ is ignored."""
        text = "int32_t rm_with_cb(int32_t (*rm_cb)(double), double x);\n"
        assert checker.read_declarations(text) == {"rm_with_cb"}

    def test_declaration_on_three_lines(self) -> None:
        """A declaration split over three lines is read as one declaration."""
        text = "int32_t\nrm_split(double a,\n    double b);\n"
        assert checker.read_declarations(text) == {"rm_split"}

    def test_macro_is_not_a_declaration(self) -> None:
        """A one-line macro and a continued macro are ignored."""
        text = ("#define RM_ONE rm_macro_call(1)\n"
                "#define RM_TWO(x) \\\n    rm_continued(x)\n"
                "int32_t rm_kept(void);\n")
        assert checker.read_declarations(text) == {"rm_kept"}

    def test_typedef_and_struct_field_are_not_declarations(self) -> None:
        """A typedef of a function pointer and a struct field of function type are ignored."""
        text = ("typedef int32_t (*rm_fn)(double);\n"
                "struct s { int32_t (*rm_field)(double); };\n"
                "int32_t rm_after(void);\n")
        assert checker.read_declarations(text) == {"rm_after"}

    def test_static_inline_function_is_not_a_declaration(self) -> None:
        """A static inline function with a body is ignored."""
        text = ("static inline int32_t rm_inl(double a) { return (int32_t)a; }\n"
                "int32_t rm_out(void);\n")
        assert checker.read_declarations(text) == {"rm_out"}

    def test_extern_c_block_is_transparent(self) -> None:
        """Declarations inside extern "C" { ... } are read."""
        text = 'extern "C" {\nint32_t rm_in_c(void);\n}\n'
        assert checker.read_declarations(text) == {"rm_in_c"}

    def test_non_rm_names_are_ignored(self) -> None:
        """Names without the rm_ prefix are ignored."""
        text = "int32_t other_fn(void);\nint32_t rm_x_y(void);\n"
        assert checker.read_declarations(text) == {"rm_x_y"}


if __name__ == "__main__":
    unittest.main()
