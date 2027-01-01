"""Type stubs for the ``eikogram`` extension module.

The Eikogram Drawing Model (EKM): the format-neutral vector drawing
super-model. One internal model for *drawing* semantics, of which file
formats are encodings.

Exported names are also available as attributes of ``eikogram``.
"""

from typing import Iterator, Literal, Sequence

__version__: str
__all__: list[str]

CoordJoinName = Literal["tuple", "sequence"]
"""How coordinate pairs join in the linear form of authored geometry."""

SegmentKind = Literal["move_to", "line_to", "cubic_to", "arc_to", "close"]
"""The kind of a path segment."""

HatchStyleName = Literal[
    "horizontal",
    "vertical",
    "forward_diagonal",
    "back_diagonal",
    "cross",
    "diagonal_cross",
]
"""A hatch pattern's line layout (the six reference cross-hatch families)."""

LineCapName = Literal["round", "square", "butt"]
"""A stroke line cap."""

LineJoinName = Literal["round", "bevel", "miter"]
"""A stroke line join."""

TextAnchorName = Literal["start", "middle", "end"]
"""The horizontal anchor of a text run."""

BaselineModeName = Literal["at_y", "raised"]
"""The vertical placement of a text run."""

FigurePaintName = Literal["fill", "stroke", "stroke_fill"]
"""The painting action that closes a deferred figure."""

GradientKindName = Literal["linear", "radial"]
"""The geometry of a gradient: a linear axis or a radial circle."""

GradientUnitsName = Literal["object_bounding_box", "user_space_on_use"]
"""The coordinate space a gradient's geometry is expressed in."""

GradientSpreadName = Literal["pad", "reflect", "repeat"]
"""How a gradient behaves outside the span of its geometry."""

FillKind = Literal["none", "solid", "pattern", "hatch", "gradient"]
"""A fill style kind (``"pattern"`` is the Rust ``PatternRef``, ``"hatch"``
the Rust ``HatchRef``)."""

WidthKind = Literal["one_pixel", "one_legacy", "scaled", "count", "zero"]
"""A resolved stroke width form."""

StrokeKind = Literal["solid", "none_with_zero_width", "from_fill"]
"""A stroke kind."""

ArrangementKind = Literal[
    "region_stroke_first",
    "region_fill_first",
    "contour_open",
    "deferred_path",
    "form_closed",
    "attr_map",
    "solid_rect_fill",
    "bare_shape",
]
"""How a drawn shape's paint attaches to its geometry."""

ProvenanceKind = Literal["rect_text", "stroke_color", "jpeg"]
"""A drawn run's carried provenance payload kind."""

ShapeKindName = Literal["rect", "rounded_rect", "ellipse"]
"""A drawn shape geometry kind."""

PathProgramKind = Literal[
    "polygon",
    "polyline",
    "curves_per_contour",
    "line_from_current",
    "curve_from_current",
    "multi_contour",
    "figure",
    "segments",
    "blit",
    "poly_bezier",
    "circular",
]
"""The drawing program a resolved path run expresses."""

ArcKindName = Literal["arc", "chord", "pie"]
"""The native circular arc family."""

ImageArrangementKind = Literal["calibrated", "placed", "body_bounds", "device"]
"""The placement family of an embedded image."""

DrawBodyKind = Literal["shape", "path", "text", "image", "bare_rect"]
"""The drawn geometry kind of a run."""

ItemKind = Literal[
    "group_open",
    "group_close",
    "state_push",
    "state_pop",
    "define_clip",
    "define_raster_pattern",
    "define_hatch_pattern",
    "clip_rectangle",
    "clip_reset",
    "clip_from_path",
    "draw",
]
"""A display-list item kind."""

RasterFormatName = Literal["png", "jpeg"]
"""The payload format of a raster reference."""

class EikogramError(ValueError):
    """Base class for eikogram errors. Subclasses ``ValueError``."""

class LossError(EikogramError):
    """A projection that cannot proceed faithfully: it lost content the drawing
    model cannot carry.

    Raised by ``LossReport.raise_for_loss()``; ``loss`` holds the
    ``LossReport`` naming every loss.
    """

    loss: LossReport

class LossEntry:
    """One recorded loss: a stable machine-readable code and a human-readable
    detail."""

    def __init__(self, code: str, detail: str) -> None: ...
    @property
    def code(self) -> str:
        """The stable machine-readable loss code (e.g. ``"unsupported-element"``)."""

    @property
    def detail(self) -> str:
        """The human-readable detail."""

    def __str__(self) -> str:
        """``"<code>: <detail>"``."""

    def __repr__(self) -> str: ...

class LossReport:
    """The report a projection carries: empty when faithful, one entry per loss
    when loud. It doubles as the projection error.

    Mutable: ``push()`` records one loss and ``merge()`` appends another
    report's losses.
    """

    def __init__(self, entries: Sequence[LossEntry] | None = None) -> None:
        """A report holding ``entries`` in order; with no entries the report is
        faithful."""

    @staticmethod
    def faithful() -> LossReport:
        """The report that lost nothing."""

    @staticmethod
    def loss(code: str, detail: str) -> LossReport:
        """A one-entry report."""

    @property
    def entries(self) -> list[LossEntry]:
        """The recorded losses in order (a fresh list on every access)."""

    @property
    def is_faithful(self) -> bool:
        """Whether the projection lost nothing."""

    def push(self, code: str, detail: str) -> None:
        """Record one loss."""

    def merge(self, other: LossReport) -> None:
        """Append another report's losses to this one."""

    def raise_for_loss(self) -> None:
        """Raise ``LossError`` (carrying this report in ``.loss``) when the
        report is not faithful; return ``None`` when it is faithful."""

    def __len__(self) -> int:
        """The number of recorded losses."""

    def __iter__(self) -> Iterator[LossEntry]:
        """Iterate the recorded losses in order."""

    def __str__(self) -> str:
        """``"faithful projection"`` or ``"<code>: <detail>; ..."``."""

    def __repr__(self) -> str: ...

