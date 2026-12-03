"""Given the C library, Python calls preserve core results and caller-owned errors."""

import ricemath_verify as verify


def test_version() -> None:
    """Given the package, when loaded, then its version matches the core."""
    assert verify.__version__ == "0.1.0"
