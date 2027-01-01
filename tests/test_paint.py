"""Paint vocabulary: colours, fills, strokes, gradients, arrangement and
resolved device paint."""

from __future__ import annotations

import pytest

import eikogram

RED = eikogram.Color(255, 0, 0)
BLUE = eikogram.Color(0, 0, 255)


def test_color():
    color = eikogram.Color(1, 2, 3)
    assert (color.red, color.green, color.blue) == (1, 2, 3)
    assert repr(color) == "Color(red=1, green=2, blue=3)"
    assert color == eikogram.Color(red=1, green=2, blue=3)
    assert color != eikogram.Color(1, 2, 4)
    assert eikogram.Color.black() == eikogram.Color(0, 0, 0)
    assert eikogram.Color.white() == eikogram.Color(255, 255, 255)


@pytest.mark.parametrize("channel", [("red", -1), ("green", 256), ("blue", 1000)])
def test_color_rejects_out_of_range_channels(channel):
    name, value = channel
    kwargs = {"red": 0, "green": 0, "blue": 0}
    kwargs[name] = value
    with pytest.raises(eikogram.EikogramError) as info:
        eikogram.Color(**kwargs)
    assert name in str(info.value)


def test_gradient_point():
    point = eikogram.GradientPoint(0.25, 0.75)
    assert (point.x, point.y) == (0.25, 0.75)
    assert repr(point) == "GradientPoint(x=0.25, y=0.75)"
    assert point == eikogram.GradientPoint(x=0.25, y=0.75)
    assert point != eikogram.GradientPoint(0.0, 0.0)


def test_gradient_stop():
    stop = eikogram.GradientStop(0.5, BLUE, 0.25)
    assert stop.offset == 0.5
    assert stop.color == BLUE
    assert stop.alpha == 0.25
    assert (
        repr(stop)
        == "GradientStop(offset=0.5, color=Color(red=0, green=0, blue=255), alpha=0.25)"
    )
    assert stop == eikogram.GradientStop(offset=0.5, color=BLUE, alpha=0.25)

    opaque = eikogram.GradientStop.opaque(0.0, RED)
    assert opaque.offset == 0.0
    assert opaque.color == RED
    assert opaque.alpha == 1.0
    assert opaque == eikogram.GradientStop(0.0, RED)
    assert eikogram.GradientStop(0.0, RED, 1.0) == opaque


def test_gradient_linear():
    gradient = eikogram.Gradient.linear(
        eikogram.GradientPoint(0.0, 0.0),
        eikogram.GradientPoint(1.0, 0.0),
        [
            eikogram.GradientStop.opaque(0.0, RED),
            eikogram.GradientStop(1.0, BLUE, 0.5),
        ],
    )
    assert gradient.kind == "linear"
    assert gradient.start == eikogram.GradientPoint(0.0, 0.0)
    assert gradient.end == eikogram.GradientPoint(1.0, 0.0)
    assert gradient.units == "object_bounding_box"
    assert gradient.spread == "pad"
    assert gradient.transform is None
    assert [stop.color for stop in gradient.stops] == [RED, BLUE]
    assert [stop.alpha for stop in gradient.stops] == [1.0, 0.5]
    assert (
        repr(gradient)
        == "Gradient(kind='linear', units='object_bounding_box', spread='pad', stops=2)"
    )
    assert gradient == eikogram.Gradient.linear(
        eikogram.GradientPoint(0.0, 0.0),
        eikogram.GradientPoint(1.0, 0.0),
        [
            eikogram.GradientStop.opaque(0.0, RED),
            eikogram.GradientStop(1.0, BLUE, 0.5),
        ],
    )
    for field in ("center", "radius", "focal", "focal_radius"):
        with pytest.raises(AttributeError):
            getattr(gradient, field)


def test_gradient_linear_with_options():
    transform = eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 2.0, 3.0)
    gradient = eikogram.Gradient.linear(
        eikogram.GradientPoint(0.0, 0.0),
        eikogram.GradientPoint(0.0, 1.0),
        [eikogram.GradientStop.opaque(0.0, RED)],
        units="user_space_on_use",
        spread="repeat",
        transform=transform,
    )
    assert gradient.units == "user_space_on_use"
    assert gradient.spread == "repeat"
    assert gradient.transform == transform


def test_gradient_radial():
    gradient = eikogram.Gradient.radial(
        eikogram.GradientPoint(0.5, 0.5),
        0.5,
        [
            eikogram.GradientStop.opaque(0.0, RED),
            eikogram.GradientStop.opaque(1.0, BLUE),
        ],
    )
    assert gradient.kind == "radial"
    assert gradient.center == eikogram.GradientPoint(0.5, 0.5)
    assert gradient.radius == 0.5
    assert gradient.focal is None
    assert gradient.focal_radius is None
    assert gradient.units == "object_bounding_box"
    assert gradient.spread == "pad"
    assert gradient.transform is None
    assert len(gradient.stops) == 2
    assert (
        repr(gradient)
        == "Gradient(kind='radial', units='object_bounding_box', spread='pad', stops=2)"
    )
    for field in ("start", "end"):
        with pytest.raises(AttributeError):
            getattr(gradient, field)


