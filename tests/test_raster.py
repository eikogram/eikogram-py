"""Raster references: embedded image payloads and raster pattern definitions."""

from __future__ import annotations

import pytest

import eikogram

RED = eikogram.Color(255, 0, 0)
WHITE = eikogram.Color(255, 255, 255)


def test_raster():
    png = eikogram.Raster("png", b"\x89PNG\r\n\x1a\n")
    assert png.format == "png"
    assert png.payload == b"\x89PNG\r\n\x1a\n"
    assert repr(png) == "Raster(format='png', payload_bytes=8)"
    assert png == eikogram.Raster.png(b"\x89PNG\r\n\x1a\n")
    with pytest.raises(AttributeError):
        _ = png.zero_padded

    jpeg = eikogram.Raster("jpeg", b"\xff\xd8\xff", zero_padded=True)
    assert jpeg.format == "jpeg"
    assert jpeg.zero_padded is True
    assert jpeg.payload == b"\xff\xd8\xff"
    assert jpeg == eikogram.Raster.jpeg(b"\xff\xd8\xff", zero_padded=True)
    assert repr(jpeg) == "Raster(format='jpeg', payload_bytes=3)"
    assert eikogram.Raster.jpeg(b"abc").zero_padded is False


def test_raster_rejects_invalid_arguments():
    with pytest.raises(eikogram.EikogramError):
        eikogram.Raster("gif", b"")
    with pytest.raises(eikogram.EikogramError):
        eikogram.Raster("png", b"", zero_padded=True)


def test_raster_pattern_def():
    raster = eikogram.Raster.png(b"png-bytes")
    pattern = eikogram.RasterPatternDef(1, raster, 10, 20)
    assert pattern.id == 1
    assert pattern.raster == raster
    assert pattern.width == 10
    assert pattern.height == 20
    assert repr(pattern) == "RasterPatternDef(id=1, width=10, height=20)"
    assert pattern == eikogram.RasterPatternDef(1, raster, 10, 20)
    assert pattern != eikogram.RasterPatternDef(2, raster, 10, 20)
