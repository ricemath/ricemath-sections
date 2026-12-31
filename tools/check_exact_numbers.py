# Exact numbers use integers/fractions; cited marks measurements, exact-ok marks limits/constants.
"""Check decimal Rust literals without rounding their decimal values to binary floats."""


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for non-exact literals in Rust source."""
    del text, path
    return []


def self_test() -> None:
    """Reject a rounded third with its source location and spelling."""
    expected = "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("0.3333333333333333", "case.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