class Color:
    """An opaque sRGB colour carried channel-wise. Alpha is carried by the
    paint (the fill's, stroke's, or gradient stop's opacity), never by the
    colour."""

    def __init__(self, red: int, green: int, blue: int) -> None:
        """A colour from its channels (0-255); out-of-range channels raise
        ``EikogramError``."""

    @staticmethod
    def black() -> Color:
        """``(0, 0, 0)``."""

    @staticmethod
    def white() -> Color:
        """``(255, 255, 255)``."""

    @property
    def red(self) -> int:
        """The red channel (0-255)."""

    @property
    def green(self) -> int:
        """The green channel (0-255)."""

    @property
    def blue(self) -> int:
        """The blue channel (0-255)."""

    def __repr__(self) -> str: ...

class GradientPoint:
    """A 2D point in a gradient's coordinate space."""

    def __init__(self, x: float, y: float) -> None: ...
    @property
    def x(self) -> float:
        """The x coordinate."""

    @property
    def y(self) -> float:
        """The y coordinate."""

    def __repr__(self) -> str: ...

class GradientStop:
    """One gradient colour stop: a position along the gradient (``0.0..=1.0``)
    and the stop's colour with its alpha (``0.0..=1.0``, ``1.0`` fully
    opaque)."""

    def __init__(self, offset: float, color: Color, alpha: float = 1.0) -> None: ...
    @staticmethod
    def opaque(offset: float, color: Color) -> GradientStop:
        """An opaque stop at the given offset."""

    @property
    def offset(self) -> float:
        """The stop position along the gradient."""

    @property
    def color(self) -> Color:
        """The stop colour."""

    @property
    def alpha(self) -> float:
        """The stop alpha."""

    def __repr__(self) -> str: ...

class Gradient:
    """A gradient fill: the geometry, the coordinate units, the spread rule, an
    optional coordinate transform, and the ordered colour stops.

    The Rust ``GradientKind`` geometry is flattened into this class: ``kind``
    is ``"linear"`` or ``"radial"``; ``start``/``end`` belong to ``"linear"``,
    ``center``/``radius``/``focal``/``focal_radius`` to ``"radial"``. Reading
    a field the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def linear(
        start: GradientPoint,
        end: GradientPoint,
        stops: Sequence[GradientStop],
        units: GradientUnitsName = "object_bounding_box",
        spread: GradientSpreadName = "pad",
        transform: Matrix | None = None,
    ) -> Gradient:
        """A linear gradient from ``start`` to ``end`` (the Rust
        ``Gradient::linear``)."""

    @staticmethod
    def radial(
        center: GradientPoint,
        radius: float,
        stops: Sequence[GradientStop],
        focal: GradientPoint | None = None,
        focal_radius: float | None = None,
        units: GradientUnitsName = "object_bounding_box",
        spread: GradientSpreadName = "pad",
        transform: Matrix | None = None,
    ) -> Gradient:
        """A radial gradient with an optional focal circle (the Rust
        ``Gradient::radial``)."""

    @property
    def kind(self) -> GradientKindName:
        """The gradient kind: ``"linear"`` or ``"radial"``."""

    @property
    def start(self) -> GradientPoint:
        """The linear axis ``start`` point (of a ``"linear"`` gradient)."""

    @property
    def end(self) -> GradientPoint:
        """The linear axis ``end`` point (of a ``"linear"`` gradient)."""

    @property
    def center(self) -> GradientPoint:
        """The outer circle ``center`` of a ``"radial"`` gradient."""

    @property
    def radius(self) -> float:
        """The outer circle ``radius`` of a ``"radial"`` gradient."""

    @property
    def focal(self) -> GradientPoint | None:
        """The optional focal circle ``focal`` point of a ``"radial"`` gradient."""

    @property
    def focal_radius(self) -> float | None:
        """The optional focal circle ``focal_radius`` of a ``"radial"`` gradient."""

    @property
    def units(self) -> GradientUnitsName:
        """The coordinate space: ``"object_bounding_box"`` or
        ``"user_space_on_use"``."""

    @property
    def spread(self) -> GradientSpreadName:
        """How the gradient behaves outside its span."""

    @property
    def transform(self) -> Matrix | None:
        """The coordinate transform applied to the gradient's geometry, if any."""

    @property
    def stops(self) -> list[GradientStop]:
        """The ordered colour stops."""

    def __repr__(self) -> str: ...

