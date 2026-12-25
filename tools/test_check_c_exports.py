#!/usr/bin/env python3
"""Unit tests for the header reader of tools/check_c_exports.py (run: python3 -I tools/test_check_c_exports.py)."""
import os
import sys
import unittest

# With -I the script directory is not on sys.path, so add it explicitly.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from check_c_exports import read_declarations  # noqa: E402


class ReadDeclarationsTest(unittest.TestCase):
    def test_name_in_comments_is_not_a_declaration(self):
        text = "/* int32_t rm_commented(double x); */\n// int32_t rm_line(void);\nint32_t rm_real(void);\n"
        self.assertEqual(read_declarations(text), {"rm_real"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int32_t rm_with_cb(int32_t (*rm_cb)(double), double x);\n"
        self.assertEqual(read_declarations(text), {"rm_with_cb"})

    def test_declaration_on_three_lines(self):
        text = "int32_t\nrm_split(double a,\n    double b);\n"
        self.assertEqual(read_declarations(text), {"rm_split"})

    def test_macro_is_not_a_declaration(self):
        text = ("#define RM_ONE rm_macro_call(1)\n"
                "#define RM_TWO(x) \\\n    rm_continued(x)\n"
                "int32_t rm_kept(void);\n")
        self.assertEqual(read_declarations(text), {"rm_kept"})

    def test_typedef_and_struct_field_are_not_declarations(self):
        text = ("typedef int32_t (*rm_fn)(double);\n"
                "struct s { int32_t (*rm_field)(double); };\n"
                "int32_t rm_after(void);\n")
        self.assertEqual(read_declarations(text), {"rm_after"})

    def test_static_inline_function_is_not_a_declaration(self):
        text = "static inline int32_t rm_inl(double a) { return (int32_t)a; }\nint32_t rm_out(void);\n"
        self.assertEqual(read_declarations(text), {"rm_out"})

    def test_extern_c_block_is_transparent(self):
        text = 'extern "C" {\nint32_t rm_in_c(void);\n}\n'
        self.assertEqual(read_declarations(text), {"rm_in_c"})

    def test_non_rm_names_are_ignored(self):
        text = "int32_t other_fn(void);\nint32_t rm_x_y(void);\n"
        self.assertEqual(read_declarations(text), {"rm_x_y"})


if __name__ == "__main__":
    unittest.main()
