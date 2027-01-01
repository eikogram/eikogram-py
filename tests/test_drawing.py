"""The drawing vocabulary: canvas, preamble, definitions, shapes, paths,
text, images, display-list items, and the drawing."""

from __future__ import annotations

import pytest

import eikogram

RED = eikogram.Color(255, 0, 0)
WHITE = eikogram.Color(255, 255, 255)
IDENTITY = eikogram.Matrix.identity()


def path_geometry(join="tuple"):
    return eikogram.PathGeometry(
        join,
        [
            eikogram.Segment.move_to(0.0, 0.0),
            eikogram.Segment.line_to(10.0, 0.0),
            eikogram.Segment.line_to(10.0, 10.0),
            eikogram.Segment.close(),
        ],
    )


def test_preamble():
    assert (eikogram.Preamble().tx, eikogram.Preamble().ty) == (0.0, 0.0)
    preamble = eikogram.Preamble(10.0, 5.0)
    assert (preamble.tx, preamble.ty) == (10.0, 5.0)
    assert repr(preamble) == "Preamble(tx=10.0, ty=5.0)"
    assert preamble == eikogram.Preamble(tx=10.0, ty=5.0)
    assert preamble != eikogram.Preamble()


def test_canvas():
    canvas = eikogram.Canvas(
        100.0,
        50.0,
        eikogram.Preamble(10.0, 5.0),
        degenerate_y_repair=True,
        alias_namespace=True,
        scale=2,
    )
    assert canvas.width == 100.0
    assert canvas.height == 50.0
    assert canvas.preamble == eikogram.Preamble(10.0, 5.0)
    assert canvas.degenerate_y_repair is True
    assert canvas.alias_namespace is True
    assert canvas.scale == 2
    assert repr(canvas) == "Canvas(width=100.0, height=50.0, scale=2)"
    assert canvas == eikogram.Canvas(
        width=100.0,
        height=50.0,
        preamble=eikogram.Preamble(10.0, 5.0),
        degenerate_y_repair=True,
        alias_namespace=True,
        scale=2,
    )

    minimal = eikogram.Canvas(10.0, 20.0)
    assert minimal.preamble == eikogram.Preamble()
    assert minimal.degenerate_y_repair is False
    assert minimal.alias_namespace is False
    assert minimal.scale == 1
    assert repr(minimal) == "Canvas(width=10.0, height=20.0, scale=1)"
    assert minimal != canvas


def test_device_point_and_rect():
    point = eikogram.DevicePoint(1, -2)
    assert (point.x, point.y) == (1, -2)
    assert repr(point) == "DevicePoint(x=1, y=-2)"
    assert point == eikogram.DevicePoint(x=1, y=-2)
    assert point != eikogram.DevicePoint(1, 2)

    rect = eikogram.DeviceRect(0, 1, 10, 11)
    assert (rect.left, rect.top, rect.right, rect.bottom) == (0, 1, 10, 11)
    assert repr(rect) == "DeviceRect(left=0, top=1, right=10, bottom=11)"
    assert rect == eikogram.DeviceRect(left=0, top=1, right=10, bottom=11)
    assert rect != eikogram.DeviceRect(0, 0, 10, 11)


def test_clip_shape():
    geometry = path_geometry()
    bounds = eikogram.ClipShape.bounds(geometry)
    assert bounds.kind == "bounds"
    assert bounds.geometry == geometry
    assert repr(bounds) == "ClipShape(kind='bounds')"
    path = eikogram.ClipShape.path(geometry)
    assert path.kind == "path"
    assert path.geometry == geometry
    assert repr(path) == "ClipShape(kind='path')"
    assert bounds != path
    assert eikogram.ClipShape.bounds(geometry) == bounds


def test_clip_def():
    clip = eikogram.ClipDef(7, eikogram.ClipShape.bounds(path_geometry()))
    assert clip.id == 7
    assert clip.kind == "bounds"
    assert clip.geometry == path_geometry()
    assert clip.shape == eikogram.ClipShape.bounds(path_geometry())
    assert repr(clip) == "ClipDef(id=7, kind='bounds')"
    assert clip == eikogram.ClipDef(7, eikogram.ClipShape.bounds(path_geometry()))
    assert clip != eikogram.ClipDef(8, eikogram.ClipShape.bounds(path_geometry()))

    path_clip = eikogram.ClipDef(3, eikogram.ClipShape.path(path_geometry()))
    assert path_clip.kind == "path"
    assert path_clip.id == 3


