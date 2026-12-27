# Copyright (c) 2026 Kevin J. Rice
"""Vulture whitelist: public names that callers read, so this package never uses them itself.

Vulture only parses this file. Each name below is read here so that it counts as used. The names
stay public: removing any of them would change the public API.

The package is loaded with importlib because pyright, run on this folder without the package on its
path, cannot resolve a static import of pyrmathverify. The loaded names are read the same way.
"""

import importlib

__all__ = ["CLASS_MEMBERS", "ERROR_FIELDS"]

_errors = importlib.import_module("pyrmathverify._errors")
_types = importlib.import_module("pyrmathverify._types")
VerifyError = _errors.VerifyError
Class = _types.Class

# VerifyError fields, set in __init__ and read by callers of the exception.
ERROR_FIELDS = (VerifyError.status, VerifyError.kind, VerifyError.position)

# Class members, read by callers as values of the public IntEnum.
CLASS_MEMBERS = (
    Class.Nan,
    Class.NegInfinite,
    Class.NegNormal,
    Class.NegSubnormal,
    Class.NegZero,
    Class.PosZero,
    Class.PosSubnormal,
    Class.PosNormal,
    Class.PosInfinite,
)
