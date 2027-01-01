"""Typed usage sample for the eikogram stubs; checked with mypy --strict in CI.

Not collected by pytest (the file name does not match the test pattern).
"""

import eikogram

color: eikogram.Color = eikogram.Color(255, 0, 0)
black: eikogram.Color = eikogram.Color.black()
white: eikogram.Color = eikogram.Color.white()
red: int = color.red
green: int = color.green
blue: int = color.blue

identity: eikogram.Matrix = eikogram.Matrix.identity()
matrix: eikogram.Matrix = eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 10.0, 20.0)
m11: float = matrix.m11

move: eikogram.Segment = eikogram.Segment.move_to(0.0, 0.0)
line: eikogram.Segment = eikogram.Segment.line_to(10.0, 10.0)
cubic: eikogram.Segment = eikogram.Segment.cubic_to(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
arc: eikogram.Segment = eikogram.Segment.arc_to(1.0, 2.0, 0.0, False, True, 5.0, 6.0)
close: eikogram.Segment = eikogram.Segment.close()
segment_kind: str = move.kind
segment_x: float = move.x
segment_y: float = move.y

geometry: eikogram.PathGeometry = eikogram.PathGeometry(
    "tuple", [move, line, cubic, arc, close]
)
geometry_push: eikogram.PathGeometry = eikogram.PathGeometry()
geometry_push.push(move)
join: str = geometry.join
segments: list[eikogram.Segment] = geometry.segments

gradient_point: eikogram.GradientPoint = eikogram.GradientPoint(0.0, 0.0)
gradient_point_x: float = gradient_point.x
stop: eikogram.GradientStop = eikogram.GradientStop(0.0, color, 1.0)
opaque_stop: eikogram.GradientStop = eikogram.GradientStop.opaque(1.0, black)
gradient: eikogram.Gradient = eikogram.Gradient.linear(
    gradient_point, eikogram.GradientPoint(1.0, 0.0), [stop, opaque_stop]
)
radial: eikogram.Gradient = eikogram.Gradient.radial(
    eikogram.GradientPoint(0.5, 0.5),
    0.5,
    [stop],
    focal=eikogram.GradientPoint(0.25, 0.25),
    focal_radius=0.1,
    units="user_space_on_use",
    spread="reflect",
    transform=identity,
)
gradient_kind: str = gradient.kind
gradient_start: eikogram.GradientPoint = gradient.start
gradient_units: str = gradient.units
gradient_spread: str = gradient.spread
gradient_transform: eikogram.Matrix | None = radial.transform
gradient_stops: list[eikogram.GradientStop] = gradient.stops

fill_style: eikogram.FillStyle = eikogram.FillStyle.solid(color)
fill_style_kind: str = fill_style.kind
fill_style_color: eikogram.Color = eikogram.FillStyle.solid(color).color
fill_style_id: str = eikogram.FillStyle.pattern_ref("p").id
fill_style_gradient: eikogram.Gradient = eikogram.FillStyle.from_gradient(gradient).gradient

fill: eikogram.Fill = eikogram.Fill.solid(color)
fill_none: eikogram.Fill = eikogram.Fill.none()
fill_gradient: eikogram.Fill = eikogram.Fill.from_gradient(gradient)
fill_opacity: float = fill.with_opacity(0.5).opacity
fill_kind: str = fill.kind
fill_style_obj: eikogram.FillStyle = fill.style
fill_color: eikogram.Color = fill.color

width: eikogram.Width = eikogram.Width.scaled(2.0)
width_count: eikogram.Width = eikogram.Width.count(3)
width_kind: str = width.kind
width_value: float | int = width.value

stroke: eikogram.Stroke = eikogram.Stroke.solid(
    color,
    width,
    dash=[4.0, 2.0],
    cap="round",
    join="miter",
    miter_limit=10.0,
    opacity=1.0,
)
stroke_zero: eikogram.Stroke = eikogram.Stroke.none_with_zero_width()
stroke_from_fill: eikogram.Stroke = eikogram.Stroke.from_fill(color)
stroke_kind: str = stroke.kind
stroke_color: eikogram.Color = stroke.color
stroke_width: eikogram.Width = stroke.width
stroke_dash: list[float] | None = stroke.dash
stroke_cap: str | None = stroke.cap
stroke_join: str | None = stroke.join
stroke_miter_limit: float | None = stroke.miter_limit
stroke_opacity: float = stroke.opacity

paint: eikogram.PathPaint = eikogram.PathPaint(
    fill=fill, stroke=stroke, clip=1, stroke_from_fill=False, opacity=1.0
)
paint_fill: eikogram.Fill | None = paint.fill
paint_stroke: eikogram.Stroke | None = paint.stroke
paint_clip: int | None = paint.clip
paint_stroke_from_fill: bool = paint.stroke_from_fill
paint_opacity: float = paint.opacity

arrangement: eikogram.Arrangement = eikogram.Arrangement.deferred_path()
arrangement_kind: str = arrangement.kind
contour: eikogram.Arrangement = eikogram.Arrangement.contour_open(True)
contour_flag: bool = contour.leading_fill_space
region: eikogram.Arrangement = eikogram.Arrangement.region_fill_first()

device_rect: eikogram.DeviceRect = eikogram.DeviceRect(0, 0, 10, 10)
device_point: eikogram.DevicePoint = eikogram.DevicePoint(1, 2)
device_pen: eikogram.DevicePen = eikogram.DevicePen(1, device_point, color)
device_brush: eikogram.DeviceBrush = eikogram.DeviceBrush.solid(0, color)
device_brush_pattern: eikogram.DeviceBrush = eikogram.DeviceBrush.pattern("p")
device_paint: eikogram.DevicePaint = eikogram.DevicePaint(
    pen=device_pen, brush=device_brush, miter_limit=4.0
)
device_pen_get: eikogram.DevicePen | None = device_paint.pen
device_brush_get: eikogram.DeviceBrush | None = device_paint.brush

canvas: eikogram.Canvas = eikogram.Canvas(
    100.0,
    50.0,
    eikogram.Preamble(10.0, 5.0),
    degenerate_y_repair=False,
    alias_namespace=False,
    scale=1,
)
canvas_width: float = canvas.width
canvas_height: float = canvas.height
canvas_preamble: eikogram.Preamble = canvas.preamble
canvas_scale: int = canvas.scale

clip_shape: eikogram.ClipShape = eikogram.ClipShape.bounds(geometry)
clip_def: eikogram.ClipDef = eikogram.ClipDef(1, clip_shape)
clip_id: int = clip_def.id
clip_geometry: eikogram.PathGeometry = clip_def.geometry

raster: eikogram.Raster = eikogram.Raster.png(b"\x89PNG")
raster_jpeg: eikogram.Raster = eikogram.Raster.jpeg(b"\xff\xd8", zero_padded=True)
raster_format: str = raster.format
raster_payload: bytes = raster.payload
raster_pattern: eikogram.RasterPatternDef = eikogram.RasterPatternDef(1, raster, 8, 8)
hatch_pattern: eikogram.HatchPatternDef = eikogram.HatchPatternDef(
    "hatch", "cross", color, white
)
hatch_style: str = hatch_pattern.style

bare_rect: eikogram.BareRect = eikogram.BareRect("0", "0", "10", "10", "#ff0000")
provenance: eikogram.Provenance = eikogram.Provenance.rect_text(bare_rect)
provenance_kind: str = provenance.kind

shape: eikogram.ShapeDraw = eikogram.ShapeDraw.rect(0.0, 0.0, 10.0, 10.0)
shape_rounded: eikogram.ShapeDraw = eikogram.ShapeDraw.rounded_rect(
    0.0, 0.0, 10.0, 10.0, 2.0, 2.0
)
shape_ellipse: eikogram.ShapeDraw = eikogram.ShapeDraw.ellipse(5.0, 5.0, 4.0, 3.0)
shape_kind: str = shape.kind
shape_x: float = shape.x

arc_form: eikogram.ArcForm = eikogram.ArcForm(
    "pie", True, device_point, device_point, device_rect, device_point, device_point
)
arc_kind: str = arc_form.kind

program: eikogram.PathProgram = eikogram.PathProgram.polygon()
program_figure: eikogram.PathProgram = eikogram.PathProgram.figure(
    "stroke_fill", pending=True, closed_regions=True
)
program_kind: str = program.kind
program_paint: str = program_figure.paint
program_extent: eikogram.DevicePoint = eikogram.PathProgram.blit(device_point).extent
program_arc: eikogram.ArcForm = eikogram.PathProgram.circular(arc_form).arc_form

path_draw: eikogram.PathDraw = eikogram.PathDraw(geometry, program)
path_geometry: eikogram.PathGeometry = path_draw.geometry
path_program: eikogram.PathProgram | None = path_draw.program

image: eikogram.ImageDraw = eikogram.ImageDraw.calibrated(raster, 30.0, 20.0, 1.0, 2.0)
image_placed: eikogram.ImageDraw = eikogram.ImageDraw.placed(raster, 1.0, 2.0, 30.0, 20.0)
image_bounds: eikogram.ImageDraw = eikogram.ImageDraw.body_bounds(raster, 1, 2.5, 30, 20)
image_device: eikogram.ImageDraw = eikogram.ImageDraw.device(
    raster, device_rect, device_point, device_point
)
image_kind: str = image.kind
image_x: float = image.x
image_raster: eikogram.Raster = image.raster

text_native: eikogram.TextNative = eikogram.TextNative(900, 12.0, 4.5)
text_run: eikogram.TextRun = eikogram.TextRun(device_rect, device_point, b"font", 1)
text: eikogram.TextDraw = eikogram.TextDraw(
    10.0,
    50.0,
    12.0,
    "Hello",
    face="Helvetica",
    color=color,
    rotation=90,
    italic=True,
    underline=True,
    strikeout=True,
    weight=700,
    anchor="middle",
    baseline="raised",
    native=text_native,
    font_continuation=True,
    device_run=text_run,
)
text_content: str = text.content
text_anchor: str = text.anchor
text_baseline: str = text.baseline
text_color: eikogram.Color = text.color

body: eikogram.DrawBody = eikogram.DrawBody.from_shape(shape)
body_path: eikogram.DrawBody = eikogram.DrawBody.from_path(path_draw)
body_text: eikogram.DrawBody = eikogram.DrawBody.from_text(text)
body_image: eikogram.DrawBody = eikogram.DrawBody.from_image(image)
body_bare: eikogram.DrawBody = eikogram.DrawBody.from_bare_rect(bare_rect)
body_kind: str = body.kind
body_shape: eikogram.ShapeDraw = body.shape

draw: eikogram.Draw = eikogram.Draw(
    paint=paint,
    arrangement=arrangement,
    body=body,
    origin=device_point,
    scale=2,
    clip_bracket=device_rect,
    clip_join=False,
    world_transform=matrix,
    provenance=provenance,
    device_paint=device_paint,
)
draw_paint: eikogram.PathPaint = draw.paint
draw_arrangement: eikogram.Arrangement = draw.arrangement
draw_body: eikogram.DrawBody = draw.body
draw_origin: eikogram.DevicePoint | None = draw.origin
draw_scale: int | None = draw.scale

item: eikogram.Item = eikogram.Item.from_draw(draw)
item_group: eikogram.Item = eikogram.Item.group_open(identity)
item_clip: eikogram.Item = eikogram.Item.define_clip(clip_def)
item_rect: eikogram.Item = eikogram.Item.clip_rectangle(device_rect)
item_kind: str = item.kind
item_draw: eikogram.Draw = item.draw
item_transform: eikogram.Matrix = item_group.transform

drawing: eikogram.Drawing = eikogram.Drawing(canvas, [item])
drawing.push(eikogram.Item.group_close())
drawing.extend([item_group, item_clip, item_rect])
drawing_canvas: eikogram.Canvas = drawing.canvas
drawing_items: list[eikogram.Item] = drawing.items
drawing_len: int = len(drawing)

entry: eikogram.LossEntry = eikogram.LossEntry("clip", "clip approximated")
report: eikogram.LossReport = eikogram.LossReport.loss("clip", "clip approximated")
report_none: eikogram.LossReport = eikogram.LossReport.faithful()
report_empty: eikogram.LossReport = eikogram.LossReport()
report_entries: list[eikogram.LossEntry] = report.entries
report_faithful: bool = report.is_faithful
report.push("font", "font substituted")
report.merge(report_none)
report_len: int = len(report)
report_entries_iter: list[eikogram.LossEntry] = list(report)
report_text: str = str(report)

try:
    report.raise_for_loss()
except eikogram.LossError as exc:
    loss: eikogram.LossReport = exc.loss
    assert loss.is_faithful is False