def test_hatch_pattern_def():
    pattern = eikogram.HatchPatternDef("h1", "diagonal_cross", RED, WHITE)
    assert pattern.id == "h1"
    assert pattern.style == "diagonal_cross"
    assert pattern.foreground == RED
    assert pattern.background == WHITE
    assert repr(pattern) == "HatchPatternDef(id='h1', style='diagonal_cross')"
    assert pattern == eikogram.HatchPatternDef("h1", "diagonal_cross", RED, WHITE)

    plain = eikogram.HatchPatternDef("h2", "cross", RED)
    assert plain.style == "cross"
    assert plain.background is None
    assert plain != pattern
    for style in (
        "horizontal",
        "vertical",
        "forward_diagonal",
        "back_diagonal",
        "cross",
        "diagonal_cross",
    ):
        assert eikogram.HatchPatternDef("h", style, RED).style == style
    with pytest.raises(eikogram.EikogramError):
        eikogram.HatchPatternDef("h", "zigzag", RED)


def test_bare_rect():
    rect = eikogram.BareRect("0", "0", "10", "20", "#ff0000")
    assert (rect.x, rect.y, rect.width, rect.height, rect.fill) == (
        "0",
        "0",
        "10",
        "20",
        "#ff0000",
    )
    assert (
        repr(rect)
        == "BareRect(x='0', y='0', width='10', height='20', fill='#ff0000')"
    )
    assert rect == eikogram.BareRect(x="0", y="0", width="10", height="20", fill="#ff0000")
    assert rect != eikogram.BareRect("0", "0", "10", "20", "#00ff00")


def test_provenance():
    bare = eikogram.BareRect("0", "0", "10", "20", "#ff0000")
    rect_text = eikogram.Provenance.rect_text(bare)
    assert rect_text.kind == "rect_text"
    assert rect_text.rect == bare
    assert repr(rect_text) == "Provenance(kind='rect_text')"
    with pytest.raises(AttributeError):
        _ = rect_text.color

    stroke_color = eikogram.Provenance.stroke_color(RED)
    assert stroke_color.kind == "stroke_color"
    assert stroke_color.color == RED
    assert repr(stroke_color) == "Provenance(kind='stroke_color')"
    with pytest.raises(AttributeError):
        _ = stroke_color.rect

    jpeg = eikogram.Provenance.jpeg()
    assert jpeg.kind == "jpeg"
    assert repr(jpeg) == "Provenance(kind='jpeg')"
    with pytest.raises(AttributeError):
        _ = jpeg.rect
    with pytest.raises(AttributeError):
        _ = jpeg.color

    assert rect_text != stroke_color
    assert rect_text == eikogram.Provenance.rect_text(bare)


def test_shape_draw_rect():
    shape = eikogram.ShapeDraw.rect(10.0, 20.0, 100.0, 50.0)
    assert shape.kind == "rect"
    assert (shape.x, shape.y, shape.width, shape.height) == (10.0, 20.0, 100.0, 50.0)
    assert repr(shape) == "ShapeDraw(kind='rect')"
    assert shape == eikogram.ShapeDraw.rect(10.0, 20.0, 100.0, 50.0)
    for field in ("rx", "ry", "cx", "cy"):
        with pytest.raises(AttributeError):
            getattr(shape, field)


def test_shape_draw_rounded_rect():
    shape = eikogram.ShapeDraw.rounded_rect(1.0, 2.0, 30.0, 40.0, 5.0, 6.0)
    assert shape.kind == "rounded_rect"
    assert (shape.x, shape.y, shape.width, shape.height) == (1.0, 2.0, 30.0, 40.0)
    assert (shape.rx, shape.ry) == (5.0, 6.0)
    with pytest.raises(AttributeError):
        _ = shape.cx
    assert shape == eikogram.ShapeDraw.rounded_rect(1.0, 2.0, 30.0, 40.0, 5.0, 6.0)
    assert shape != eikogram.ShapeDraw.rect(1.0, 2.0, 30.0, 40.0)