class FillStyle:
    """A fill style: no paint, a solid colour, a reference to a defined raster
    or hatch pattern, or a gradient.

    ``kind`` is ``"none"``, ``"solid"``, ``"pattern"``, ``"hatch"`` or
    ``"gradient"``. The payload fields are attributes of the matching kind;
    reading a field the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def none() -> FillStyle:
        """No paint."""

    @staticmethod
    def solid(color: Color) -> FillStyle:
        """A solid colour fill."""

    @staticmethod
    def pattern_ref(id: str) -> FillStyle:
        """A fill through the raster pattern definition ``id``."""

    @staticmethod
    def hatch_ref(id: str) -> FillStyle:
        """A fill through the hatch pattern definition ``id``."""

    @staticmethod
    def from_gradient(gradient: Gradient) -> FillStyle:
        """A linear or radial gradient fill (the Rust ``FillStyle::Gradient``)."""

    @property
    def kind(self) -> FillKind:
        """The style kind."""

    @property
    def color(self) -> Color:
        """The colour of a ``"solid"`` fill."""

    @property
    def id(self) -> str:
        """The pattern definition id of a ``"pattern"`` or ``"hatch"`` fill."""

    @property
    def gradient(self) -> Gradient:
        """The gradient of a ``"gradient"`` fill."""

    def __repr__(self) -> str: ...

class Fill:
    """A fill: the paint style plus its opacity.

    The opacity multiplies the style's own alpha; ``1.0`` is fully opaque,
    the default.
    """

    def __init__(self, style: FillStyle, opacity: float = 1.0) -> None: ...
    @staticmethod
    def none() -> Fill:
        """The unfilled fill."""

    @staticmethod
    def solid(color: Color) -> Fill:
        """A solid colour fill."""

    @staticmethod
    def from_gradient(gradient: Gradient) -> Fill:
        """A gradient fill (the Rust ``Fill::gradient``)."""

    def with_opacity(self, opacity: float) -> Fill:
        """The fill with the given opacity; returns a new ``Fill``."""

    @property
    def style(self) -> FillStyle:
        """The fill style."""

    @property
    def kind(self) -> FillKind:
        """The fill style kind."""

    @property
    def color(self) -> Color:
        """The colour of a ``"solid"`` fill."""

    @property
    def id(self) -> str:
        """The pattern definition id of a ``"pattern"`` or ``"hatch"`` fill."""

    @property
    def gradient(self) -> Gradient:
        """The gradient of a ``"gradient"`` fill."""

    @property
    def opacity(self) -> float:
        """The fill opacity (``0.0..=1.0``)."""

    def __repr__(self) -> str: ...

class Width:
    """A resolved stroke width.

    ``kind`` is ``"one_pixel"``, ``"one_legacy"``, ``"scaled"``, ``"count"``
    or ``"zero"``; ``value`` is the width of a ``"scaled"`` (a ``float``) or
    ``"count"`` (an ``int``) width.
    """

    @staticmethod
    def one_pixel() -> Width:
        """The literal one-pixel width."""

    @staticmethod
    def one_legacy() -> Width:
        """The legacy numeric one form."""

    @staticmethod
    def scaled(value: float) -> Width:
        """A scaled width in output units."""

    @staticmethod
    def count(value: int) -> Width:
        """A raw count width (an unscaled integer)."""

    @staticmethod
    def zero() -> Width:
        """The zero width."""

    @property
    def kind(self) -> WidthKind:
        """The width form."""

    @property
    def value(self) -> float | int:
        """The width value: a ``float`` for ``"scaled"``, an ``int`` for
        ``"count"``."""

    def __repr__(self) -> str: ...

class Stroke:
    """A stroke, resolved by the producing transformer.

    ``kind`` is ``"solid"``, ``"none_with_zero_width"`` or ``"from_fill"``.
    The ``solid`` variant carries ``color``, ``width``, ``dash``, ``cap``,
    ``join``, ``miter_limit`` and ``opacity``; ``from_fill`` carries
    ``color``. Other kinds raise ``AttributeError`` for a field they do not
    carry.
    """

    @staticmethod
    def solid(
        color: Color,
        width: Width,
        dash: Sequence[float] | None = None,
        cap: LineCapName | None = None,
        join: LineJoinName | None = None,
        miter_limit: float | None = None,
        opacity: float = 1.0,
    ) -> Stroke:
        """A painted stroke.

        ``join="miter"`` requires ``miter_limit``; ``miter_limit`` only
        applies to a miter join.
        """

    @staticmethod
    def none_with_zero_width() -> Stroke:
        """Stroke suppressed with a zero width (the doubly-unpainted quirk)."""

    @staticmethod
    def from_fill(color: Color) -> Stroke:
        """The unpainted-pen quirk: the stroke falls back to the fill colour
        at the one-pixel form."""

    @property
    def kind(self) -> StrokeKind:
        """The stroke kind."""

    @property
    def color(self) -> Color:
        """The stroke colour."""

    @property
    def width(self) -> Width:
        """The resolved width of a ``solid`` stroke."""

    @property
    def dash(self) -> list[float] | None:
        """The dash pattern (in output units) of a ``solid`` stroke, or ``None``."""

    @property
    def cap(self) -> LineCapName | None:
        """The line cap of a ``solid`` stroke, or ``None``."""

    @property
    def join(self) -> LineJoinName | None:
        """The line join of a ``solid`` stroke, or ``None``."""

    @property
    def miter_limit(self) -> float | None:
        """The miter limit of a ``solid`` stroke whose join is ``"miter"``,
        or ``None``."""

    @property
    def opacity(self) -> float:
        """The stroke opacity (``0.0..=1.0``) of a ``solid`` stroke."""

    def __repr__(self) -> str: ...

class PathPaint:
    """The paint attached to a drawn shape: fill, stroke, an optional clip
    reference (a ``DefineClip`` id), the stroke-from-fill quirk flag, and the
    run's overall opacity."""

    def __init__(
        self,
        fill: Fill | None = None,
        stroke: Stroke | None = None,
        clip: int | None = None,
        stroke_from_fill: bool = False,
        opacity: float = 1.0,
    ) -> None: ...
    @property
    def fill(self) -> Fill | None:
        """The fill, if any."""

    @property
    def stroke(self) -> Stroke | None:
        """The stroke, if any."""

    @property
    def clip(self) -> int | None:
        """The clip definition id the paint references, if any."""

    @property
    def stroke_from_fill(self) -> bool:
        """Whether the stroke fell back to the fill colour at the one-pixel width."""

    @property
    def opacity(self) -> float:
        """The run's overall opacity (``0.0..=1.0``)."""

    def __repr__(self) -> str: ...

class Arrangement:
    """How a drawn shape's paint attaches to its geometry: one value per
    authoring family."""

    @staticmethod
    def region_stroke_first() -> Arrangement:
        """A closed region painted stroke-first."""

    @staticmethod
    def region_fill_first() -> Arrangement:
        """A closed region painted fill-first."""

    @staticmethod
    def contour_open(leading_fill_space: bool = False) -> Arrangement:
        """An open contour painted stroke-only, with an explicit unfilled fallback."""

    @staticmethod
    def deferred_path() -> Arrangement:
        """A deferred path painted at its closing action."""

    @staticmethod
    def form_closed() -> Arrangement:
        """A closed form painted stroke-then-fill with the wide tag close."""

    @staticmethod
    def attr_map() -> Arrangement:
        """The attribute-map family."""

    @staticmethod
    def solid_rect_fill() -> Arrangement:
        """A solid-filled rectangle expressed as a path."""

    @staticmethod
    def bare_shape() -> Arrangement:
        """The bare shape emission."""

    @property
    def kind(self) -> ArrangementKind:
        """The authoring family kind."""

    @property
    def leading_fill_space(self) -> bool:
        """The leading-fill-space flag of a ``contour_open`` arrangement."""

    def __repr__(self) -> str: ...

