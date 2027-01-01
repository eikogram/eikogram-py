# eikogram (Python)

Python bindings for the **Eikogram Drawing Model (EKM)** — the format-neutral
vector drawing super-model: one internal model for *drawing* semantics, of
which file formats are encodings. Built with
[PyO3](https://github.com/PyO3/pyo3) + [maturin](https://github.com/PyO3/maturin).

The model lives in [`eikogram/eikogram-rs`](https://github.com/eikogram/eikogram-rs)
(crate `eikogram`, published on crates.io) and lands here as a Cargo
dependency (`0.1.7`, with the `gradients` feature); this repository owns only
the Python surface and the packaging. The sibling Python bindings
([`eikogram-ps-py`](https://github.com/eikogram/eikogram-ps-py),
[`eikogram-cgm-py`](https://github.com/eikogram/eikogram-cgm-py),
[`eikogram-pdf-python`](https://github.com/eikogram/eikogram-pdf-python))
project their formats to and from the same model and use the same vocabulary.

## Install

```sh
pip install eikogram
```

## Usage

### Colour, fill, stroke and paint

```python
import eikogram

red = eikogram.Color(255, 0, 0)
fill = eikogram.Fill.solid(red)                 # Fill.kind == "solid"
stroke = eikogram.Stroke.solid(
    eikogram.Color.black(),
    eikogram.Width.scaled(2.0),
    dash=[4.0, 2.0],
    cap="round",
    join="miter",
    miter_limit=10.0,
)
paint = eikogram.PathPaint(fill=fill, stroke=stroke, clip=None)
assert paint.fill.color == red
assert paint.stroke.width == eikogram.Width.scaled(2.0)
assert paint.stroke.join == "miter"
assert paint.stroke.miter_limit == 10.0
```

### Gradients

```python
import eikogram

gradient = eikogram.Gradient.linear(
    eikogram.GradientPoint(0.0, 0.0),
    eikogram.GradientPoint(1.0, 0.0),
    [
        eikogram.GradientStop.opaque(0.0, eikogram.Color(255, 0, 0)),
        eikogram.GradientStop(1.0, eikogram.Color(0, 0, 255), 0.5),
    ],
)
assert gradient.kind == "linear"
assert gradient.units == "object_bounding_box"
assert gradient.spread == "pad"
assert gradient.end == eikogram.GradientPoint(1.0, 0.0)
assert [stop.alpha for stop in gradient.stops] == [1.0, 0.5]

fill = eikogram.Fill.from_gradient(gradient)
assert fill.kind == "gradient"
assert fill.gradient == gradient
assert fill.opacity == 1.0
assert fill.with_opacity(0.5).opacity == 0.5

radial = eikogram.Gradient.radial(
    eikogram.GradientPoint(0.5, 0.5),
    0.5,
    [eikogram.GradientStop.opaque(0.0, eikogram.Color(255, 0, 0))],
    focal=eikogram.GradientPoint(0.25, 0.25),
    focal_radius=0.1,
    units="user_space_on_use",
    spread="reflect",
)
assert radial.kind == "radial"
assert radial.focal == eikogram.GradientPoint(0.25, 0.25)
assert radial.units == "user_space_on_use"
```

### Shapes, paths and geometry

```python
import eikogram

rect = eikogram.ShapeDraw.rect(10.0, 20.0, 100.0, 50.0)
assert rect.kind == "rect"
assert (rect.x, rect.y, rect.width, rect.height) == (10.0, 20.0, 100.0, 50.0)
ellipse = eikogram.ShapeDraw.ellipse(5.0, 5.0, 4.0, 3.0)
assert (ellipse.cx, ellipse.cy, ellipse.rx, ellipse.ry) == (5.0, 5.0, 4.0, 3.0)

geometry = eikogram.PathGeometry(
    "tuple",
    [
        eikogram.Segment.move_to(0.0, 0.0),
        eikogram.Segment.cubic_to(10.0, 0.0, 20.0, 10.0, 20.0, 20.0),
        eikogram.Segment.close(),
    ],
)
assert geometry.join == "tuple"
assert [segment.kind for segment in geometry.segments] == [
    "move_to",
    "cubic_to",
    "close",
]
geometry.push(eikogram.Segment.line_to(0.0, 10.0))
assert len(geometry.segments) == 4

path = eikogram.PathDraw(geometry, eikogram.PathProgram.polygon())
assert path.program.kind == "polygon"
assert path.geometry == geometry

matrix = eikogram.Matrix.identity()
assert matrix == eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
```

### Building a drawing

```python
import eikogram

drawing = eikogram.Drawing(
    eikogram.Canvas(100.0, 50.0, eikogram.Preamble(10.0, 5.0)),
    [
        eikogram.Item.from_draw(
            eikogram.Draw(
                paint=eikogram.PathPaint(
                    fill=eikogram.Fill.solid(eikogram.Color(255, 0, 0))
                ),
                arrangement=eikogram.Arrangement.deferred_path(),
                body=eikogram.DrawBody.from_shape(
                    eikogram.ShapeDraw.rect(0.0, 0.0, 80.0, 40.0)
                ),
            )
        ),
        eikogram.Item.group_open(eikogram.Matrix.identity()),
        eikogram.Item.group_close(),
    ],
)

assert drawing.canvas.width == 100.0
assert drawing.canvas.preamble == eikogram.Preamble(10.0, 5.0)
assert len(drawing) == 3
assert [item.kind for item in drawing.items] == ["draw", "group_open", "group_close"]
item = drawing.items[0]
assert item.kind == "draw"
assert item.draw.body.shape.kind == "rect"
assert item.draw.body.shape.width == 80.0
assert item.draw.paint.fill.color == eikogram.Color(255, 0, 0)
assert item.draw.arrangement.kind == "deferred_path"

# Drawings are mutable: append display-list items in place.
drawing.push(eikogram.Item.state_push())
drawing.extend([eikogram.Item.state_pop(), eikogram.Item.clip_reset()])
assert len(drawing) == 6
```

### Text, images, clips and patterns

```python
import eikogram

text = eikogram.TextDraw(
    10.0,
    50.0,
    12.0,
    "Hello",
    face="Helvetica",
    color=eikogram.Color.black(),
    anchor="middle",
    baseline="raised",
)
assert text.content == "Hello"
assert text.anchor == "middle"

raster = eikogram.Raster.png(b"\x89PNG\r\n\x1a\n")
assert raster.format == "png"
image = eikogram.ImageDraw.calibrated(raster, 30.0, 20.0, 5.0, 5.0)
assert image.kind == "calibrated"
assert (image.x, image.y, image.width, image.height) == (5.0, 5.0, 30.0, 20.0)

clip = eikogram.ClipDef(1, eikogram.ClipShape.bounds(eikogram.PathGeometry()))
draw = eikogram.Draw(
    paint=eikogram.PathPaint(
        fill=eikogram.Fill.solid(eikogram.Color(255, 0, 0)), clip=1
    ),
    body=eikogram.DrawBody.from_text(text),
)
items = [
    eikogram.Item.define_clip(clip),
    eikogram.Item.define_raster_pattern(eikogram.RasterPatternDef(1, raster, 8, 8)),
    eikogram.Item.define_hatch_pattern(
        eikogram.HatchPatternDef(
            "hatch", "cross", eikogram.Color.black(), eikogram.Color.white()
        )
    ),
    eikogram.Item.clip_rectangle(eikogram.DeviceRect(0, 0, 100, 50)),
    eikogram.Item.from_draw(draw),
    eikogram.Item.clip_from_path(),
]
secondary = eikogram.Drawing(eikogram.Canvas(100.0, 50.0), items)
assert [item.kind for item in secondary.items] == [
    "define_clip",
    "define_raster_pattern",
    "define_hatch_pattern",
    "clip_rectangle",
    "draw",
    "clip_from_path",
]
assert secondary.items[4].draw.body.text.content == "Hello"
```

### Loss reports

```python
import eikogram

report = eikogram.LossReport.faithful()
assert report.is_faithful is True
assert len(report) == 0
assert str(report) == "faithful projection"

report.push("unsupported-element", "filter dropped")
report.merge(eikogram.LossReport.loss("clip", "clip approximated"))
assert report.is_faithful is False
assert [entry.code for entry in report.entries] == ["unsupported-element", "clip"]
assert str(report) == (
    "unsupported-element: filter dropped; clip: clip approximated"
)

try:
    report.raise_for_loss()
except eikogram.LossError as exc:
    assert exc.loss == report        # the LossError carries the report
    assert isinstance(exc, ValueError)
```

### Errors

Every invalid argument raises `eikogram.EikogramError` (a subclass of
`ValueError`):

```python
import eikogram

try:
    eikogram.Stroke.solid(
        eikogram.Color.black(), eikogram.Width.scaled(1.0), join="miter"
    )
except eikogram.EikogramError as exc:   # also a ValueError
    assert "miter_limit" in str(exc)
```

## Python API

The Rust model's structs are Python classes with keyword-friendly
constructors, read-only attributes, value equality (`==`) and a stable
`repr`. Data-carrying enums are classes with one factory method per variant
and a snake-case `kind` discriminator; reading a field the current variant
does not carry raises `AttributeError`.

### Module

| Member | Description |
|---|---|
| `__version__` | The package version (`"0.1.0"`), from `Cargo.toml` |
| `EikogramError` | Base class for eikogram errors (subclass of `ValueError`) |
| `LossError` | A lossy projection (subclass of `EikogramError`); `.loss` holds the `LossReport` |

### Drawing

| Member | Description |
|---|---|
| `Drawing(canvas, items=None)` | Canvas plus ordered display list; `.canvas`, `.items` (fresh list), `.push(item)`, `.extend(items)`, `len(drawing)` |
| `Canvas(width, height, preamble=None, degenerate_y_repair=False, alias_namespace=False, scale=1)` | Canvas dimensions in output units, preamble anchor (default `Preamble(0.0, 0.0)`), repair/alias flags, device scale (default `1`) |
| `Preamble(tx=0.0, ty=0.0)` | The preamble translate applied to all content |
| `Item` | Factory methods below; `.kind`, and `.transform` / `.clip` / `.raster_pattern` / `.hatch_pattern` / `.rect` / `.draw` |
| `Draw(paint=None, arrangement=None, body=None, origin=None, scale=None, clip_bracket=None, clip_join=False, world_transform=None, provenance=None, device_paint=None)` | A drawn run; defaults equal `Draw::default()` (empty paint, `region_fill_first`, zero-size `rect` shape) |
| `DrawBody` | `.from_shape(shape)`, `.from_path(path)`, `.from_text(text)`, `.from_image(image)`, `.from_bare_rect(rect)`; `.kind`, `.shape`, `.path`, `.text`, `.image`, `.bare_rect` |
| `ShapeDraw` | `.rect(x, y, width, height)`, `.rounded_rect(x, y, width, height, rx, ry)`, `.ellipse(cx, cy, rx, ry)`; `.kind`, and `.x`/`.y`/`.width`/`.height`/`.rx`/`.ry`/`.cx`/`.cy` |
| `PathDraw(geometry, program=None)` | Path geometry plus the optional resolved `.program` |
| `PathGeometry(join="tuple", segments=None)` | `.join` (`"tuple"` / `"sequence"`), `.segments`, `.push(segment)` |
| `Segment` | `.move_to(x, y)`, `.line_to(x, y)`, `.cubic_to(x1, y1, x2, y2, x, y)`, `.arc_to(rx, ry, rotation, large, sweep, x, y)`, `.close()`; `.kind`, and `.x`/`.y`/`.x1`/`.y1`/`.x2`/`.y2`/`.rx`/`.ry`/`.rotation`/`.large`/`.sweep` |
| `PathProgram` | `.polygon()`, `.polyline()`, `.curves_per_contour()`, `.line_from_current()`, `.curve_from_current()`, `.multi_contour(closed)`, `.figure(paint, pending=False, closed_regions=False)`, `.segments()`, `.blit(extent)`, `.poly_bezier(prefix=None)`, `.circular(arc_form)`; `.kind`, and `.closed`/`.paint`/`.pending`/`.closed_regions`/`.extent`/`.prefix`/`.arc_form` |
| `ArcForm(kind, clockwise, prefix, finish, arc_box, start, end)` | Native circular arc (`kind`: `"arc"`, `"chord"` or `"pie"`) |
| `ImageDraw` | `.calibrated(raster, width, height, x, y)`, `.placed(raster, x, y, width, height)`, `.body_bounds(raster, x, y, width, height)`, `.device(raster, bounds, destination, extent)`; `.kind`, `.raster`, and `.x`/`.y`/`.width`/`.height`/`.bounds`/`.destination`/`.extent` |
| `ClipDef(id, shape)` | `.id`, `.shape`, and the flattened `.kind` (`"bounds"` / `"path"`) and `.geometry` |
| `ClipShape` | `.bounds(geometry)`, `.path(geometry)`; `.kind`, `.geometry` |
| `RasterPatternDef(id, raster, width, height)` | `.id`, `.raster`, `.width`, `.height` |
| `HatchPatternDef(id, style, foreground, background=None)` | `.id`, `.style` (`"horizontal"`, `"vertical"`, `"forward_diagonal"`, `"back_diagonal"`, `"cross"`, `"diagonal_cross"`), `.foreground`, `.background` |
| `BareRect(x, y, width, height, fill)` | Provenance rectangle: attribute values in carried textual form |
| `Provenance` | `.rect_text(rect)`, `.stroke_color(color)`, `.jpeg()`; `.kind`, and `.rect`/`.color` |
| `DevicePoint(x, y)`, `DeviceRect(left, top, right, bottom)` | Device-space point and rectangle |
| `Matrix(m11, m12, m21, m22, dx, dy)` | 2D affine matrix; `.identity()` |

`Item` factories: `Item.group_open(transform)`, `Item.group_close()`,
`Item.state_push()`, `Item.state_pop()`, `Item.define_clip(clip)`,
`Item.define_raster_pattern(pattern)`,
`Item.define_hatch_pattern(pattern)`, `Item.clip_rectangle(rect)`,
`Item.clip_reset()`, `Item.clip_from_path()`, `Item.from_draw(draw)` (the
Rust `Item::Draw`).

### Paint

| Member | Description |
|---|---|
| `Color(red, green, blue)` | Opaque sRGB colour (channels 0-255); `.black()`, `.white()`, `.red`, `.green`, `.blue` |
| `Fill(style, opacity=1.0)` | `.none()`, `.solid(color)`, `.from_gradient(gradient)` (the Rust `Fill::gradient`), `.with_opacity(opacity)`; `.style` (`FillStyle`), `.kind`, `.color`, `.id`, `.gradient`, `.opacity` |
| `FillStyle` | `.none()`, `.solid(color)`, `.pattern_ref(id)`, `.hatch_ref(id)`, `.from_gradient(gradient)` (the Rust `FillStyle::Gradient`); `.kind` (`"none"`, `"solid"`, `"pattern"`, `"hatch"`, `"gradient"`), `.color`, `.id`, `.gradient` |
| `Stroke` | `.solid(color, width, dash=None, cap=None, join=None, miter_limit=None, opacity=1.0)`, `.none_with_zero_width()`, `.from_fill(color)`; `.kind` (`"solid"`, `"none_with_zero_width"`, `"from_fill"`), `.color`, `.width`, `.dash`, `.cap`, `.join`, `.miter_limit`, `.opacity` |
| `Width` | `.one_pixel()`, `.one_legacy()`, `.scaled(value)`, `.count(value)`, `.zero()`; `.kind`, `.value` |
| `PathPaint(fill=None, stroke=None, clip=None, stroke_from_fill=False, opacity=1.0)` | The paint of a drawn shape; defaults equal `PathPaint::default()` |
| `Arrangement` | `.region_stroke_first()`, `.region_fill_first()`, `.contour_open(leading_fill_space=False)`, `.deferred_path()`, `.form_closed()`, `.attr_map()`, `.solid_rect_fill()`, `.bare_shape()`; `.kind`, `.leading_fill_space` |
| `Gradient` | `.linear(start, end, stops, units="object_bounding_box", spread="pad", transform=None)`, `.radial(center, radius, stops, focal=None, focal_radius=None, units="object_bounding_box", spread="pad", transform=None)`; `.kind`, `.start`, `.end`, `.center`, `.radius`, `.focal`, `.focal_radius`, `.units`, `.spread`, `.transform`, `.stops` |
| `GradientPoint(x, y)` | A gradient coordinate-space point |
| `GradientStop(offset, color, alpha=1.0)` | A colour stop; `.opaque(offset, color)`; `.offset`, `.color`, `.alpha` |
| `DevicePen(style, width, color)` | Resolved device pen |
| `DeviceBrush` | `.solid(style, color)`, `.pattern(id)`; `.kind`, `.style`, `.color`, `.id` |
| `DevicePaint(pen=None, brush=None, miter_limit=None)` | Resolved device paint; `.pen`, `.brush`, `.miter_limit` |

### Text

| Member | Description |
|---|---|
| `TextDraw(x, y, font_height, content, face=None, color=None, rotation=None, italic=False, underline=False, strikeout=False, weight=0, anchor="start", baseline="at_y", native=None, font_continuation=False, device_run=None)` | A text run; `anchor` is `"start"`/`"middle"`/`"end"`, `baseline` is `"at_y"`/`"raised"`, `color` defaults to black |
| `TextNative(escapement, height=None, y=None)` | Recovered native font facts of a rotated run |
| `TextRun(bounds, reference, font, align)` | Resolved device facts (`.bounds`, `.reference`, `.font` bytes, `.align`) |

### Raster and loss reports

| Member | Description |
|---|---|
| `Raster(format, payload, zero_padded=False)` | Embedded image payload; `.png(payload)`, `.jpeg(payload, zero_padded=False)`; `.format`, `.zero_padded`, `.payload` |
| `LossEntry(code, detail)` | One recorded loss; `.code`, `.detail`, `str(entry)` is `"code: detail"` |
| `LossReport(entries=None)` | The projection report: `.faithful()`, `.loss(code, detail)`, `.entries`, `.is_faithful`, `.push(code, detail)`, `.merge(other)`, `.raise_for_loss()`, `len(report)`, iteration, `str(report)` |

`LossReport.raise_for_loss()` raises `LossError` (carrying the report in
`.loss`) when the report is not faithful and returns `None` when it is —
the "faithful or loud" projection contract.

### Kind strings and value semantics

The Rust model's unit-only enums surface as snake-case `kind` strings (the
same vocabulary as the sibling Python bindings): `coord_join` (`"tuple"`,
`"sequence"`), hatch style, line cap, line join, text anchor, baseline mode,
figure paint, arc kind, gradient units, gradient spread and raster format.
The Rust `Dash` newtype is a plain `list[float]`.

Data-carrying enums whose payload is flattened into their owner class
(matching `eikogram-ps-py`) are:

* `ShapeKind` → `ShapeDraw` (`kind` + geometry fields)
* `ImageArrangement` → `ImageDraw` (`kind` + placement fields)
* `ArcKind` → `ArcForm.kind`
* `FigurePaint` → `PathProgram.paint`
* `RasterFormat` → `Raster.format` / `Raster.zero_padded`
* `GradientKind` → `Gradient` (`kind` + geometry fields)

`FillStyle`, `ClipShape`, `Gradient`, `PathProgram`, `Provenance`,
`DrawBody`, `Item`, `Segment`, `Stroke`, `Width`, `Arrangement`,
`DeviceBrush` and `Fill` are exposed as their own classes.

All value classes compare by value (`==`) and have a deterministic `repr`.
`Drawing`, `PathGeometry` and `LossReport` are mutable (mirroring the Rust
`Vec`/push/merge operations); the other classes are immutable.

## Coverage and limitations

Wrapped — the complete `eikogram` 0.1.7 Drawing Model vocabulary with the
`gradients` feature enabled:

* `Drawing`, `Canvas`, `Preamble`, `Item` (all eleven variants), `Draw`,
  `DrawBody` (all five variants), `ShapeDraw`, `PathDraw`, `PathGeometry`,
  `Segment`, `PathProgram` (all eleven variants), `ArcForm`, `ImageDraw`
  (all four placement families), `ClipDef`, `ClipShape`, `Raster`,
  `RasterPatternDef`, `HatchPatternDef`, `BareRect`, `Provenance`,
  `DevicePoint`, `DeviceRect`, `Matrix`;
* `Color`, `Fill`, `FillStyle`, `Stroke`, `Width`, `PathPaint`, `Arrangement`,
  `Gradient`, `GradientPoint`, `GradientStop`, `DevicePen`, `DeviceBrush`,
  `DevicePaint`;
* `TextDraw`, `TextNative`, `TextRun`;
* `LossEntry`, `LossReport`, `LossError`.

Not wrapped (deliberately):

* The optional `raster` feature lane (`rasterize`, `RasterOptions`, the
  `eikopixel` projection), the `tracing` feature lane (`trace`,
  `TracingOptions`, `FromSurface`) and the `diagnostics` feature (the
  diagnostics-v1 `Report` model): they pull in codec (PNG/JPEG, font
  shaping) or Serde dependencies, so this binding enables only the
  zero-dependency `gradients` feature.
* The Rust projection traits `ToDrawing` / `FromDrawing`: traits have no
  Python counterpart, and the format models that implement them live in
  their own bindings (`eikogram-ps-py`, `eikogram-cgm-py`,
  `eikogram-pdf-python`, …). This package is the pure data model — it does
  not parse, serialize, render or trace.

Practical notes:

* `PathGeometry()` defaults `join` to `"tuple"`; the Rust
  `PathGeometry::new(join)` requires it.
* `TextDraw` takes `content` as its fourth positional argument; all other
  arguments after `font_height` are optional.
* Constructors that mirror a Rust `Default` (`Draw()`, `PathPaint()`) take
  the Rust default values; `Canvas.preamble` defaults to `Preamble(0.0, 0.0)`.
* `ImageDraw.x`, `.y`, `.width`, `.height` return `float` for all families
  (the `body_bounds` integer fields are widened to `float`, as in
  `eikogram-ps-py`).
* `Raster(format, payload)`: `format` is `"png"` or `"jpeg"`;
  `zero_padded=True` with `"png"` raises `EikogramError`.

## Typing

The package ships PEP 561 type information (`python/eikogram/py.typed` and
`__init__.pyi`), so mypy and pyright see the full API, including `Literal`
types for the kind strings.

```sh
mypy --strict your_script.py
```

## Development

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install maturin pytest mypy
maturin develop            # builds the extension into the venv
python -m pytest -q
mypy --strict tests/typecheck_usage.py   # checks the shipped stub

cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Layout: the Rust extension crate is `src/lib.rs` with one module per model
area (`geometry.rs`, `paint.rs`, `drawing.rs`, `text.rs`, `raster.rs`,
`projection.rs`); `python/eikogram/` holds the package `__init__.py`, the
type stub `__init__.pyi` and the `py.typed` marker (maturin's mixed source
layout, `python-source = "python"`), and the compiled extension is placed
inside the package at build time.

`eikogram` is a crates.io dependency in `Cargo.toml`
(`eikogram = { version = "0.1.7", features = ["gradients"] }`). To pick up a
newer model release, bump the version there (and refresh `Cargo.lock`).

## License

BSD-2-Clause. Same as the engine.