def test_shape_draw_ellipse():
    shape = eikogram.ShapeDraw.ellipse(5.0, 6.0, 7.0, 8.0)
    assert shape.kind == "ellipse"
    assert (shape.cx, shape.cy, shape.rx, shape.ry) == (5.0, 6.0, 7.0, 8.0)
    with pytest.raises(AttributeError):
        _ = shape.x
    with pytest.raises(AttributeError):
        _ = shape.y
    assert shape == eikogram.ShapeDraw.ellipse(5.0, 6.0, 7.0, 8.0)


def arc_form():
    return eikogram.ArcForm(
        "pie",
        True,
        eikogram.DevicePoint(0, 0),
        eikogram.DevicePoint(1, 1),
        eikogram.DeviceRect(0, 0, 10, 10),
        eikogram.DevicePoint(10, 5),
        eikogram.DevicePoint(5, 10),
    )


def test_arc_form():
    arc = arc_form()
    assert arc.kind == "pie"
    assert arc.clockwise is True
    assert arc.prefix == eikogram.DevicePoint(0, 0)
    assert arc.finish == eikogram.DevicePoint(1, 1)
    assert arc.arc_box == eikogram.DeviceRect(0, 0, 10, 10)
    assert arc.start == eikogram.DevicePoint(10, 5)
    assert arc.end == eikogram.DevicePoint(5, 10)
    assert repr(arc) == "ArcForm(kind='pie', clockwise=True)"
    assert arc == arc_form()
    assert eikogram.ArcForm(
        "arc",
        False,
        eikogram.DevicePoint(0, 0),
        eikogram.DevicePoint(0, 0),
        eikogram.DeviceRect(0, 0, 1, 1),
        eikogram.DevicePoint(0, 0),
        eikogram.DevicePoint(0, 0),
    ).kind == "arc"
    with pytest.raises(eikogram.EikogramError):
        eikogram.ArcForm(
            "wedge",
            False,
            eikogram.DevicePoint(0, 0),
            eikogram.DevicePoint(0, 0),
            eikogram.DeviceRect(0, 0, 1, 1),
            eikogram.DevicePoint(0, 0),
            eikogram.DevicePoint(0, 0),
        )


def test_path_program_unit_kinds():
    for kind in (
        "polygon",
        "polyline",
        "curves_per_contour",
        "line_from_current",
        "curve_from_current",
        "segments",
    ):
        program = getattr(eikogram.PathProgram, kind)()
        assert program.kind == kind
        assert repr(program) == f"PathProgram(kind='{kind}')"
        assert program == getattr(eikogram.PathProgram, kind)()


def test_path_program_multi_contour():
    program = eikogram.PathProgram.multi_contour(True)
    assert program.kind == "multi_contour"
    assert program.closed is True
    assert eikogram.PathProgram.multi_contour(False).closed is False
    assert program != eikogram.PathProgram.multi_contour(False)
    with pytest.raises(AttributeError):
        _ = program.paint


def test_path_program_figure():
    program = eikogram.PathProgram.figure(
        "stroke_fill", pending=True, closed_regions=True
    )
    assert program.kind == "figure"
    assert program.paint == "stroke_fill"
    assert program.pending is True
    assert program.closed_regions is True
    assert repr(program) == "PathProgram(kind='figure')"
    assert program == eikogram.PathProgram.figure(
        "stroke_fill", pending=True, closed_regions=True
    )
    plain = eikogram.PathProgram.figure("fill")
    assert plain.paint == "fill"
    assert plain.pending is False
    assert plain.closed_regions is False
    assert eikogram.PathProgram.figure("stroke").paint == "stroke"
    with pytest.raises(eikogram.EikogramError):
        eikogram.PathProgram.figure("none")
    with pytest.raises(AttributeError):
        _ = plain.closed


def test_path_program_blit_and_poly_bezier():
    extent = eikogram.DevicePoint(3, 4)
    blit = eikogram.PathProgram.blit(extent)
    assert blit.kind == "blit"
    assert blit.extent == extent
    assert blit == eikogram.PathProgram.blit(eikogram.DevicePoint(3, 4))

    bezier = eikogram.PathProgram.poly_bezier(eikogram.DevicePoint(1, 2))
    assert bezier.kind == "poly_bezier"
    assert bezier.prefix == eikogram.DevicePoint(1, 2)
    assert eikogram.PathProgram.poly_bezier().prefix is None
    assert bezier != eikogram.PathProgram.poly_bezier()


