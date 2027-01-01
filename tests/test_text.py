"""Text vocabulary: text runs, resolved device facts, and recovered native
font facts."""

from __future__ import annotations

import pytest

import eikogram

RED = eikogram.Color(255, 0, 0)


def test_text_native():
    native = eikogram.TextNative(900, 12.0, 4.5)
    assert native.escapement == 900
    assert native.height == 12.0
    assert native.y == 4.5
    assert repr(native) == "TextNative(escapement=900, height=12.0, y=4.5)"
    assert native == eikogram.TextNative(escapement=900, height=12.0, y=4.5)
    assert native != eikogram.TextNative(900)

    bare = eikogram.TextNative(-900)
    assert bare.escapement == -900
    assert bare.height is None
    assert bare.y is None
    assert repr(bare) == "TextNative(escapement=-900, height=None, y=None)"


def test_text_run():
    bounds = eikogram.DeviceRect(0, 0, 10, 20)
    reference = eikogram.DevicePoint(5, 6)
    run = eikogram.TextRun(bounds, reference, b"font-bytes", 2)
    assert run.bounds == bounds
    assert run.reference == reference
    assert run.font == b"font-bytes"
    assert isinstance(run.font, bytes)
    assert run.align == 2
    assert repr(run) == "TextRun(align=2, font_bytes=10)"
    assert run == eikogram.TextRun(bounds, reference, b"font-bytes", 2)
    assert run != eikogram.TextRun(bounds, reference, b"font-bytes", 3)


def test_text_draw_minimal():
    text = eikogram.TextDraw(10.0, 50.0, 12.0, "Hello")
    assert text.x == 10.0
    assert text.y == 50.0
    assert text.font_height == 12.0
    assert text.content == "Hello"
    assert text.face is None
    assert text.color == eikogram.Color.black()
    assert text.rotation is None
    assert text.italic is False
    assert text.underline is False
    assert text.strikeout is False
    assert text.weight == 0
    assert text.anchor == "start"
    assert text.baseline == "at_y"
    assert text.native is None
    assert text.font_continuation is False
    assert text.device_run is None
    assert repr(text) == "TextDraw(x=10.0, y=50.0, content='Hello')"
    assert text == eikogram.TextDraw(x=10.0, y=50.0, font_height=12.0, content="Hello")
    assert text != eikogram.TextDraw(10.0, 50.0, 12.0, "Bye")


def test_text_draw_full():
    native = eikogram.TextNative(900, 12.0, 4.0)
    run = eikogram.TextRun(
        eikogram.DeviceRect(0, 0, 20, 20), eikogram.DevicePoint(1, 2), b"font", 1
    )
    text = eikogram.TextDraw(
        10.0,
        50.0,
        12.0,
        "Hello",
        face="Helvetica",
        color=RED,
        rotation=90,
        italic=True,
        underline=True,
        strikeout=True,
        weight=700,
        anchor="middle",
        baseline="raised",
        native=native,
        font_continuation=True,
        device_run=run,
    )
    assert text.face == "Helvetica"
    assert text.color == RED
    assert text.rotation == 90
    assert text.italic is True
    assert text.underline is True
    assert text.strikeout is True
    assert text.weight == 700
    assert text.anchor == "middle"
    assert text.baseline == "raised"
    assert text.content == "Hello"
    assert text.native == native
    assert text.font_continuation is True
    assert text.device_run == run
    assert text == eikogram.TextDraw(
        10.0,
        50.0,
        12.0,
        "Hello",
        face="Helvetica",
        color=RED,
        rotation=90,
        italic=True,
        underline=True,
        strikeout=True,
        weight=700,
        anchor="middle",
        baseline="raised",
        native=native,
        font_continuation=True,
        device_run=run,
    )


@pytest.mark.parametrize("anchor", ["start", "middle", "end"])
def test_text_draw_anchors(anchor):
    assert eikogram.TextDraw(0.0, 0.0, 10.0, "x", anchor=anchor).anchor == anchor


@pytest.mark.parametrize("baseline", ["at_y", "raised"])
def test_text_draw_baselines(baseline):
    assert eikogram.TextDraw(0.0, 0.0, 10.0, "x", baseline=baseline).baseline == baseline


def test_text_draw_kind_strings_are_case_insensitive():
    assert eikogram.TextDraw(0.0, 0.0, 10.0, "x", anchor="MIDDLE").anchor == "middle"
    assert eikogram.TextDraw(0.0, 0.0, 10.0, "x", baseline="Raised").baseline == "raised"


def test_text_draw_rejects_unknown_kind_strings():
    with pytest.raises(eikogram.EikogramError) as info:
        eikogram.TextDraw(0.0, 0.0, 10.0, "x", anchor="centre")
    assert "anchor" in str(info.value)
    with pytest.raises(eikogram.EikogramError) as info:
        eikogram.TextDraw(0.0, 0.0, 10.0, "x", baseline="top")
    assert "baseline" in str(info.value)
