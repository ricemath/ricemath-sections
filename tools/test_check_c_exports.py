#!/usr/bin/env python3
"""Tests for the header reader of tools/check_c_exports.py (run: python3 -I tools/test_check_c_exports.py)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_c_exports as checker  # noqa: E402


class HeaderNamesTest(unittest.TestCase):
    def names(self, text):
        return sorted(checker.header_names(text))

    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* rm_sections_old(double x) is gone */\nint32_t rm_sections_new(double x);\n"
        self.assertEqual(self.names(text), ["rm_sections_new"])

    def test_line_comment_with_name_is_ignored(self):
        text = "// rm_sections_old(void)\nint32_t rm_sections_new(void);\n"
        self.assertEqual(self.names(text), ["rm_sections_new"])

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int32_t rm_sections_visit(void (*rm_sections_cb)(double value), double x);\n"
        self.assertEqual(self.names(text), ["rm_sections_visit"])

    def test_declaration_on_three_lines(self):
        text = (
            "int32_t\nrm_sections_wide(double width,\n                 double height,\n"
            "                 rm_sections_section *out);\n"
        )
        self.assertEqual(self.names(text), ["rm_sections_wide"])

    def test_macro_is_not_a_declaration(self):
        text = (
            "#define RM_SECTIONS_CALL(x) rm_sections_fake(x)\n"
            "#define RM_LONG(x) \\\n  rm_sections_also_fake(x)\n"
            "int32_t rm_sections_real(void);\n"
        )
        self.assertEqual(self.names(text), ["rm_sections_real"])

    def test_typedef_is_not_a_declaration(self):
        text = "typedef int32_t (*rm_sections_fn)(double x);\nint32_t rm_sections_real(void);\n"
        self.assertEqual(self.names(text), ["rm_sections_real"])

    def test_function_pointer_struct_field_is_not_a_declaration(self):
        text = (
            "struct rm_sections_table {\n"
            "    int32_t (*rm_sections_field)(double x);\n"
            "};\n"
            "int32_t rm_sections_real(void);\n"
        )
        self.assertEqual(self.names(text), ["rm_sections_real"])

    def test_static_inline_is_not_a_declaration(self):
        text = (
            "static inline int32_t rm_sections_helper(double x) { return rm_sections_real(x); }\n"
            "int32_t rm_sections_real(double x);\n"
        )
        self.assertEqual(self.names(text), ["rm_sections_real"])

    def test_extern_c_block_declarations_are_found(self):
        text = (
            "#ifdef __cplusplus\nextern \"C\" {\n#endif\n"
            "int32_t rm_sections_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        self.assertEqual(self.names(text), ["rm_sections_inside"])

    def test_names_without_prefix_are_ignored(self):
        text = "int32_t other_function(void);\nint32_t rm_sections_real(void);\n"
        self.assertEqual(self.names(text), ["rm_sections_real"])

    def test_removing_one_declaration_changes_the_set(self):
        full = "int32_t rm_sections_a(void);\nint32_t rm_sections_b(void);\n"
        less = "int32_t rm_sections_a(void);\n"
        self.assertEqual(self.names(full), ["rm_sections_a", "rm_sections_b"])
        self.assertEqual(self.names(less), ["rm_sections_a"])


class MainTest(unittest.TestCase):
    def test_missing_arguments_exit_1(self):
        self.assertEqual(checker.main([]), 1)


if __name__ == "__main__":
    unittest.main()
