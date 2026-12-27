# Copyright (c) 2026 Kevin J. Rice
"""Stateless exceptions copied from each call's C detail."""

from ._native import LIB, TYPES

ErrorDetail = TYPES["Detail"]


class VerifyError(Exception):
    """A C failure with its status, position, text, and present numeric fields."""

    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, code: int, detail: ErrorDetail) -> None:
        """Copy the caller-owned detail before raising."""
        self.status, self.kind = code, LIB.rm_verify_error_kind(code)
        self.kind_name = LIB.rm_verify_error_kind_name(code).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (code >> 8) - 1 if code >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


_NAMES = "InvalidInput NoValue Format Io NullPointer Panic Unknown"
_BASES = (ValueError, ArithmeticError, ValueError, OSError, ValueError, RuntimeError, RuntimeError)
ERRORS = tuple(
    type(f"{name}Error", (VerifyError, base), {"__doc__": f"C {name}Error failure."})
    for name, base in zip(_NAMES.split(), _BASES, strict=True)
)


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception for the low-byte kind; zero is success."""
    if code:
        raise ERRORS[min((code & 255) - 1, len(ERRORS) - 1)](code, detail)
