# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it inside the platform wheel of pyrmsections."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-sections-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_sections_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_sections_capi.dylib"
    return "libricemath_sections_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of pyrmsections/_lib/."""

    def run(self) -> None:
        """Build the Python files, then the C library."""
        super().run()
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            ["cargo", "build", "--release", "--locked", "-p", CRATE, "--manifest-path", manifest]
        )
        target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (target / triple if triple else target) / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmsections" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel per platform for every Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part for the platform tag."""
        return True


# Keep build output out of python/: the build copy and the egg-info go under target/.
BUILD_BASE = ROOT / "target" / "python-build"
EGG_BASE = BUILD_BASE / "egg-info"
EGG_BASE.mkdir(parents=True, exist_ok=True)

setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(BUILD_BASE)},
        "egg_info": {"egg_base": os.path.relpath(EGG_BASE, Path(__file__).resolve().parent)},
    },
)