class DevicePen:
    """The resolved device pen: style bits, width and colour."""

    def __init__(self, style: int, width: DevicePoint, color: Color) -> None: ...
    @property
    def style(self) -> int:
        """The pen style bits."""

    @property
    def width(self) -> DevicePoint:
        """The pen width in device units."""

    @property
    def color(self) -> Color:
        """The pen colour."""

    def __repr__(self) -> str: ...

class DeviceBrush:
    """The resolved device brush: a solid colour or a raster pattern reference."""

    @staticmethod
    def solid(style: int, color: Color) -> DeviceBrush:
        """A solid (or null) colour brush."""

    @staticmethod
    def pattern(id: str) -> DeviceBrush:
        """A reference to the raster pattern definition ``id``."""

    @property
    def kind(self) -> Literal["solid", "pattern"]:
        """``"solid"`` or ``"pattern"``."""

    @property
    def style(self) -> int:
        """The style bits of a ``solid`` brush."""

    @property
    def color(self) -> Color:
        """The colour of a ``solid`` brush."""

    @property
    def id(self) -> str:
        """The pattern definition id of a ``pattern`` brush."""

    def __repr__(self) -> str: ...

class DevicePaint:
    """The resolved device paint a drawn run selects."""

    def __init__(
        self,
        pen: DevicePen | None = None,
        brush: DeviceBrush | None = None,
        miter_limit: float | None = None,
    ) -> None: ...
    @property
    def pen(self) -> DevicePen | None:
        """The resolved pen, if any."""

    @property
    def brush(self) -> DeviceBrush | None:
        """The resolved brush, if any."""

    @property
    def miter_limit(self) -> float | None:
        """The miter limit the run sets, if any."""

    def __repr__(self) -> str: ...

class Matrix:
    """A 2D affine matrix in output space: ``[m11 m12; m21 m22]`` plus the
    translation ``(dx, dy)``."""

    def __init__(
        self,
        m11: float,
        m12: float,
        m21: float,
        m22: float,
        dx: float,
        dy: float,
    ) -> None: ...
    @staticmethod
    def identity() -> Matrix:
        """The identity matrix."""

    @property
    def m11(self) -> float:
        """The ``m11`` scale component."""

    @property
    def m12(self) -> float:
        """The ``m12`` shear component."""

    @property
    def m21(self) -> float:
        """The ``m21`` shear component."""

    @property
    def m22(self) -> float:
        """The ``m22`` scale component."""

    @property
    def dx(self) -> float:
        """The ``dx`` translation component."""

    @property
    def dy(self) -> float:
        """The ``dy`` translation component."""

    def __repr__(self) -> str: ...

class Segment:
    """One path segment in output space.

    ``kind`` is ``"move_to"``, ``"line_to"``, ``"cubic_to"``, ``"arc_to"`` or
    ``"close"``. The coordinate fields are attributes of the matching kind;
    reading a field the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def move_to(x: float, y: float) -> Segment:
        """Start a new subpath at ``(x, y)``."""

    @staticmethod
    def line_to(x: float, y: float) -> Segment:
        """Append a straight line to ``(x, y)``."""

    @staticmethod
    def cubic_to(
        x1: float, y1: float, x2: float, y2: float, x: float, y: float
    ) -> Segment:
        """Append a cubic Bézier curve."""

    @staticmethod
    def arc_to(
        rx: float,
        ry: float,
        rotation: float,
        large: bool,
        sweep: bool,
        x: float,
        y: float,
    ) -> Segment:
        """Append an elliptical arc to ``(x, y)``."""

    @staticmethod
    def close() -> Segment:
        """Close the current subpath."""

    @property
    def kind(self) -> SegmentKind:
        """The segment kind."""

    @property
    def x(self) -> float:
        """The end-point x of ``move_to``, ``line_to``, ``cubic_to`` and ``arc_to``."""

    @property
    def y(self) -> float:
        """The end-point y of ``move_to``, ``line_to``, ``cubic_to`` and ``arc_to``."""

    @property
    def x1(self) -> float:
        """First control point x1 of ``cubic_to``."""

    @property
    def y1(self) -> float:
        """First control point y1 of ``cubic_to``."""

    @property
    def x2(self) -> float:
        """Second control point x2 of ``cubic_to``."""

    @property
    def y2(self) -> float:
        """Second control point y2 of ``cubic_to``."""

    @property
    def rx(self) -> float:
        """The rx extent of ``arc_to``."""

    @property
    def ry(self) -> float:
        """The ry extent of ``arc_to``."""

    @property
    def rotation(self) -> float:
        """The axis rotation of ``arc_to``."""

    @property
    def large(self) -> bool:
        """The large extent-choice flag of ``arc_to``."""

    @property
    def sweep(self) -> bool:
        """The sweep extent-choice flag of ``arc_to``."""

    def __repr__(self) -> str: ...

class PathGeometry:
    """Authored path geometry: an ordered segment list plus the pair-join style
    of its authoring family.

    Mutable: ``push(segment)`` appends one segment.
    """

    def __init__(
        self, join: CoordJoinName = "tuple", segments: Sequence[Segment] | None = None
    ) -> None: ...
    @property
    def segments(self) -> list[Segment]:
        """The ordered segments (a fresh list on every access)."""

    @property
    def join(self) -> CoordJoinName:
        """The pair-join style: ``"tuple"`` (``x,y``) or ``"sequence"`` (``x y``)."""

    def push(self, segment: Segment) -> None:
        """Append one segment."""

    def __repr__(self) -> str: ...

class Preamble:
    """The preamble anchor: a translate applied to all content."""

    def __init__(self, tx: float = 0.0, ty: float = 0.0) -> None: ...
    @property
    def tx(self) -> float:
        """The x translation applied to all content."""

    @property
    def ty(self) -> float:
        """The y translation applied to all content."""

    def __repr__(self) -> str: ...

class Canvas:
    """The drawing canvas: output dimensions (y-down document pixels) and the
    preamble anchor applied to all content."""

    def __init__(
        self,
        width: float,
        height: float,
        preamble: Preamble | None = None,
        degenerate_y_repair: bool = False,
        alias_namespace: bool = False,
        scale: int = 1,
    ) -> None: ...
    @property
    def width(self) -> float:
        """The canvas width in output units."""

    @property
    def height(self) -> float:
        """The canvas height in output units."""

    @property
    def preamble(self) -> Preamble:
        """The preamble anchor applied to all content."""

    @property
    def degenerate_y_repair(self) -> bool:
        """Whether the canvas's y-range was sign-degenerate and repaired."""

    @property
    def alias_namespace(self) -> bool:
        """Whether the canvas namespace is also declared under its alias."""

    @property
    def scale(self) -> int:
        """The integer device-units-per-canvas-unit mapping (1 maps coordinates
        directly)."""

    def __repr__(self) -> str: ...