def test_path_program_circular():
    arc = arc_form()
    program = eikogram.PathProgram.circular(arc)
    assert program.kind == "circular"
    assert program.arc_form == arc
    assert repr(program) == "PathProgram(kind='circular')"
    assert program == eikogram.PathProgram.circular(arc_form())
    with pytest.raises(AttributeError):
        _ = program.extent


def test_path_draw():
    geometry = path_geometry()
    path = eikogram.PathDraw(geometry)
    assert path.geometry == geometry
    assert path.program is None
    assert repr(path) == "PathDraw(segments=4, program=False)"
    assert path == eikogram.PathDraw(geometry)
    assert path != eikogram.PathDraw(path_geometry("sequence"))

    programmed = eikogram.PathDraw(geometry, eikogram.PathProgram.polygon())
    assert programmed.geometry == geometry
    assert programmed.program == eikogram.PathProgram.polygon()
    assert repr(programmed) == "PathDraw(segments=4, program=True)"


def test_path_draw_reports_program_and_geometry():
    geometry = eikogram.PathGeometry(
        "sequence", [eikogram.Segment.move_to(0.0, 0.0), eikogram.Segment.line_to(1.0, 1.0)]
    )
    path = eikogram.PathDraw(geometry, eikogram.PathProgram.polyline())
    assert path.program is not None
    assert path.program.kind == "polyline"
    assert path.geometry.join == "sequence"
    assert [segment.kind for segment in path.geometry.segments] == ["move_to", "line_to"]


def test_image_draw_calibrated():
    raster = eikogram.Raster.png(b"image")
    image = eikogram.ImageDraw.calibrated(raster, 30.0, 20.0, 1.0, 2.0)
    assert image.kind == "calibrated"
    assert image.raster == raster
    assert (image.x, image.y, image.width, image.height) == (1.0, 2.0, 30.0, 20.0)
    assert repr(image) == "ImageDraw(kind='calibrated')"
    assert image == eikogram.ImageDraw.calibrated(raster, width=30.0, height=20.0, x=1.0, y=2.0)
    with pytest.raises(AttributeError):
        _ = image.bounds


def test_image_draw_placed():
    raster = eikogram.Raster.png(b"image")
    image = eikogram.ImageDraw.placed(raster, 1.0, 2.0, 30.0, 20.0)
    assert image.kind == "placed"
    assert (image.x, image.y, image.width, image.height) == (1.0, 2.0, 30.0, 20.0)
    assert image == eikogram.ImageDraw.placed(raster, x=1.0, y=2.0, width=30.0, height=20.0)
    with pytest.raises(AttributeError):
        _ = image.destination


def test_image_draw_body_bounds():
    raster = eikogram.Raster.png(b"image")
    image = eikogram.ImageDraw.body_bounds(raster, 1, 2.5, 30, 20)
    assert image.kind == "body_bounds"
    assert (image.x, image.y, image.width, image.height) == (1.0, 2.5, 30.0, 20.0)
    assert image == eikogram.ImageDraw.body_bounds(raster, x=1, y=2.5, width=30, height=20)
    with pytest.raises(AttributeError):
        _ = image.extent


def test_image_draw_device():
    raster = eikogram.Raster.png(b"image")
    image = eikogram.ImageDraw.device(
        raster,
        eikogram.DeviceRect(0, 0, 2, 3),
        eikogram.DevicePoint(1, 1),
        eikogram.DevicePoint(5, 6),
    )
    assert image.kind == "device"
    assert image.bounds == eikogram.DeviceRect(0, 0, 2, 3)
    assert image.destination == eikogram.DevicePoint(1, 1)
    assert image.extent == eikogram.DevicePoint(5, 6)
    assert image == eikogram.ImageDraw.device(
        raster,
        bounds=eikogram.DeviceRect(0, 0, 2, 3),
        destination=eikogram.DevicePoint(1, 1),
        extent=eikogram.DevicePoint(5, 6),
    )
    for field in ("x", "y", "width", "height"):
        with pytest.raises(AttributeError):
            getattr(image, field)


