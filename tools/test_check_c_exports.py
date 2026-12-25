"""Tests for the header reader of tools/check_c_exports.py.

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
checker = importlib.import_module("check_c_exports")


class HeaderNamesTest(unittest.TestCase):
    """Declarations are read from header text; comments, macros and other forms are not."""

    def names(self, text: str) -> list[str]:
        """Return the sorted declared names of a header text."""
        return sorted(checker.header_names(text))

    def test_name_in_comment_is_not_a_declaration(self) -> None:
        """A block comment that names a function does not declare it."""
        text = "/* rm_sections_old(double x) is gone */\nint32_t rm_sections_new(double x);\n"
        assert self.names(text) == ["rm_sections_new"]

    def test_line_comment_with_name_is_ignored(self) -> None:
        """A line comment that names a function does not declare it."""
        text = "// rm_sections_old(void)\nint32_t rm_sections_new(void);\n"
        assert self.names(text) == ["rm_sections_new"]

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """A function pointer parameter named rm_ is not a declaration."""
        text = "int32_t rm_sections_visit(void (*rm_sections_cb)(double value), double x);\n"
        assert self.names(text) == ["rm_sections_visit"]

    def test_declaration_on_three_lines(self) -> None:
        """A declaration spread over three lines is still one declaration."""
        text = (
            "int32_t\nrm_sections_wide(double width,\n                 double height,\n"
            "                 rm_sections_section *out);\n"
        )
        assert self.names(text) == ["rm_sections_wide"]

    def test_macro_is_not_a_declaration(self) -> None:
        """A macro, including a continued one, is not a declaration."""
        text = (
            "#define RM_SECTIONS_CALL(x) rm_sections_fake(x)\n"
            "#define RM_LONG(x) \\\n  rm_sections_also_fake(x)\n"
            "int32_t rm_sections_real(void);\n"
        )
        assert self.names(text) == ["rm_sections_real"]

    def test_typedef_is_not_a_declaration(self) -> None:
        """A typedef of a function pointer is not a declaration."""
        text = "typedef int32_t (*rm_sections_fn)(double x);\nint32_t rm_sections_real(void);\n"
        assert self.names(text) == ["rm_sections_real"]

    def test_function_pointer_struct_field_is_not_a_declaration(self) -> None:
        """A function pointer field inside a struct body is not a declaration."""
        text = (
            "struct rm_sections_table {\n"
            "    int32_t (*rm_sections_field)(double x);\n"
            "};\n"
            "int32_t rm_sections_real(void);\n"
        )
        assert self.names(text) == ["rm_sections_real"]

    def test_static_inline_is_not_a_declaration(self) -> None:
        """A static inline function with a body is not a declaration."""
        text = (
            "static inline int32_t rm_sections_helper(double x) { return rm_sections_real(x); }\n"
            "int32_t rm_sections_real(double x);\n"
        )
        assert self.names(text) == ["rm_sections_real"]

    def test_extern_c_block_declarations_are_found(self) -> None:
        """Declarations inside an extern "C" block are found."""
        text = (
            '#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "int32_t rm_sections_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        assert self.names(text) == ["rm_sections_inside"]

    def test_names_without_prefix_are_ignored(self) -> None:
        """A declaration whose name lacks the rm_ prefix is ignored."""
        text = "int32_t other_function(void);\nint32_t rm_sections_real(void);\n"
        assert self.names(text) == ["rm_sections_real"]

    def test_removing_one_declaration_changes_the_set(self) -> None:
        """Removing one declaration removes exactly that name from the set."""
        full = "int32_t rm_sections_a(void);\nint32_t rm_sections_b(void);\n"
        less = "int32_t rm_sections_a(void);\n"
        assert self.names(full) == ["rm_sections_a", "rm_sections_b"]
        assert self.names(less) == ["rm_sections_a"]


class MainTest(unittest.TestCase):
    """The command line returns 1 for a usage error."""

    def test_missing_arguments_exit_1(self) -> None:
        """Calling main with no arguments returns 1."""
        assert checker.main([]) == 1


if __name__ == "__main__":
    unittest.main()