def test_gradient_radial_with_focal_circle():
    gradient = eikogram.Gradient.radial(
        eikogram.GradientPoint(0.5, 0.5),
        0.5,
        [eikogram.GradientStop.opaque(0.0, RED)],
        focal=eikogram.GradientPoint(0.25, 0.25),
        focal_radius=0.1,
        units="user_space_on_use",
        spread="reflect",
        transform=eikogram.Matrix.identity(),
    )
    assert gradient.focal == eikogram.GradientPoint(0.25, 0.25)
    assert gradient.focal_radius == 0.1
    assert gradient.units == "user_space_on_use"
    assert gradient.spread == "reflect"
    assert gradient.transform == eikogram.Matrix.identity()


def test_gradient_rejects_unknown_units_and_spread():
    stops = [eikogram.GradientStop.opaque(0.0, RED)]
    with pytest.raises(eikogram.EikogramError):
        eikogram.Gradient.linear(
            eikogram.GradientPoint(0.0, 0.0),
            eikogram.GradientPoint(1.0, 0.0),
            stops,
            units="pixels",
        )
    with pytest.raises(eikogram.EikogramError):
        eikogram.Gradient.linear(
            eikogram.GradientPoint(0.0, 0.0),
            eikogram.GradientPoint(1.0, 0.0),
            stops,
            spread="mirror",
        )


def test_fill_style():
    assert eikogram.FillStyle.none().kind == "none"
    assert repr(eikogram.FillStyle.none()) == "FillStyle(kind='none')"

    solid = eikogram.FillStyle.solid(RED)
    assert solid.kind == "solid"
    assert solid.color == RED
    assert repr(solid) == "FillStyle(kind='solid')"
    assert solid == eikogram.FillStyle.solid(RED)
    assert solid != eikogram.FillStyle.none()

    pattern = eikogram.FillStyle.pattern_ref("pattern-1")
    assert pattern.kind == "pattern"
    assert pattern.id == "pattern-1"

    hatch = eikogram.FillStyle.hatch_ref("hatch-1")
    assert hatch.kind == "hatch"
    assert hatch.id == "hatch-1"

    gradient = eikogram.Gradient.linear(
        eikogram.GradientPoint(0.0, 0.0),
        eikogram.GradientPoint(1.0, 0.0),
        [eikogram.GradientStop.opaque(0.0, RED)],
    )
    styled = eikogram.FillStyle.from_gradient(gradient)
    assert styled.kind == "gradient"
    assert styled.gradient == gradient
    assert styled == eikogram.FillStyle.from_gradient(gradient)


def test_fill_style_absent_fields_raise_attribute_error():
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.none().color
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.none().id
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.none().gradient
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.solid(RED).id
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.pattern_ref("p").color
    with pytest.raises(AttributeError):
        _ = eikogram.FillStyle.pattern_ref("p").gradient


def test_fill():
    fill = eikogram.Fill.solid(RED)
    assert fill.kind == "solid"
    assert fill.style == eikogram.FillStyle.solid(RED)
    assert fill.color == RED
    assert fill.opacity == 1.0
    assert repr(fill) == "Fill(kind='solid')"
    assert fill == eikogram.Fill(eikogram.FillStyle.solid(RED))
    assert fill == eikogram.Fill.solid(eikogram.Color(255, 0, 0))
    assert fill != eikogram.Fill.none()

    none = eikogram.Fill.none()
    assert none.kind == "none"
    assert none.style == eikogram.FillStyle.none()
    assert none.opacity == 1.0
    with pytest.raises(AttributeError):
        _ = none.color

    pattern = eikogram.Fill(eikogram.FillStyle.pattern_ref("p"))
    assert pattern.kind == "pattern"
    assert pattern.id == "p"

    translucent = fill.with_opacity(0.5)
    assert translucent.opacity == 0.5
    assert translucent.kind == "solid"
    assert translucent.color == RED
    assert fill.opacity == 1.0  # the original is unchanged
    assert repr(translucent) == "Fill(kind='solid', opacity=0.5)"
    assert eikogram.Fill(eikogram.FillStyle.solid(RED), 0.5) == translucent


