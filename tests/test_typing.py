"""PEP 561 type information: the stub and py.typed marker ship with the package."""

from __future__ import annotations

import importlib.resources
import re

import eikogram


def test_package_ships_pep561_type_information():
    package = importlib.resources.files("eikogram")
    assert (package / "py.typed").is_file()
    stub = (package / "__init__.pyi").read_text(encoding="utf-8")
    assert "__version__: str" in stub
    for name in eikogram.__all__:
        if name == "__version__":
            continue
        if name[0].isupper():
            assert re.search(rf"^class {name}\b", stub, re.M), f"{name} missing from the stub"
        else:
            assert re.search(rf"^def {name}\b", stub, re.M), f"{name} missing from the stub"


def test_stub_declares_the_constructors():
    stub = importlib.resources.files("eikogram").joinpath("__init__.pyi").read_text(
        encoding="utf-8"
    )
    for declaration in (
        "class Drawing:",
        "class Canvas:",
        "class Preamble:",
        "class Color:",
        "class Fill:",
        "class Stroke:",
        "class LossEntry:",
        "class LossReport:",
        "class LossError(EikogramError):",
        "class EikogramError(ValueError):",
        "def raise_for_loss(self) -> None:",
        "def with_opacity(self, opacity: float) -> Fill:",
    ):
        assert declaration in stub, declaration