def test_draw_body_shape():
    shape = eikogram.ShapeDraw.rect(0.0, 0.0, 10.0, 20.0)
    body = eikogram.DrawBody.from_shape(shape)
    assert body.kind == "shape"
    assert body.shape == shape
    assert repr(body) == "DrawBody(kind='shape')"
    assert body == eikogram.DrawBody.from_shape(shape)
    with pytest.raises(AttributeError):
        _ = body.path


def test_draw_body_path():
    path = eikogram.PathDraw(path_geometry())
    body = eikogram.DrawBody.from_path(path)
    assert body.kind == "path"
    assert body.path == path
    with pytest.raises(AttributeError):
        _ = body.shape


def test_draw_body_text():
    text = eikogram.TextDraw(1.0, 2.0, 10.0, "Hello")
    body = eikogram.DrawBody.from_text(text)
    assert body.kind == "text"
    assert body.text == text
    with pytest.raises(AttributeError):
        _ = body.image


def test_draw_body_image():
    image = eikogram.ImageDraw.placed(eikogram.Raster.png(b"i"), 1.0, 2.0, 3.0, 4.0)
    body = eikogram.DrawBody.from_image(image)
    assert body.kind == "image"
    assert body.image == image
    with pytest.raises(AttributeError):
        _ = body.bare_rect


def test_draw_body_bare_rect():
    rect = eikogram.BareRect("0", "0", "1", "1", "#000000")
    body = eikogram.DrawBody.from_bare_rect(rect)
    assert body.kind == "bare_rect"
    assert body.bare_rect == rect
    with pytest.raises(AttributeError):
        _ = body.text


def test_draw_default():
    draw = eikogram.Draw()
    assert draw.paint == eikogram.PathPaint()
    assert draw.arrangement == eikogram.Arrangement.region_fill_first()
    assert draw.body.kind == "shape"
    assert draw.body.shape == eikogram.ShapeDraw.rect(0.0, 0.0, 0.0, 0.0)
    assert draw.origin is None
    assert draw.scale is None
    assert draw.clip_bracket is None
    assert draw.clip_join is False
    assert draw.world_transform is None
    assert draw.provenance is None
    assert draw.device_paint is None
    assert repr(draw) == "Draw(body='shape')"
    assert draw == eikogram.Draw(
        paint=eikogram.PathPaint(),
        arrangement=eikogram.Arrangement.region_fill_first(),
        body=eikogram.DrawBody.from_shape(eikogram.ShapeDraw.rect(0.0, 0.0, 0.0, 0.0)),
    )


def test_draw_full():
    paint = eikogram.PathPaint(
        fill=eikogram.Fill.solid(RED), clip=1, opacity=0.5
    )
    body = eikogram.DrawBody.from_shape(eikogram.ShapeDraw.rect(1.0, 2.0, 3.0, 4.0))
    draw = eikogram.Draw(
        paint=paint,
        arrangement=eikogram.Arrangement.deferred_path(),
        body=body,
        origin=eikogram.DevicePoint(1, 2),
        scale=2,
        clip_bracket=eikogram.DeviceRect(0, 0, 9, 9),
        clip_join=True,
        world_transform=eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 5.0, 5.0),
        provenance=eikogram.Provenance.stroke_color(RED),
        device_paint=eikogram.DevicePaint(miter_limit=4.0),
    )
    assert draw.paint == paint
    assert draw.arrangement == eikogram.Arrangement.deferred_path()
    assert draw.body == body
    assert draw.origin == eikogram.DevicePoint(1, 2)
    assert draw.scale == 2
    assert draw.clip_bracket == eikogram.DeviceRect(0, 0, 9, 9)
    assert draw.clip_join is True
    assert draw.world_transform == eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 5.0, 5.0)
    assert draw.provenance == eikogram.Provenance.stroke_color(RED)
    assert draw.device_paint == eikogram.DevicePaint(miter_limit=4.0)
    assert draw == eikogram.Draw(
        paint=paint,
        arrangement=eikogram.Arrangement.deferred_path(),
        body=body,
        origin=eikogram.DevicePoint(1, 2),
        scale=2,
        clip_bracket=eikogram.DeviceRect(0, 0, 9, 9),
        clip_join=True,
        world_transform=eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 5.0, 5.0),
        provenance=eikogram.Provenance.stroke_color(RED),
        device_paint=eikogram.DevicePaint(miter_limit=4.0),
    )
    assert draw != eikogram.Draw(paint=paint, body=body)