def test_fill_gradient():
    gradient = eikogram.Gradient.radial(
        eikogram.GradientPoint(0.5, 0.5),
        0.5,
        [eikogram.GradientStop.opaque(0.0, RED)],
    )
    fill = eikogram.Fill.from_gradient(gradient)
    assert fill.kind == "gradient"
    assert fill.style == eikogram.FillStyle.from_gradient(gradient)
    assert fill.gradient == gradient
    assert fill == eikogram.Fill(eikogram.FillStyle.from_gradient(gradient))
    assert repr(fill) == "Fill(kind='gradient')"
    with pytest.raises(AttributeError):
        _ = fill.color


def test_width():
    assert eikogram.Width.one_pixel().kind == "one_pixel"
    assert eikogram.Width.one_legacy().kind == "one_legacy"
    assert eikogram.Width.zero().kind == "zero"
    scaled = eikogram.Width.scaled(2.5)
    assert scaled.kind == "scaled"
    assert scaled.value == 2.5
    assert isinstance(scaled.value, float)
    count = eikogram.Width.count(3)
    assert count.kind == "count"
    assert count.value == 3
    assert isinstance(count.value, int)

    assert repr(scaled) == "Width(kind='scaled')"
    assert scaled == eikogram.Width.scaled(2.5)
    assert scaled != eikogram.Width.scaled(2.0)
    for width in (eikogram.Width.one_pixel(), eikogram.Width.zero()):
        with pytest.raises(AttributeError):
            _ = width.value


def test_stroke_solid():
    stroke = eikogram.Stroke.solid(
        RED,
        eikogram.Width.scaled(2.0),
        dash=[4.0, 2.0],
        cap="round",
        join="miter",
        miter_limit=10.0,
        opacity=0.5,
    )
    assert stroke.kind == "solid"
    assert stroke.color == RED
    assert stroke.width == eikogram.Width.scaled(2.0)
    assert stroke.dash == [4.0, 2.0]
    assert stroke.cap == "round"
    assert stroke.join == "miter"
    assert stroke.miter_limit == 10.0
    assert stroke.opacity == 0.5
    assert repr(stroke) == "Stroke(kind='solid')"
    assert stroke == eikogram.Stroke.solid(
        RED,
        eikogram.Width.scaled(2.0),
        dash=[4.0, 2.0],
        cap="round",
        join="miter",
        miter_limit=10.0,
        opacity=0.5,
    )
    assert stroke != eikogram.Stroke.none_with_zero_width()


def test_stroke_solid_defaults():
    stroke = eikogram.Stroke.solid(BLUE, eikogram.Width.one_pixel())
    assert stroke.kind == "solid"
    assert stroke.dash is None
    assert stroke.cap is None
    assert stroke.join is None
    assert stroke.miter_limit is None
    assert stroke.opacity == 1.0


def test_stroke_solid_joins():
    miter = eikogram.Stroke.solid(
        RED, eikogram.Width.scaled(1.0), join="miter", miter_limit=4.0
    )
    assert miter.join == "miter"
    assert miter.miter_limit == 4.0
    assert eikogram.Stroke.solid(RED, eikogram.Width.scaled(1.0), join="bevel").join == "bevel"
    assert eikogram.Stroke.solid(RED, eikogram.Width.scaled(1.0), join="round").join == "round"
    assert eikogram.Stroke.solid(RED, eikogram.Width.scaled(1.0), join="miter", miter_limit=4.0).miter_limit == 4.0


def test_stroke_solid_rejects_invalid_style_arguments():
    width = eikogram.Width.scaled(1.0)
    with pytest.raises(eikogram.EikogramError):
        eikogram.Stroke.solid(RED, width, join="miter")
    with pytest.raises(eikogram.EikogramError):
        eikogram.Stroke.solid(RED, width, miter_limit=4.0)
    with pytest.raises(eikogram.EikogramError):
        eikogram.Stroke.solid(RED, width, join="bevel", miter_limit=4.0)
    with pytest.raises(eikogram.EikogramError):
        eikogram.Stroke.solid(RED, width, cap="pointed")
    with pytest.raises(eikogram.EikogramError):
        eikogram.Stroke.solid(RED, width, join="sharp")


def test_stroke_other_kinds():
    zero = eikogram.Stroke.none_with_zero_width()
    assert zero.kind == "none_with_zero_width"
    assert repr(zero) == "Stroke(kind='none_with_zero_width')"
    for field in ("color", "width", "dash", "cap", "join", "miter_limit", "opacity"):
        with pytest.raises(AttributeError):
            getattr(zero, field)

    from_fill = eikogram.Stroke.from_fill(RED)
    assert from_fill.kind == "from_fill"
    assert from_fill.color == RED
    assert repr(from_fill) == "Stroke(kind='from_fill')"
    with pytest.raises(AttributeError):
        _ = from_fill.width
    assert from_fill == eikogram.Stroke.from_fill(RED)