class DevicePoint:
    """A device-space point (resolved record coordinates)."""

    def __init__(self, x: int, y: int) -> None: ...
    @property
    def x(self) -> int: ...

    @property
    def y(self) -> int: ...
    def __repr__(self) -> str: ...

class DeviceRect:
    """A device-space rectangle (resolved record coordinates)."""

    def __init__(self, left: int, top: int, right: int, bottom: int) -> None: ...
    @property
    def left(self) -> int: ...

    @property
    def top(self) -> int: ...

    @property
    def right(self) -> int: ...

    @property
    def bottom(self) -> int: ...
    def __repr__(self) -> str: ...

class ClipShape:
    """The clip shape: bounds (emitted as the four-corner contour) or carried
    path geometry.

    ``kind`` is ``"bounds"`` or ``"path"``; ``geometry`` is the carried path
    geometry in both cases.
    """

    @staticmethod
    def bounds(geometry: PathGeometry) -> ClipShape:
        """A clip shape from its bounds geometry."""

    @staticmethod
    def path(geometry: PathGeometry) -> ClipShape:
        """A clip shape from carried path geometry."""

    @property
    def kind(self) -> Literal["bounds", "path"]:
        """The clip shape kind."""

    @property
    def geometry(self) -> PathGeometry:
        """The clip's path geometry."""

    def __repr__(self) -> str: ...

class ClipDef:
    """A clip definition: an id plus the clip shape."""

    def __init__(self, id: int, shape: ClipShape) -> None: ...
    @property
    def id(self) -> int: ...

    @property
    def shape(self) -> ClipShape:
        """The clip shape."""

    @property
    def kind(self) -> Literal["bounds", "path"]:
        """The clip shape kind."""

    @property
    def geometry(self) -> PathGeometry:
        """The clip's path geometry."""

    def __repr__(self) -> str: ...

class Raster:
    """An embedded raster payload: opaque bytes plus their format.

    ``format`` is ``"png"`` or ``"jpeg"``; ``zero_padded`` is carried only by
    JPEG. Reading ``zero_padded`` on a PNG raster raises ``AttributeError``.
    """

    def __init__(
        self, format: RasterFormatName, payload: bytes, zero_padded: bool = False
    ) -> None: ...
    @staticmethod
    def png(payload: bytes) -> Raster:
        """A PNG raster payload."""

    @staticmethod
    def jpeg(payload: bytes, zero_padded: bool = False) -> Raster:
        """A JPEG raster payload."""

    @property
    def format(self) -> RasterFormatName:
        """The payload format: ``"png"`` or ``"jpeg"``."""

    @property
    def zero_padded(self) -> bool:
        """Whether a JPEG payload was zero-padded to a triple boundary."""

    @property
    def payload(self) -> bytes:
        """The payload bytes."""

    def __repr__(self) -> str: ...

class RasterPatternDef:
    """A raster pattern definition: an embedded image plus the pattern wrapper
    that fills reference it. Width/height are the image's pixel dimensions."""

    def __init__(self, id: int, raster: Raster, width: int, height: int) -> None: ...
    @property
    def id(self) -> int: ...

    @property
    def raster(self) -> Raster: ...

    @property
    def width(self) -> int: ...

    @property
    def height(self) -> int: ...
    def __repr__(self) -> str: ...

class HatchPatternDef:
    """A hatch pattern definition: the tile geometry drawn in the hatch colour
    over an optional background."""

    def __init__(
        self,
        id: str,
        style: HatchStyleName,
        foreground: Color,
        background: Color | None = None,
    ) -> None: ...
    @property
    def id(self) -> str: ...

    @property
    def style(self) -> HatchStyleName:
        """The cross-hatch family."""

    @property
    def foreground(self) -> Color: ...

    @property
    def background(self) -> Color | None: ...
    def __repr__(self) -> str: ...

class BareRect:
    """The provenance rectangle: attribute values in carried textual form."""

    def __init__(self, x: str, y: str, width: str, height: str, fill: str) -> None: ...
    @property
    def x(self) -> str: ...

    @property
    def y(self) -> str: ...

    @property
    def width(self) -> str: ...

    @property
    def height(self) -> str: ...

    @property
    def fill(self) -> str: ...

    def __repr__(self) -> str: ...

class Provenance:
    """A drawn run's carried provenance payload.

    ``kind`` is ``"rect_text"``, ``"stroke_color"`` or ``"jpeg"``. ``rect``
    belongs to ``"rect_text"`` and ``color`` to ``"stroke_color"``; reading
    a field the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def rect_text(rect: BareRect) -> Provenance:
        """A rectangle's textual attribute values plus its reference hex fill."""

    @staticmethod
    def stroke_color(color: Color) -> Provenance:
        """A stroke's resolved colour."""

    @staticmethod
    def jpeg() -> Provenance:
        """A JPEG media payload."""

    @property
    def kind(self) -> ProvenanceKind:
        """The provenance kind."""

    @property
    def rect(self) -> BareRect:
        """The rect of a ``rect_text`` provenance."""

    @property
    def color(self) -> Color:
        """The colour of a ``stroke_color`` provenance."""

    def __repr__(self) -> str: ...

