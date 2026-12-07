# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it into the platform wheel of pyrmverify."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:  # setuptools 70.1 and later
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools 68 to 70.0 take the command from the wheel package
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-verify-capi"
LIBRARIES = {"darwin": "libricemath_verify_capi.dylib", "win32": "ricemath_verify_capi.dll"}


def library_name() -> str:
    """Return the shared library file name of this platform."""
    return LIBRARIES.get(sys.platform, "libricemath_verify_capi.so")


class BuildWithLibrary(build_py):
    """Run the cargo release build and copy the shared library into pyrmverify/_lib/."""

    def run(self) -> None:
        """Build the Python files, then add the C library to the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: it builds the C library of the wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE],
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        release = target / triple / "release" if triple else target / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo build did not write {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmverify" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific: the wheel holds a native library."""

    def has_ext_modules(self) -> bool:
        """Return True, so the wheel tag names the platform and never `any`."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes loads the library from any Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