def test_path_paint_default():
    paint = eikogram.PathPaint()
    assert paint.fill is None
    assert paint.stroke is None
    assert paint.clip is None
    assert paint.stroke_from_fill is False
    assert paint.opacity == 1.0
    assert repr(paint) == "PathPaint(fill=False, stroke=False, clip=None)"
    assert paint == eikogram.PathPaint(
        fill=None, stroke=None, clip=None, stroke_from_fill=False, opacity=1.0
    )


def test_path_paint_full():
    fill = eikogram.Fill.solid(RED)
    stroke = eikogram.Stroke.solid(BLUE, eikogram.Width.scaled(1.5))
    paint = eikogram.PathPaint(
        fill=fill, stroke=stroke, clip=3, stroke_from_fill=True, opacity=0.75
    )
    assert paint.fill == fill
    assert paint.stroke == stroke
    assert paint.clip == 3
    assert paint.stroke_from_fill is True
    assert paint.opacity == 0.75
    assert repr(paint) == "PathPaint(fill=True, stroke=True, clip=3)"
    assert paint == eikogram.PathPaint(
        fill=fill, stroke=stroke, clip=3, stroke_from_fill=True, opacity=0.75
    )
    assert paint != eikogram.PathPaint(fill=fill, stroke=stroke, clip=3)


def test_arrangement_kinds():
    variants = [
        ("region_stroke_first", eikogram.Arrangement.region_stroke_first()),
        ("region_fill_first", eikogram.Arrangement.region_fill_first()),
        ("deferred_path", eikogram.Arrangement.deferred_path()),
        ("form_closed", eikogram.Arrangement.form_closed()),
        ("attr_map", eikogram.Arrangement.attr_map()),
        ("solid_rect_fill", eikogram.Arrangement.solid_rect_fill()),
        ("bare_shape", eikogram.Arrangement.bare_shape()),
    ]
    for kind, arrangement in variants:
        assert arrangement.kind == kind
        assert repr(arrangement) == f"Arrangement(kind='{kind}')"
        assert arrangement == getattr(eikogram.Arrangement, kind)()
        with pytest.raises(AttributeError):
            _ = arrangement.leading_fill_space


def test_arrangement_contour_open():
    plain = eikogram.Arrangement.contour_open()
    assert plain.kind == "contour_open"
    assert plain.leading_fill_space is False
    variant = eikogram.Arrangement.contour_open(leading_fill_space=True)
    assert variant.kind == "contour_open"
    assert variant.leading_fill_space is True
    assert variant != plain
    assert variant == eikogram.Arrangement.contour_open(True)


def test_device_pen():
    pen = eikogram.DevicePen(1, eikogram.DevicePoint(2, 3), RED)
    assert pen.style == 1
    assert pen.width == eikogram.DevicePoint(2, 3)
    assert pen.color == RED
    assert repr(pen) == "DevicePen(style=1, width=DevicePoint(x=2, y=3))"
    assert pen == eikogram.DevicePen(1, eikogram.DevicePoint(2, 3), RED)
    assert pen != eikogram.DevicePen(2, eikogram.DevicePoint(2, 3), RED)


def test_device_brush():
    solid = eikogram.DeviceBrush.solid(5, RED)
    assert solid.kind == "solid"
    assert solid.style == 5
    assert solid.color == RED
    assert repr(solid) == "DeviceBrush(kind='solid')"
    with pytest.raises(AttributeError):
        _ = solid.id

    pattern = eikogram.DeviceBrush.pattern("p1")
    assert pattern.kind == "pattern"
    assert pattern.id == "p1"
    assert repr(pattern) == "DeviceBrush(kind='pattern')"
    with pytest.raises(AttributeError):
        _ = pattern.style
    with pytest.raises(AttributeError):
        _ = pattern.color
    assert pattern == eikogram.DeviceBrush.pattern("p1")
    assert pattern != solid


def test_device_paint():
    paint = eikogram.DevicePaint(
        pen=eikogram.DevicePen(1, eikogram.DevicePoint(2, 3), RED),
        brush=eikogram.DeviceBrush.pattern("p1"),
        miter_limit=4.0,
    )
    assert paint.pen == eikogram.DevicePen(1, eikogram.DevicePoint(2, 3), RED)
    assert paint.brush == eikogram.DeviceBrush.pattern("p1")
    assert paint.miter_limit == 4.0
    assert repr(paint) == "DevicePaint(pen=True, brush=True, miter_limit=4.0)"
    assert paint == eikogram.DevicePaint(
        pen=eikogram.DevicePen(1, eikogram.DevicePoint(2, 3), RED),
        brush=eikogram.DeviceBrush.pattern("p1"),
        miter_limit=4.0,
    )

    empty = eikogram.DevicePaint()
    assert empty.pen is None
    assert empty.brush is None
    assert empty.miter_limit is None
    assert repr(empty) == "DevicePaint(pen=False, brush=False, miter_limit=None)"