class ShapeDraw:
    """The geometry of a drawn shape in output space.

    The Rust ``ShapeKind`` is flattened into this class: ``kind`` is
    ``"rect"``, ``"rounded_rect"`` or ``"ellipse"``; the geometry fields are
    attributes of the matching kind and reading a field the kind does not
    carry raises ``AttributeError``.
    """

    @staticmethod
    def rect(x: float, y: float, width: float, height: float) -> ShapeDraw:
        """A rectangle."""

    @staticmethod
    def rounded_rect(
        x: float,
        y: float,
        width: float,
        height: float,
        rx: float,
        ry: float,
    ) -> ShapeDraw:
        """A rounded rectangle with corner radii ``rx`` and ``ry``."""

    @staticmethod
    def ellipse(cx: float, cy: float, rx: float, ry: float) -> ShapeDraw:
        """An ellipse centred on ``(cx, cy)`` with extents ``rx`` and ``ry``."""

    @property
    def kind(self) -> ShapeKindName:
        """The shape kind."""

    @property
    def x(self) -> float:
        """x of ``rect`` and ``rounded_rect``."""

    @property
    def y(self) -> float:
        """y of ``rect`` and ``rounded_rect``."""

    @property
    def width(self) -> float:
        """width of ``rect`` and ``rounded_rect``."""

    @property
    def height(self) -> float:
        """height of ``rect`` and ``rounded_rect``."""

    @property
    def rx(self) -> float:
        """rx of ``rounded_rect`` and ``ellipse``."""

    @property
    def ry(self) -> float:
        """ry of ``rounded_rect`` and ``ellipse``."""

    @property
    def cx(self) -> float:
        """cx of ``ellipse``."""

    @property
    def cy(self) -> float:
        """cy of ``ellipse``."""

    def __repr__(self) -> str: ...

class PathProgram:
    """The drawing program a resolved path run expresses: one value per
    distinct record sequence a lowering emits.

    ``kind`` is ``"polygon"``, ``"polyline"``, ``"curves_per_contour"``,
    ``"line_from_current"``, ``"curve_from_current"``, ``"multi_contour"``,
    ``"figure"``, ``"segments"``, ``"blit"``, ``"poly_bezier"`` or
    ``"circular"``. The payload fields are attributes of the matching kind;
    reading a field the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def polygon() -> PathProgram:
        """One closed contour region."""

    @staticmethod
    def polyline() -> PathProgram:
        """One open contour run."""

    @staticmethod
    def curves_per_contour() -> PathProgram:
        """Cubic contours, each drawn after an explicit current-position move."""

    @staticmethod
    def line_from_current() -> PathProgram:
        """A line run continued from the carried current position."""

    @staticmethod
    def curve_from_current() -> PathProgram:
        """A cubic run continued from the carried current position."""

    @staticmethod
    def multi_contour(closed: bool) -> PathProgram:
        """A multi-contour region run."""

    @staticmethod
    def figure(
        paint: FigurePaintName, pending: bool = False, closed_regions: bool = False
    ) -> PathProgram:
        """A deferred figure set painted by a closing action."""

    @staticmethod
    def segments() -> PathProgram:
        """Absolute segments, each from its own move."""

    @staticmethod
    def blit(extent: DevicePoint) -> PathProgram:
        """A solid rectangle painted directly."""

    @staticmethod
    def poly_bezier(prefix: DevicePoint | None = None) -> PathProgram:
        """Cubic contours in one poly-cubic record, after an optional move."""

    @staticmethod
    def circular(arc_form: ArcForm) -> PathProgram:
        """A native circular arc form, fully resolved in device units."""

    @property
    def kind(self) -> PathProgramKind:
        """The program kind."""

    @property
    def closed(self) -> bool:
        """The closed flag of a ``multi_contour`` program."""

    @property
    def paint(self) -> FigurePaintName:
        """The closing painting action of a ``figure`` program."""

    @property
    def pending(self) -> bool:
        """Whether a ``figure`` program leaves its figure unpainted."""

    @property
    def closed_regions(self) -> bool:
        """Whether a ``figure`` program carries its contours as one
        multi-contour region."""

    @property
    def extent(self) -> DevicePoint:
        """The blit extent of a ``blit`` program."""

    @property
    def prefix(self) -> DevicePoint | None:
        """The optional current-position prefix of a ``poly_bezier`` program."""

    @property
    def arc_form(self) -> ArcForm:
        """The arc form of a ``circular`` program."""

    def __repr__(self) -> str: ...

class ArcForm:
    """A native circular arc form, resolved in device units."""

    def __init__(
        self,
        kind: ArcKindName,
        clockwise: bool,
        prefix: DevicePoint,
        finish: DevicePoint,
        arc_box: DeviceRect,
        start: DevicePoint,
        end: DevicePoint,
    ) -> None: ...
    @property
    def kind(self) -> ArcKindName:
        """The arc family: ``"arc"``, ``"chord"`` or ``"pie"``."""

    @property
    def clockwise(self) -> bool:
        """Whether the sweep runs clockwise."""

    @property
    def prefix(self) -> DevicePoint: ...

    @property
    def finish(self) -> DevicePoint: ...

    @property
    def arc_box(self) -> DeviceRect: ...

    @property
    def start(self) -> DevicePoint: ...

    @property
    def end(self) -> DevicePoint: ...
    def __repr__(self) -> str: ...

class PathDraw:
    """Path geometry plus its authoring arrangement and, when resolved, the
    drawing program the geometry expresses."""

    def __init__(self, geometry: PathGeometry, program: PathProgram | None = None) -> None: ...
    @property
    def geometry(self) -> PathGeometry: ...

    @property
    def program(self) -> PathProgram | None: ...
    def __repr__(self) -> str: ...

class ImageDraw:
    """A placed embedded image: the raster payload plus its resolved placement.

    The Rust ``ImageArrangement`` is flattened into this class: ``kind`` is
    ``"calibrated"``, ``"placed"``, ``"body_bounds"`` or ``"device"``. The
    placement fields are attributes of the matching kind; reading a field
    the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def calibrated(
        raster: Raster, width: float, height: float, x: float, y: float
    ) -> ImageDraw:
        """The calibrated family: width, height, x, y in mapped output units."""

    @staticmethod
    def placed(
        raster: Raster, x: float, y: float, width: float, height: float
    ) -> ImageDraw:
        """The placed family: x, y, width, height as authored floats."""

    @staticmethod
    def body_bounds(
        raster: Raster, x: int, y: float, width: int, height: int
    ) -> ImageDraw:
        """The region-bounds family: integer x/width/height, float y."""

    @staticmethod
    def device(
        raster: Raster,
        bounds: DeviceRect,
        destination: DevicePoint,
        extent: DevicePoint,
    ) -> ImageDraw:
        """The device-resolved family: source rectangle, destination point and
        extent."""

    @property
    def kind(self) -> ImageArrangementKind:
        """The image placement family."""

    @property
    def raster(self) -> Raster:
        """The raster payload and format."""

    @property
    def x(self) -> float:
        """x of ``calibrated``, ``placed`` and ``body_bounds``."""

    @property
    def y(self) -> float:
        """y of ``calibrated``, ``placed`` and ``body_bounds``."""

    @property
    def width(self) -> float:
        """width of ``calibrated``, ``placed`` and ``body_bounds``."""

    @property
    def height(self) -> float:
        """height of ``calibrated``, ``placed`` and ``body_bounds``."""

    @property
    def bounds(self) -> DeviceRect:
        """The source bounds of a ``device`` placement."""

    @property
    def destination(self) -> DevicePoint:
        """The destination point of a ``device`` placement."""

    @property
    def extent(self) -> DevicePoint:
        """The extent of a ``device`` placement."""

    def __repr__(self) -> str: ...

