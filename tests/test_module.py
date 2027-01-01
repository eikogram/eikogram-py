"""Module surface: version, ``__all__``, docstrings, and the exception hierarchy."""

from __future__ import annotations

import eikogram

EXPECTED_ALL = {
    "ArcForm",
    "Arrangement",
    "BareRect",
    "Canvas",
    "ClipDef",
    "ClipShape",
    "Color",
    "DeviceBrush",
    "DevicePaint",
    "DevicePen",
    "DevicePoint",
    "DeviceRect",
    "Draw",
    "DrawBody",
    "Drawing",
    "EikogramError",
    "Fill",
    "FillStyle",
    "Gradient",
    "GradientPoint",
    "GradientStop",
    "HatchPatternDef",
    "ImageDraw",
    "Item",
    "LossEntry",
    "LossError",
    "LossReport",
    "Matrix",
    "PathDraw",
    "PathGeometry",
    "PathPaint",
    "PathProgram",
    "Preamble",
    "Provenance",
    "Raster",
    "RasterPatternDef",
    "Segment",
    "ShapeDraw",
    "Stroke",
    "TextDraw",
    "TextNative",
    "TextRun",
    "Width",
    "__version__",
}


def test_module_surface():
    assert eikogram.__version__ == "0.1.0"
    assert set(eikogram.__all__) == EXPECTED_ALL
    for name in EXPECTED_ALL:
        assert hasattr(eikogram, name), name


def test_extension_module_is_reexported():
    assert eikogram.eikogram.__name__ == "eikogram.eikogram"
    assert eikogram.eikogram.__version__ == eikogram.__version__
    assert eikogram.Color is eikogram.eikogram.Color


def test_exception_hierarchy():
    assert issubclass(eikogram.EikogramError, ValueError)
    assert issubclass(eikogram.LossError, eikogram.EikogramError)
    assert issubclass(eikogram.LossError, ValueError)


def test_documentation_strings():
    assert eikogram.__doc__
    assert eikogram.Drawing.__doc__
    assert eikogram.Canvas.__doc__
    assert eikogram.LossReport.__doc__
    assert eikogram.LossError.__doc__
    assert eikogram.Color.__doc__
    assert eikogram.Draw.__doc__
    assert eikogram.PathGeometry.__doc__
    assert eikogram.Gradient.__doc__
    assert eikogram.TextDraw.__doc__
    assert eikogram.Raster.__doc__