def test_item_unit_variants():
    for kind in ("group_close", "state_push", "state_pop", "clip_reset", "clip_from_path"):
        item = getattr(eikogram.Item, kind)()
        assert item.kind == kind
        assert repr(item) == f"Item(kind='{kind}')"
        assert item == getattr(eikogram.Item, kind)()
    with pytest.raises(AttributeError):
        _ = eikogram.Item.clip_from_path().clip


def test_item_group_open():
    transform = eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 5.0, 6.0)
    item = eikogram.Item.group_open(transform)
    assert item.kind == "group_open"
    assert item.transform == transform
    assert repr(item) == "Item(kind='group_open')"
    assert item == eikogram.Item.group_open(transform)
    assert item != eikogram.Item.group_close()


def test_item_definitions():
    clip = eikogram.ClipDef(1, eikogram.ClipShape.bounds(path_geometry()))
    item = eikogram.Item.define_clip(clip)
    assert item.kind == "define_clip"
    assert item.clip == clip

    raster = eikogram.Raster.png(b"x")
    raster_pattern = eikogram.RasterPatternDef(2, raster, 4, 5)
    item = eikogram.Item.define_raster_pattern(raster_pattern)
    assert item.kind == "define_raster_pattern"
    assert item.raster_pattern == raster_pattern

    hatch = eikogram.HatchPatternDef("h", "cross", RED)
    item = eikogram.Item.define_hatch_pattern(hatch)
    assert item.kind == "define_hatch_pattern"
    assert item.hatch_pattern == hatch


def test_item_clip_rectangle():
    rect = eikogram.DeviceRect(0, 0, 5, 5)
    item = eikogram.Item.clip_rectangle(rect)
    assert item.kind == "clip_rectangle"
    assert item.rect == rect
    assert repr(item) == "Item(kind='clip_rectangle')"
    assert item == eikogram.Item.clip_rectangle(rect)


def test_item_from_draw():
    draw = eikogram.Draw(body=eikogram.DrawBody.from_shape(eikogram.ShapeDraw.rect(0, 0, 1, 1)))
    item = eikogram.Item.from_draw(draw)
    assert item.kind == "draw"
    assert item.draw == draw
    assert repr(item) == "Item(kind='draw')"
    assert item == eikogram.Item.from_draw(draw)
    with pytest.raises(AttributeError):
        _ = item.clip


def test_drawing():
    canvas = eikogram.Canvas(100.0, 50.0, eikogram.Preamble(10.0, 5.0))
    empty = eikogram.Drawing(canvas)
    assert empty.canvas == canvas
    assert empty.items == []
    assert len(empty) == 0
    assert repr(empty) == "Drawing(canvas=Canvas(width=100.0, height=50.0), items=0)"

    draw = eikogram.Draw(
        paint=eikogram.PathPaint(fill=eikogram.Fill.solid(RED)),
        body=eikogram.DrawBody.from_shape(eikogram.ShapeDraw.rect(0.0, 0.0, 80.0, 40.0)),
    )
    items = [eikogram.Item.from_draw(draw), eikogram.Item.group_close()]
    drawing = eikogram.Drawing(canvas, items)
    assert drawing.canvas == canvas
    assert drawing.items == items
    assert len(drawing) == 2
    assert repr(drawing) == "Drawing(canvas=Canvas(width=100.0, height=50.0), items=2)"
    assert drawing == eikogram.Drawing(canvas, items)
    assert drawing != empty

    drawing.push(eikogram.Item.state_push())
    drawing.extend([eikogram.Item.state_pop(), eikogram.Item.clip_reset()])
    assert len(drawing) == 5
    assert [item.kind for item in drawing.items] == [
        "draw",
        "group_close",
        "state_push",
        "state_pop",
        "clip_reset",
    ]

    # `items` returns a fresh list: mutating the snapshot does not mutate the
    # drawing.
    snapshot = drawing.items
    snapshot.clear()
    assert len(drawing) == 5