class DrawBody:
    """The drawn geometry of a run: ``"shape"``, ``"path"``, ``"text"``,
    ``"image"`` or ``"bare_rect"``.

    The payload fields are attributes of the matching kind; reading a field
    the kind does not carry raises ``AttributeError``.
    """

    @staticmethod
    def from_shape(shape: ShapeDraw) -> DrawBody:
        """A drawn shape body."""

    @staticmethod
    def from_path(path: PathDraw) -> DrawBody:
        """A drawn path body."""

    @staticmethod
    def from_text(text: TextDraw) -> DrawBody:
        """A drawn text body."""

    @staticmethod
    def from_image(image: ImageDraw) -> DrawBody:
        """A placed embedded image body."""

    @staticmethod
    def from_bare_rect(rect: BareRect) -> DrawBody:
        """A provenance bare-rectangle body."""

    @property
    def kind(self) -> DrawBodyKind:
        """The body kind."""

    @property
    def shape(self) -> ShapeDraw:
        """The shape of a ``shape`` body."""

    @property
    def path(self) -> PathDraw:
        """The path of a ``path`` body."""

    @property
    def text(self) -> TextDraw:
        """The text run of a ``text`` body."""

    @property
    def image(self) -> ImageDraw:
        """The image draw of an ``image`` body."""

    @property
    def bare_rect(self) -> BareRect:
        """The provenance bare rect of a ``bare_rect`` body."""

    def __repr__(self) -> str: ...

class Draw:
    """A drawn run: geometry, paint and the authoring arrangement, plus the
    run's resolved lowering facts.

    The constructor defaults are the Rust ``Draw::default()``: an empty
    paint, the ``region_fill_first`` arrangement, a zero-size rectangle
    shape, and every optional fact absent.
    """

    def __init__(
        self,
        paint: PathPaint | None = None,
        arrangement: Arrangement | None = None,
        body: DrawBody | None = None,
        origin: DevicePoint | None = None,
        scale: int | None = None,
        clip_bracket: DeviceRect | None = None,
        clip_join: bool = False,
        world_transform: Matrix | None = None,
        provenance: Provenance | None = None,
        device_paint: DevicePaint | None = None,
    ) -> None: ...
    @property
    def paint(self) -> PathPaint:
        """The run's paint: fill, stroke and clip reference."""

    @property
    def arrangement(self) -> Arrangement:
        """How the paint attaches to the geometry."""

    @property
    def body(self) -> DrawBody:
        """The drawn geometry."""

    @property
    def origin(self) -> DevicePoint | None:
        """The device-space local origin the run's coordinates are relative to."""

    @property
    def scale(self) -> int | None:
        """The run's device-unit scale override, if any."""

    @property
    def clip_bracket(self) -> DeviceRect | None:
        """The rectangular clip bracket wrapped around this run alone, if any."""

    @property
    def clip_join(self) -> bool:
        """Whether the run joins the previous run's clip bracket."""

    @property
    def world_transform(self) -> Matrix | None:
        """The world transform the run applies to its own geometry, if any."""

    @property
    def provenance(self) -> Provenance | None:
        """The run's carried provenance payload, if any."""

    @property
    def device_paint(self) -> DevicePaint | None:
        """The run's resolved device paint, if any."""

    def __repr__(self) -> str: ...

class Item:
    """One display-list item.

    ``kind`` is ``"group_open"``, ``"group_close"``, ``"state_push"``,
    ``"state_pop"``, ``"define_clip"``, ``"define_raster_pattern"``,
    ``"define_hatch_pattern"``, ``"clip_rectangle"``, ``"clip_reset"``,
    ``"clip_from_path"`` or ``"draw"``. The payload fields are attributes of
    the matching kind; reading a field the kind does not carry raises
    ``AttributeError``.
    """

    @staticmethod
    def group_open(transform: Matrix) -> Item:
        """Open a transform group; content until the matching ``group_close()``
        is transformed."""

    @staticmethod
    def group_close() -> Item:
        """Close the innermost open transform group."""

    @staticmethod
    def state_push() -> Item:
        """Push the canvas state (no transform change)."""

    @staticmethod
    def state_pop() -> Item:
        """Pop the innermost pushed canvas state."""

    @staticmethod
    def define_clip(clip: ClipDef) -> Item:
        """Define a clip: an id plus the clip shape."""

    @staticmethod
    def define_raster_pattern(pattern: RasterPatternDef) -> Item:
        """Define a raster pattern."""

    @staticmethod
    def define_hatch_pattern(pattern: HatchPatternDef) -> Item:
        """Define a hatch pattern."""

    @staticmethod
    def clip_rectangle(rect: DeviceRect) -> Item:
        """Intersect the canvas clip with a device-space rectangle."""

    @staticmethod
    def clip_reset() -> Item:
        """Reset the canvas clip to the default region."""

    @staticmethod
    def clip_from_path() -> Item:
        """Select the current drawing path as the canvas clip."""

    @staticmethod
    def from_draw(draw: Draw) -> Item:
        """A drawn run (the Rust ``Item::Draw``)."""

    @property
    def kind(self) -> ItemKind:
        """The item kind."""

    @property
    def transform(self) -> Matrix:
        """The transform of a ``group_open`` item."""

    @property
    def clip(self) -> ClipDef:
        """The clip definition of a ``define_clip`` item."""

    @property
    def raster_pattern(self) -> RasterPatternDef:
        """The raster pattern definition of a ``define_raster_pattern`` item."""

    @property
    def hatch_pattern(self) -> HatchPatternDef:
        """The hatch pattern definition of a ``define_hatch_pattern`` item."""

    @property
    def rect(self) -> DeviceRect:
        """The device rectangle of a ``clip_rectangle`` item."""

    @property
    def draw(self) -> Draw:
        """The drawn run of a ``draw`` item."""

    def __repr__(self) -> str: ...

class Drawing:
    """The drawing: canvas plus ordered display list.

    Mutable: ``push(item)`` and ``extend(items)`` append display-list items;
    ``items`` returns a fresh list of the current items.
    """

    def __init__(self, canvas: Canvas, items: Sequence[Item] | None = None) -> None: ...
    @property
    def canvas(self) -> Canvas:
        """The drawing canvas: output dimensions and the preamble anchor."""

    @property
    def items(self) -> list[Item]:
        """The ordered display list (a fresh list on every access)."""

    def push(self, item: Item) -> None:
        """Append one display-list item."""

    def extend(self, items: Sequence[Item]) -> None:
        """Append several display-list items."""

    def __len__(self) -> int:
        """The number of display-list items."""

    def __repr__(self) -> str: ...

class TextNative:
    """The recovered native font facts of a canonical rotated text run."""

    def __init__(
        self, escapement: int, height: float | None = None, y: float | None = None
    ) -> None: ...
    @property
    def escapement(self) -> int:
        """The escapement in tenths of a degree."""

    @property
    def height(self) -> float | None:
        """The recovered native height, if any."""

    @property
    def y(self) -> float | None:
        """The recovered native baseline, if any."""

    def __repr__(self) -> str: ...

class TextRun:
    """A text run's resolved device facts: the declared bounds, the reference
    point, the selected font identity bytes, and the alignment mode."""

    def __init__(
        self, bounds: DeviceRect, reference: DevicePoint, font: bytes, align: int
    ) -> None: ...
    @property
    def bounds(self) -> DeviceRect:
        """The declared run bounds (device units)."""

    @property
    def reference(self) -> DevicePoint:
        """The reference point (device units)."""

    @property
    def font(self) -> bytes:
        """The selected font identity bytes."""

    @property
    def align(self) -> int:
        """The alignment mode."""

    def __repr__(self) -> str: ...

class TextDraw:
    """A text run in output space: resolved placement, font identity, anchors,
    and content.

    ``anchor`` is ``"start"``, ``"middle"`` or ``"end"``; ``baseline`` is
    ``"at_y"`` or ``"raised"``. ``color`` defaults to black.
    """

    def __init__(
        self,
        x: float,
        y: float,
        font_height: float,
        content: str,
        face: str | None = None,
        color: Color | None = None,
        rotation: int | None = None,
        italic: bool = False,
        underline: bool = False,
        strikeout: bool = False,
        weight: int = 0,
        anchor: TextAnchorName = "start",
        baseline: BaselineModeName = "at_y",
        native: TextNative | None = None,
        font_continuation: bool = False,
        device_run: TextRun | None = None,
    ) -> None: ...
    @property
    def x(self) -> float:
        """The run's x coordinate in output space."""

    @property
    def y(self) -> float:
        """The run's y coordinate in output space."""

    @property
    def font_height(self) -> float:
        """The resolved font height in output units."""

    @property
    def face(self) -> str | None:
        """The font family identity, or ``None`` when the run carries none."""

    @property
    def color(self) -> Color:
        """The run colour."""

    @property
    def rotation(self) -> int | None:
        """The whole-degree rotation, when the font carries an escapement."""

    @property
    def italic(self) -> bool:
        """Whether the run is italic."""

    @property
    def underline(self) -> bool:
        """Whether the run is underlined."""

    @property
    def strikeout(self) -> bool:
        """Whether the run is struck out."""

    @property
    def weight(self) -> int:
        """The font weight (zero weights are omitted at emission)."""

    @property
    def anchor(self) -> TextAnchorName:
        """The horizontal anchor."""

    @property
    def baseline(self) -> BaselineModeName:
        """The vertical placement."""

    @property
    def content(self) -> str:
        """The text content."""

    @property
    def native(self) -> TextNative | None:
        """The recovered native font facts, if any."""

    @property
    def font_continuation(self) -> bool:
        """Whether the run continues the previous run's font state."""

    @property
    def device_run(self) -> TextRun | None:
        """The run's resolved device facts, if any."""

    def __repr__(self) -> str: ...