def test_full_drawing_display_list():
    canvas = eikogram.Canvas(200.0, 100.0, eikogram.Preamble(1.0, 2.0), scale=2)
    geometry = path_geometry("sequence")
    clip = eikogram.ClipDef(1, eikogram.ClipShape.path(geometry))
    raster = eikogram.Raster.png(b"\x89PNG")
    raster_pattern = eikogram.RasterPatternDef(1, raster, 8, 8)
    hatch = eikogram.HatchPatternDef("hatch", "forward_diagonal", RED, WHITE)
    text = eikogram.TextDraw(
        10.0,
        50.0,
        12.0,
        "Hello",
        face="Helvetica",
        color=RED,
        anchor="middle",
        baseline="raised",
    )
    image = eikogram.ImageDraw.calibrated(raster, 30.0, 20.0, 5.0, 5.0)
    gradient = eikogram.Gradient.linear(
        eikogram.GradientPoint(0.0, 0.0),
        eikogram.GradientPoint(1.0, 0.0),
        [eikogram.GradientStop.opaque(0.0, RED), eikogram.GradientStop.opaque(1.0, eikogram.Color(0, 0, 255))],
    )

    items = [
        eikogram.Item.define_clip(clip),
        eikogram.Item.define_raster_pattern(raster_pattern),
        eikogram.Item.define_hatch_pattern(hatch),
        eikogram.Item.group_open(eikogram.Matrix.identity()),
        eikogram.Item.state_push(),
        eikogram.Item.clip_rectangle(eikogram.DeviceRect(0, 0, 100, 50)),
        eikogram.Item.from_draw(
            eikogram.Draw(
                paint=eikogram.PathPaint(
                    fill=eikogram.Fill.from_gradient(gradient),
                    stroke=eikogram.Stroke.solid(
                        eikogram.Color.black(), eikogram.Width.scaled(1.0), cap="butt"
                    ),
                    clip=1,
                ),
                arrangement=eikogram.Arrangement.deferred_path(),
                body=eikogram.DrawBody.from_path(
                    eikogram.PathDraw(geometry, eikogram.PathProgram.figure("stroke_fill"))
                ),
            )
        ),
        eikogram.Item.from_draw(
            eikogram.Draw(
                paint=eikogram.PathPaint(fill=eikogram.Fill.solid(RED)),
                body=eikogram.DrawBody.from_text(text),
            )
        ),
        eikogram.Item.from_draw(
            eikogram.Draw(
                paint=eikogram.PathPaint(fill=eikogram.Fill(eikogram.FillStyle.hatch_ref("hatch"))),
                body=eikogram.DrawBody.from_image(image),
            )
        ),
        eikogram.Item.from_draw(
            eikogram.Draw(
                paint=eikogram.PathPaint(fill=eikogram.Fill(eikogram.FillStyle.pattern_ref("1"))),
                body=eikogram.DrawBody.from_bare_rect(
                    eikogram.BareRect("0", "0", "10", "10", "#ff0000")
                ),
            )
        ),
        eikogram.Item.clip_from_path(),
        eikogram.Item.state_pop(),
        eikogram.Item.group_close(),
        eikogram.Item.clip_reset(),
    ]
    drawing = eikogram.Drawing(canvas, items)
    assert len(drawing) == len(items)
    assert [item.kind for item in drawing.items] == [
        "define_clip",
        "define_raster_pattern",
        "define_hatch_pattern",
        "group_open",
        "state_push",
        "clip_rectangle",
        "draw",
        "draw",
        "draw",
        "draw",
        "clip_from_path",
        "state_pop",
        "group_close",
        "clip_reset",
    ]
    assert drawing.items == items
    assert drawing.canvas.scale == 2
    assert drawing.items[6].draw.body.path.program.paint == "stroke_fill"
    assert drawing.items[6].draw.paint.fill.gradient == gradient
    assert drawing.items[7].draw.body.text.content == "Hello"
    assert drawing.items[8].draw.body.image.kind == "calibrated"
    assert drawing.items[9].draw.body.bare_rect.fill == "#ff0000"
