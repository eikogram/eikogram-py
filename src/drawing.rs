//! Python wrappers for the Drawing Model drawing vocabulary: canvas, preamble,
//! definitions, drawn shapes, display-list items, and the drawing itself.

use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;

use ::eikogram::{
    ArcForm as CoreArcForm, ArcKind as CoreArcKind, BareRect as CoreBareRect, Canvas as CoreCanvas,
    ClipDef as CoreClipDef, ClipShape as CoreClipShape, DevicePoint as CoreDevicePoint,
    DeviceRect as CoreDeviceRect, Draw as CoreDraw, DrawBody as CoreDrawBody,
    Drawing as CoreDrawing, FigurePaint as CoreFigurePaint, HatchPatternDef as CoreHatchPatternDef,
    HatchStyle as CoreHatchStyle, ImageArrangement as CoreImageArrangement,
    ImageDraw as CoreImageDraw, Item as CoreItem, PathDraw as CorePathDraw,
    PathGeometry as CorePathGeometry, PathProgram as CorePathProgram, Preamble as CorePreamble,
    Provenance as CoreProvenance, RasterPatternDef as CoreRasterPatternDef,
    ShapeDraw as CoreShapeDraw, ShapeKind as CoreShapeKind,
};

use crate::geometry::{Matrix, PathGeometry};
use crate::paint::{Arrangement, Color, DevicePaint, PathPaint};
use crate::raster::Raster;
use crate::text::TextDraw;
use crate::{py_bool, str_repr, EikogramError};

fn absent(kind: &str, field: &str) -> PyErr {
    PyAttributeError::new_err(format!("{kind} has no attribute {field:?}"))
}

/// The preamble anchor: a translate applied to all content.
#[pyclass(name = "Preamble", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Preamble {
    pub(crate) inner: CorePreamble,
}

#[pymethods]
impl Preamble {
    /// The preamble anchor: the translate `(tx, ty)` applied to all content
    /// (both default to `0.0`).
    #[new]
    #[pyo3(signature = (tx = 0.0, ty = 0.0))]
    fn new(tx: f64, ty: f64) -> Self {
        Self {
            inner: CorePreamble { tx, ty },
        }
    }

    /// The x translation applied to all content.
    #[getter]
    fn tx(&self) -> f64 {
        self.inner.tx
    }

    /// The y translation applied to all content.
    #[getter]
    fn ty(&self) -> f64 {
        self.inner.ty
    }

    fn __repr__(&self) -> String {
        format!("Preamble(tx={:?}, ty={:?})", self.inner.tx, self.inner.ty)
    }
}

/// The drawing canvas: output dimensions (y-down document pixels) and the
/// preamble anchor applied to all content.
#[pyclass(name = "Canvas", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Canvas {
    pub(crate) inner: CoreCanvas,
}

#[pymethods]
impl Canvas {
    /// The drawing canvas: output `width` and `height`, the preamble anchor
    /// (default `Preamble(0.0, 0.0)`), the repair and namespace flags, and
    /// the integer device-units-per-canvas-unit `scale` (default `1`).
    #[new]
    #[pyo3(signature = (width, height, preamble = None, degenerate_y_repair = false, alias_namespace = false, scale = 1))]
    fn new(
        width: f64,
        height: f64,
        preamble: Option<PyRef<'_, Preamble>>,
        degenerate_y_repair: bool,
        alias_namespace: bool,
        scale: u64,
    ) -> Self {
        Self {
            inner: CoreCanvas {
                width,
                height,
                preamble: preamble
                    .map(|preamble| preamble.inner)
                    .unwrap_or(CorePreamble { tx: 0.0, ty: 0.0 }),
                degenerate_y_repair,
                alias_namespace,
                scale,
            },
        }
    }

    /// The canvas width in output units.
    #[getter]
    fn width(&self) -> f64 {
        self.inner.width
    }

    /// The canvas height in output units.
    #[getter]
    fn height(&self) -> f64 {
        self.inner.height
    }

    /// The preamble anchor applied to all content.
    #[getter]
    fn preamble(&self) -> Preamble {
        Preamble {
            inner: self.inner.preamble,
        }
    }

    /// Whether the canvas's y-range was sign-degenerate and repaired.
    #[getter]
    fn degenerate_y_repair(&self) -> bool {
        self.inner.degenerate_y_repair
    }

    /// Whether the canvas namespace is also declared under its alias.
    #[getter]
    fn alias_namespace(&self) -> bool {
        self.inner.alias_namespace
    }

    /// The integer device-units-per-canvas-unit mapping (1 maps coordinates
    /// directly).
    #[getter]
    fn scale(&self) -> u64 {
        self.inner.scale
    }

    fn __repr__(&self) -> String {
        format!(
            "Canvas(width={:?}, height={:?}, scale={})",
            self.inner.width, self.inner.height, self.inner.scale
        )
    }
}

/// A device-space point (resolved record coordinates).
#[pyclass(name = "DevicePoint", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DevicePoint {
    pub(crate) inner: CoreDevicePoint,
}

impl DevicePoint {
    pub(crate) fn from_core(inner: CoreDevicePoint) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl DevicePoint {
    #[new]
    fn new(x: i64, y: i64) -> Self {
        Self {
            inner: CoreDevicePoint { x, y },
        }
    }

    #[getter]
    fn x(&self) -> i64 {
        self.inner.x
    }

    #[getter]
    fn y(&self) -> i64 {
        self.inner.y
    }

    fn __repr__(&self) -> String {
        format!("DevicePoint(x={}, y={})", self.inner.x, self.inner.y)
    }
}

/// A device-space rectangle (resolved record coordinates).
#[pyclass(name = "DeviceRect", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DeviceRect {
    pub(crate) inner: CoreDeviceRect,
}

impl DeviceRect {
    pub(crate) fn from_core(inner: CoreDeviceRect) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl DeviceRect {
    #[new]
    #[pyo3(signature = (left, top, right, bottom))]
    fn new(left: i64, top: i64, right: i64, bottom: i64) -> Self {
        Self {
            inner: CoreDeviceRect {
                left,
                top,
                right,
                bottom,
            },
        }
    }

    #[getter]
    fn left(&self) -> i64 {
        self.inner.left
    }

    #[getter]
    fn top(&self) -> i64 {
        self.inner.top
    }

    #[getter]
    fn right(&self) -> i64 {
        self.inner.right
    }

    #[getter]
    fn bottom(&self) -> i64 {
        self.inner.bottom
    }

    fn __repr__(&self) -> String {
        format!(
            "DeviceRect(left={}, top={}, right={}, bottom={})",
            self.inner.left, self.inner.top, self.inner.right, self.inner.bottom
        )
    }
}

fn clip_shape_kind(shape: &CoreClipShape) -> &'static str {
    match shape {
        CoreClipShape::Bounds(_) => "bounds",
        CoreClipShape::Path(_) => "path",
    }
}

/// The clip shape: bounds (emitted as the four-corner contour) or carried
/// path geometry.
///
/// `kind` is `"bounds"` or `"path"`; `geometry` is the carried path
/// geometry in both cases.
#[pyclass(name = "ClipShape", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct ClipShape {
    pub(crate) inner: CoreClipShape,
}

#[pymethods]
impl ClipShape {
    /// `ClipShape.bounds(geometry)` — a clip shape from its bounds geometry.
    #[staticmethod]
    fn bounds(geometry: PyRef<'_, PathGeometry>) -> Self {
        Self {
            inner: CoreClipShape::Bounds(geometry.inner.clone()),
        }
    }

    /// `ClipShape.path(geometry)` — a clip shape from carried path geometry.
    #[staticmethod]
    fn path(geometry: PyRef<'_, PathGeometry>) -> Self {
        Self {
            inner: CoreClipShape::Path(geometry.inner.clone()),
        }
    }

    /// The clip shape kind: `"bounds"` or `"path"`.
    #[getter]
    fn kind(&self) -> &'static str {
        clip_shape_kind(&self.inner)
    }

    /// The clip's path geometry.
    #[getter]
    fn geometry(&self) -> PathGeometry {
        let geometry: CorePathGeometry = match &self.inner {
            CoreClipShape::Bounds(geometry) | CoreClipShape::Path(geometry) => geometry.clone(),
        };
        PathGeometry::from_core(geometry)
    }

    fn __repr__(&self) -> String {
        format!("ClipShape(kind={})", str_repr(self.kind()))
    }
}

/// A clip definition: an id plus the clip shape.
#[pyclass(name = "ClipDef", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct ClipDef {
    pub(crate) inner: CoreClipDef,
}

#[pymethods]
impl ClipDef {
    /// A clip definition: the clip definition `id` and its `shape`.
    #[new]
    fn new(id: u32, shape: PyRef<'_, ClipShape>) -> Self {
        Self {
            inner: CoreClipDef {
                id,
                shape: shape.inner.clone(),
            },
        }
    }

    #[getter]
    fn id(&self) -> u32 {
        self.inner.id
    }

    /// The clip shape.
    #[getter]
    fn shape(&self) -> ClipShape {
        ClipShape {
            inner: self.inner.shape.clone(),
        }
    }

    /// The clip shape kind: `"bounds"` or `"path"`.
    #[getter]
    fn kind(&self) -> &'static str {
        clip_shape_kind(&self.inner.shape)
    }

    /// The clip's path geometry.
    #[getter]
    fn geometry(&self) -> PathGeometry {
        let geometry = match &self.inner.shape {
            CoreClipShape::Bounds(geometry) | CoreClipShape::Path(geometry) => geometry.clone(),
        };
        PathGeometry::from_core(geometry)
    }

    fn __repr__(&self) -> String {
        format!(
            "ClipDef(id={}, kind={})",
            self.inner.id,
            str_repr(self.kind())
        )
    }
}

/// A raster pattern definition: an embedded image plus the pattern wrapper
/// that fills reference it. Width/height are the image's pixel dimensions.
#[pyclass(name = "RasterPatternDef", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct RasterPatternDef {
    pub(crate) inner: CoreRasterPatternDef,
}

#[pymethods]
impl RasterPatternDef {
    /// A raster pattern definition: the definition `id`, the embedded
    /// `raster` payload, and the image's pixel `width` and `height`.
    #[new]
    fn new(id: u32, raster: PyRef<'_, Raster>, width: i64, height: i64) -> Self {
        Self {
            inner: CoreRasterPatternDef {
                id,
                raster: raster.inner.clone(),
                width,
                height,
            },
        }
    }

    #[getter]
    fn id(&self) -> u32 {
        self.inner.id
    }

    #[getter]
    fn raster(&self) -> Raster {
        Raster::from_core(self.inner.raster.clone())
    }

    #[getter]
    fn width(&self) -> i64 {
        self.inner.width
    }

    #[getter]
    fn height(&self) -> i64 {
        self.inner.height
    }

    fn __repr__(&self) -> String {
        format!(
            "RasterPatternDef(id={}, width={}, height={})",
            self.inner.id, self.inner.width, self.inner.height
        )
    }
}

pub(crate) fn hatch_style_name(style: CoreHatchStyle) -> &'static str {
    match style {
        CoreHatchStyle::Horizontal => "horizontal",
        CoreHatchStyle::Vertical => "vertical",
        CoreHatchStyle::ForwardDiagonal => "forward_diagonal",
        CoreHatchStyle::BackDiagonal => "back_diagonal",
        CoreHatchStyle::Cross => "cross",
        CoreHatchStyle::DiagonalCross => "diagonal_cross",
    }
}

fn parse_hatch_style(value: &str) -> PyResult<CoreHatchStyle> {
    match value.to_ascii_lowercase().as_str() {
        "horizontal" => Ok(CoreHatchStyle::Horizontal),
        "vertical" => Ok(CoreHatchStyle::Vertical),
        "forward_diagonal" => Ok(CoreHatchStyle::ForwardDiagonal),
        "back_diagonal" => Ok(CoreHatchStyle::BackDiagonal),
        "cross" => Ok(CoreHatchStyle::Cross),
        "diagonal_cross" => Ok(CoreHatchStyle::DiagonalCross),
        _ => Err(EikogramError::new_err(format!(
            "unknown hatch style {value:?} (expected 'horizontal', 'vertical', 'forward_diagonal', 'back_diagonal', 'cross' or 'diagonal_cross')"
        ))),
    }
}

/// A hatch pattern definition: the tile geometry drawn in the hatch colour
/// over an optional background.
#[pyclass(name = "HatchPatternDef", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct HatchPatternDef {
    pub(crate) inner: CoreHatchPatternDef,
}

#[pymethods]
impl HatchPatternDef {
    /// A hatch pattern definition: the definition `id`, the cross-hatch
    /// `style` (`"horizontal"`, `"vertical"`, `"forward_diagonal"`,
    /// `"back_diagonal"`, `"cross"` or `"diagonal_cross"`), the
    /// `foreground` colour, and the optional `background` colour (`None`
    /// leaves the tile unpainted).
    #[new]
    #[pyo3(signature = (id, style, foreground, background = None))]
    fn new(
        id: String,
        style: &str,
        foreground: PyRef<'_, Color>,
        background: Option<PyRef<'_, Color>>,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: CoreHatchPatternDef {
                id,
                style: parse_hatch_style(style)?,
                foreground: foreground.inner,
                background: background.map(|color| color.inner),
            },
        })
    }

    #[getter]
    fn id(&self) -> &str {
        &self.inner.id
    }

    /// The cross-hatch family: `"horizontal"`, `"vertical"`,
    /// `"forward_diagonal"`, `"back_diagonal"`, `"cross"` or
    /// `"diagonal_cross"`.
    #[getter]
    fn style(&self) -> &'static str {
        hatch_style_name(self.inner.style)
    }

    #[getter]
    fn foreground(&self) -> Color {
        Color::from_core(self.inner.foreground)
    }

    #[getter]
    fn background(&self) -> Option<Color> {
        self.inner.background.map(Color::from_core)
    }

    fn __repr__(&self) -> String {
        format!(
            "HatchPatternDef(id={}, style={})",
            str_repr(&self.inner.id),
            str_repr(self.style())
        )
    }
}

/// The provenance rectangle: attribute values in carried textual form.
#[pyclass(name = "BareRect", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct BareRect {
    pub(crate) inner: CoreBareRect,
}

#[pymethods]
impl BareRect {
    /// A provenance rectangle: the `x`, `y`, `width` and `height` attribute
    /// values in their carried textual form, plus the `fill` colour in its
    /// reference hex form.
    #[new]
    #[pyo3(signature = (x, y, width, height, fill))]
    fn new(x: String, y: String, width: String, height: String, fill: String) -> Self {
        Self {
            inner: CoreBareRect {
                x,
                y,
                width,
                height,
                fill,
            },
        }
    }

    #[getter]
    fn x(&self) -> &str {
        &self.inner.x
    }

    #[getter]
    fn y(&self) -> &str {
        &self.inner.y
    }

    #[getter]
    fn width(&self) -> &str {
        &self.inner.width
    }

    #[getter]
    fn height(&self) -> &str {
        &self.inner.height
    }

    #[getter]
    fn fill(&self) -> &str {
        &self.inner.fill
    }

    fn __repr__(&self) -> String {
        format!(
            "BareRect(x={}, y={}, width={}, height={}, fill={})",
            str_repr(&self.inner.x),
            str_repr(&self.inner.y),
            str_repr(&self.inner.width),
            str_repr(&self.inner.height),
            str_repr(&self.inner.fill)
        )
    }
}

fn provenance_kind(provenance: &CoreProvenance) -> &'static str {
    match provenance {
        CoreProvenance::RectText(_) => "rect_text",
        CoreProvenance::StrokeColor(_) => "stroke_color",
        CoreProvenance::Jpeg => "jpeg",
    }
}

/// A drawn run's carried provenance payload.
///
/// `kind` is `"rect_text"`, `"stroke_color"` or `"jpeg"`. `rect` belongs to
/// `"rect_text"` and `color` to `"stroke_color"`; reading a field the kind
/// does not carry raises `AttributeError`.
#[pyclass(name = "Provenance", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Provenance {
    pub(crate) inner: CoreProvenance,
}

#[pymethods]
impl Provenance {
    /// `Provenance.rect_text(rect)` — a rectangle's textual attribute
    /// values plus its reference hex fill.
    #[staticmethod]
    fn rect_text(rect: PyRef<'_, BareRect>) -> Self {
        Self {
            inner: CoreProvenance::RectText(rect.inner.clone()),
        }
    }

    /// `Provenance.stroke_color(color)` — a stroke's resolved colour.
    #[staticmethod]
    fn stroke_color(color: PyRef<'_, Color>) -> Self {
        Self {
            inner: CoreProvenance::StrokeColor(color.inner),
        }
    }

    /// `Provenance.jpeg()` — a JPEG media payload.
    #[staticmethod]
    fn jpeg() -> Self {
        Self {
            inner: CoreProvenance::Jpeg,
        }
    }

    /// `"rect_text"`, `"stroke_color"` or `"jpeg"`.
    #[getter]
    fn kind(&self) -> &'static str {
        provenance_kind(&self.inner)
    }

    /// The `rect` of a `rect_text` provenance.
    #[getter]
    fn rect(&self) -> PyResult<BareRect> {
        match &self.inner {
            CoreProvenance::RectText(rect) => Ok(BareRect {
                inner: rect.clone(),
            }),
            _ => Err(absent(self.kind(), "rect")),
        }
    }

    /// The `color` of a `stroke_color` provenance.
    #[getter]
    fn color(&self) -> PyResult<Color> {
        match &self.inner {
            CoreProvenance::StrokeColor(color) => Ok(Color::from_core(*color)),
            _ => Err(absent(self.kind(), "color")),
        }
    }

    fn __repr__(&self) -> String {
        format!("Provenance(kind={})", str_repr(self.kind()))
    }
}

fn shape_kind_name(kind: &CoreShapeKind) -> &'static str {
    match kind {
        CoreShapeKind::Rect { .. } => "rect",
        CoreShapeKind::RoundedRect { .. } => "rounded_rect",
        CoreShapeKind::Ellipse { .. } => "ellipse",
    }
}

/// The geometry of a drawn shape in output space.
///
/// The Rust `ShapeKind` is flattened into this class: `kind` is `"rect"`,
/// `"rounded_rect"` or `"ellipse"`; the geometry fields are attributes of
/// the matching kind and reading a field the kind does not carry raises
/// `AttributeError`.
#[pyclass(name = "ShapeDraw", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct ShapeDraw {
    pub(crate) inner: CoreShapeDraw,
}

impl ShapeDraw {
    pub(crate) fn from_core(inner: CoreShapeDraw) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl ShapeDraw {
    /// `ShapeDraw.rect(x, y, width, height)` — a rectangle.
    #[staticmethod]
    #[pyo3(signature = (x, y, width, height))]
    fn rect(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self::from_core(CoreShapeDraw {
            kind: CoreShapeKind::Rect {
                x,
                y,
                width,
                height,
            },
        })
    }

    /// `ShapeDraw.rounded_rect(x, y, width, height, rx, ry)` — a rounded
    /// rectangle with corner radii `rx` and `ry`.
    #[staticmethod]
    #[pyo3(signature = (x, y, width, height, rx, ry))]
    fn rounded_rect(x: f64, y: f64, width: f64, height: f64, rx: f64, ry: f64) -> Self {
        Self::from_core(CoreShapeDraw {
            kind: CoreShapeKind::RoundedRect {
                x,
                y,
                width,
                height,
                rx,
                ry,
            },
        })
    }

    /// `ShapeDraw.ellipse(cx, cy, rx, ry)` — an ellipse centred on `(cx, cy)`
    /// with extents `rx` and `ry`.
    #[staticmethod]
    #[pyo3(signature = (cx, cy, rx, ry))]
    fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Self {
        Self::from_core(CoreShapeDraw {
            kind: CoreShapeKind::Ellipse { cx, cy, rx, ry },
        })
    }

    /// The shape kind: `"rect"`, `"rounded_rect"` or `"ellipse"`.
    #[getter]
    fn kind(&self) -> &'static str {
        shape_kind_name(&self.inner.kind)
    }

    /// `x` of `rect` and `rounded_rect`.
    #[getter]
    fn x(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Rect { x, .. } | CoreShapeKind::RoundedRect { x, .. } => Ok(*x),
            _ => Err(absent(self.kind(), "x")),
        }
    }

    /// `y` of `rect` and `rounded_rect`.
    #[getter]
    fn y(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Rect { y, .. } | CoreShapeKind::RoundedRect { y, .. } => Ok(*y),
            _ => Err(absent(self.kind(), "y")),
        }
    }

    /// `width` of `rect` and `rounded_rect`.
    #[getter]
    fn width(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Rect { width, .. } | CoreShapeKind::RoundedRect { width, .. } => {
                Ok(*width)
            }
            _ => Err(absent(self.kind(), "width")),
        }
    }

    /// `height` of `rect` and `rounded_rect`.
    #[getter]
    fn height(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Rect { height, .. } | CoreShapeKind::RoundedRect { height, .. } => {
                Ok(*height)
            }
            _ => Err(absent(self.kind(), "height")),
        }
    }

    /// `rx` of `rounded_rect` and `ellipse`.
    #[getter]
    fn rx(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::RoundedRect { rx, .. } | CoreShapeKind::Ellipse { rx, .. } => Ok(*rx),
            _ => Err(absent(self.kind(), "rx")),
        }
    }

    /// `ry` of `rounded_rect` and `ellipse`.
    #[getter]
    fn ry(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::RoundedRect { ry, .. } | CoreShapeKind::Ellipse { ry, .. } => Ok(*ry),
            _ => Err(absent(self.kind(), "ry")),
        }
    }

    /// `cx` of `ellipse`.
    #[getter]
    fn cx(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Ellipse { cx, .. } => Ok(*cx),
            _ => Err(absent(self.kind(), "cx")),
        }
    }

    /// `cy` of `ellipse`.
    #[getter]
    fn cy(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreShapeKind::Ellipse { cy, .. } => Ok(*cy),
            _ => Err(absent(self.kind(), "cy")),
        }
    }

    fn __repr__(&self) -> String {
        format!("ShapeDraw(kind={})", str_repr(self.kind()))
    }
}

fn figure_paint_name(paint: CoreFigurePaint) -> &'static str {
    match paint {
        CoreFigurePaint::Fill => "fill",
        CoreFigurePaint::Stroke => "stroke",
        CoreFigurePaint::StrokeFill => "stroke_fill",
    }
}

fn parse_figure_paint(value: &str) -> PyResult<CoreFigurePaint> {
    match value.to_ascii_lowercase().as_str() {
        "fill" => Ok(CoreFigurePaint::Fill),
        "stroke" => Ok(CoreFigurePaint::Stroke),
        "stroke_fill" => Ok(CoreFigurePaint::StrokeFill),
        _ => Err(EikogramError::new_err(format!(
            "unknown figure paint {value:?} (expected 'fill', 'stroke' or 'stroke_fill')"
        ))),
    }
}

fn path_program_kind(program: &CorePathProgram) -> &'static str {
    match program {
        CorePathProgram::Polygon => "polygon",
        CorePathProgram::Polyline => "polyline",
        CorePathProgram::CurvesPerContour => "curves_per_contour",
        CorePathProgram::LineFromCurrent => "line_from_current",
        CorePathProgram::CurveFromCurrent => "curve_from_current",
        CorePathProgram::MultiContour { .. } => "multi_contour",
        CorePathProgram::Figure { .. } => "figure",
        CorePathProgram::Segments => "segments",
        CorePathProgram::Blit { .. } => "blit",
        CorePathProgram::PolyBezier { .. } => "poly_bezier",
        CorePathProgram::Circular(_) => "circular",
    }
}

/// The drawing program a resolved path run expresses: one value per
/// distinct record sequence a lowering emits.
///
/// `kind` is `"polygon"`, `"polyline"`, `"curves_per_contour"`,
/// `"line_from_current"`, `"curve_from_current"`, `"multi_contour"`,
/// `"figure"`, `"segments"`, `"blit"`, `"poly_bezier"` or `"circular"`.
/// The payload fields are attributes of the matching kind; reading a field
/// the kind does not carry raises `AttributeError`.
#[pyclass(name = "PathProgram", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PathProgram {
    pub(crate) inner: CorePathProgram,
}

impl PathProgram {
    pub(crate) fn from_core(inner: CorePathProgram) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PathProgram {
    /// `PathProgram.polygon()` — one closed contour region.
    #[staticmethod]
    fn polygon() -> Self {
        Self::from_core(CorePathProgram::Polygon)
    }

    /// `PathProgram.polyline()` — one open contour run.
    #[staticmethod]
    fn polyline() -> Self {
        Self::from_core(CorePathProgram::Polyline)
    }

    /// `PathProgram.curves_per_contour()` — cubic contours, each drawn
    /// after an explicit current-position move.
    #[staticmethod]
    fn curves_per_contour() -> Self {
        Self::from_core(CorePathProgram::CurvesPerContour)
    }

    /// `PathProgram.line_from_current()` — a line run continued from the
    /// carried current position.
    #[staticmethod]
    fn line_from_current() -> Self {
        Self::from_core(CorePathProgram::LineFromCurrent)
    }

    /// `PathProgram.curve_from_current()` — a cubic run continued from the
    /// carried current position.
    #[staticmethod]
    fn curve_from_current() -> Self {
        Self::from_core(CorePathProgram::CurveFromCurrent)
    }

    /// `PathProgram.multi_contour(closed)` — a multi-contour region run.
    #[staticmethod]
    fn multi_contour(closed: bool) -> Self {
        Self::from_core(CorePathProgram::MultiContour { closed })
    }

    /// `PathProgram.figure(paint, pending=False, closed_regions=False)` — a
    /// deferred figure set painted by a closing action. `paint` is `"fill"`,
    /// `"stroke"` or `"stroke_fill"`.
    #[staticmethod]
    #[pyo3(signature = (paint, pending = false, closed_regions = false))]
    fn figure(paint: &str, pending: bool, closed_regions: bool) -> PyResult<Self> {
        Ok(Self::from_core(CorePathProgram::Figure {
            paint: parse_figure_paint(paint)?,
            pending,
            closed_regions,
        }))
    }

    /// `PathProgram.segments()` — absolute segments, each from its own move.
    #[staticmethod]
    fn segments() -> Self {
        Self::from_core(CorePathProgram::Segments)
    }

    /// `PathProgram.blit(extent)` — a solid rectangle painted directly.
    #[staticmethod]
    fn blit(extent: PyRef<'_, DevicePoint>) -> Self {
        Self::from_core(CorePathProgram::Blit {
            extent: extent.inner,
        })
    }

    /// `PathProgram.poly_bezier(prefix=None)` — cubic contours in one
    /// poly-cubic record, after an optional current-position move.
    #[staticmethod]
    #[pyo3(signature = (prefix = None))]
    fn poly_bezier(prefix: Option<PyRef<'_, DevicePoint>>) -> Self {
        Self::from_core(CorePathProgram::PolyBezier {
            prefix: prefix.map(|point| point.inner),
        })
    }

    /// `PathProgram.circular(arc_form)` — a native circular arc form, fully
    /// resolved in device units.
    #[staticmethod]
    fn circular(arc_form: PyRef<'_, ArcForm>) -> Self {
        Self::from_core(CorePathProgram::Circular(arc_form.inner))
    }

    /// The program kind.
    #[getter]
    fn kind(&self) -> &'static str {
        path_program_kind(&self.inner)
    }

    /// The `closed` flag of a `multi_contour` program.
    #[getter]
    fn closed(&self) -> PyResult<bool> {
        match &self.inner {
            CorePathProgram::MultiContour { closed } => Ok(*closed),
            _ => Err(absent(self.kind(), "closed")),
        }
    }

    /// The closing painting action of a `figure` program: `"fill"`,
    /// `"stroke"` or `"stroke_fill"`.
    #[getter]
    fn paint(&self) -> PyResult<&'static str> {
        match &self.inner {
            CorePathProgram::Figure { paint, .. } => Ok(figure_paint_name(*paint)),
            _ => Err(absent(self.kind(), "paint")),
        }
    }

    /// Whether a `figure` program leaves its figure unpainted.
    #[getter]
    fn pending(&self) -> PyResult<bool> {
        match &self.inner {
            CorePathProgram::Figure { pending, .. } => Ok(*pending),
            _ => Err(absent(self.kind(), "pending")),
        }
    }

    /// Whether a `figure` program carries its contours as one multi-contour
    /// region inside the figure.
    #[getter]
    fn closed_regions(&self) -> PyResult<bool> {
        match &self.inner {
            CorePathProgram::Figure { closed_regions, .. } => Ok(*closed_regions),
            _ => Err(absent(self.kind(), "closed_regions")),
        }
    }

    /// The blit `extent` of a `blit` program.
    #[getter]
    fn extent(&self) -> PyResult<DevicePoint> {
        match &self.inner {
            CorePathProgram::Blit { extent } => Ok(DevicePoint::from_core(*extent)),
            _ => Err(absent(self.kind(), "extent")),
        }
    }

    /// The optional current-position `prefix` of a `poly_bezier` program.
    #[getter]
    fn prefix(&self) -> PyResult<Option<DevicePoint>> {
        match &self.inner {
            CorePathProgram::PolyBezier { prefix } => Ok(prefix.map(DevicePoint::from_core)),
            _ => Err(absent(self.kind(), "prefix")),
        }
    }

    /// The `arc_form` of a `circular` program.
    #[getter]
    fn arc_form(&self) -> PyResult<ArcForm> {
        match &self.inner {
            CorePathProgram::Circular(arc_form) => Ok(ArcForm { inner: *arc_form }),
            _ => Err(absent(self.kind(), "arc_form")),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "PathProgram(kind={})",
            str_repr(path_program_kind(&self.inner))
        )
    }
}

fn arc_kind_name(kind: CoreArcKind) -> &'static str {
    match kind {
        CoreArcKind::Arc => "arc",
        CoreArcKind::Chord => "chord",
        CoreArcKind::Pie => "pie",
    }
}

fn parse_arc_kind(value: &str) -> PyResult<CoreArcKind> {
    match value.to_ascii_lowercase().as_str() {
        "arc" => Ok(CoreArcKind::Arc),
        "chord" => Ok(CoreArcKind::Chord),
        "pie" => Ok(CoreArcKind::Pie),
        _ => Err(EikogramError::new_err(format!(
            "unknown arc kind {value:?} (expected 'arc', 'chord' or 'pie')"
        ))),
    }
}

/// A native circular arc form, resolved in device units.
#[pyclass(name = "ArcForm", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct ArcForm {
    pub(crate) inner: CoreArcForm,
}

#[pymethods]
impl ArcForm {
    /// A native circular arc form: the arc `kind` (`"arc"`, `"chord"` or
    /// `"pie"`), the sweep `clockwise` flag, the entry and exit moves
    /// (`prefix`, `finish`), the device-space `arc_box`, and the endpoint
    /// radials (`start`, `end`).
    #[new]
    #[pyo3(signature = (kind, clockwise, prefix, finish, arc_box, start, end))]
    fn new(
        kind: &str,
        clockwise: bool,
        prefix: PyRef<'_, DevicePoint>,
        finish: PyRef<'_, DevicePoint>,
        arc_box: PyRef<'_, DeviceRect>,
        start: PyRef<'_, DevicePoint>,
        end: PyRef<'_, DevicePoint>,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: CoreArcForm {
                kind: parse_arc_kind(kind)?,
                clockwise,
                prefix: prefix.inner,
                finish: finish.inner,
                arc_box: arc_box.inner,
                start: start.inner,
                end: end.inner,
            },
        })
    }

    /// The arc family: `"arc"`, `"chord"` or `"pie"`.
    #[getter]
    fn kind(&self) -> &'static str {
        arc_kind_name(self.inner.kind)
    }

    /// Whether the sweep runs clockwise.
    #[getter]
    fn clockwise(&self) -> bool {
        self.inner.clockwise
    }

    #[getter]
    fn prefix(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.prefix)
    }

    #[getter]
    fn finish(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.finish)
    }

    #[getter]
    fn arc_box(&self) -> DeviceRect {
        DeviceRect::from_core(self.inner.arc_box)
    }

    #[getter]
    fn start(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.start)
    }

    #[getter]
    fn end(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.end)
    }

    fn __repr__(&self) -> String {
        format!(
            "ArcForm(kind={}, clockwise={})",
            str_repr(self.kind()),
            py_bool(self.inner.clockwise)
        )
    }
}

/// Path geometry plus its authoring arrangement and, when resolved, the
/// drawing program the geometry expresses.
#[pyclass(name = "PathDraw", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PathDraw {
    pub(crate) inner: CorePathDraw,
}

#[pymethods]
impl PathDraw {
    /// A drawn path: its `geometry` and the optional drawing `program`.
    #[new]
    #[pyo3(signature = (geometry, program = None))]
    fn new(geometry: PyRef<'_, PathGeometry>, program: Option<PyRef<'_, PathProgram>>) -> Self {
        Self {
            inner: CorePathDraw {
                geometry: geometry.inner.clone(),
                program: program.map(|program| program.inner),
            },
        }
    }

    #[getter]
    fn geometry(&self) -> PathGeometry {
        PathGeometry::from_core(self.inner.geometry.clone())
    }

    #[getter]
    fn program(&self) -> Option<PathProgram> {
        self.inner.program.map(PathProgram::from_core)
    }

    fn __repr__(&self) -> String {
        format!(
            "PathDraw(segments={}, program={})",
            self.inner.geometry.segments.len(),
            py_bool(self.inner.program.is_some())
        )
    }
}

fn image_arrangement_kind(arrangement: &CoreImageArrangement) -> &'static str {
    match arrangement {
        CoreImageArrangement::Calibrated { .. } => "calibrated",
        CoreImageArrangement::Placed { .. } => "placed",
        CoreImageArrangement::BodyBounds { .. } => "body_bounds",
        CoreImageArrangement::Device { .. } => "device",
    }
}

/// A placed embedded image: the raster payload plus its resolved placement.
///
/// The Rust `ImageArrangement` is flattened into this class: `kind` is
/// `"calibrated"`, `"placed"`, `"body_bounds"` or `"device"`. The placement
/// fields are attributes of the matching kind; reading a field the kind
/// does not carry raises `AttributeError`.
#[pyclass(name = "ImageDraw", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct ImageDraw {
    pub(crate) inner: CoreImageDraw,
}

impl ImageDraw {
    pub(crate) fn from_core(inner: CoreImageDraw) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl ImageDraw {
    /// `ImageDraw.calibrated(raster, width, height, x, y)` — the calibrated
    /// family: `width`, `height`, `x`, `y` in mapped output units.
    #[staticmethod]
    #[pyo3(signature = (raster, width, height, x, y))]
    fn calibrated(raster: PyRef<'_, Raster>, width: f64, height: f64, x: f64, y: f64) -> Self {
        Self::from_core(CoreImageDraw {
            raster: raster.inner.clone(),
            arrangement: CoreImageArrangement::Calibrated {
                width,
                height,
                x,
                y,
            },
        })
    }

    /// `ImageDraw.placed(raster, x, y, width, height)` — the placed family:
    /// `x`, `y`, `width`, `height` as authored floats.
    #[staticmethod]
    #[pyo3(signature = (raster, x, y, width, height))]
    fn placed(raster: PyRef<'_, Raster>, x: f64, y: f64, width: f64, height: f64) -> Self {
        Self::from_core(CoreImageDraw {
            raster: raster.inner.clone(),
            arrangement: CoreImageArrangement::Placed {
                x,
                y,
                width,
                height,
            },
        })
    }

    /// `ImageDraw.body_bounds(raster, x, y, width, height)` — the
    /// region-bounds family: integer `x`/`width`/`height` from the carried
    /// region, and the float mapped `y`.
    #[staticmethod]
    #[pyo3(signature = (raster, x, y, width, height))]
    fn body_bounds(raster: PyRef<'_, Raster>, x: i64, y: f64, width: i64, height: i64) -> Self {
        Self::from_core(CoreImageDraw {
            raster: raster.inner.clone(),
            arrangement: CoreImageArrangement::BodyBounds {
                x,
                y,
                width,
                height,
            },
        })
    }

    /// `ImageDraw.device(raster, bounds, destination, extent)` — the
    /// device-resolved family: the source rectangle, destination point, and
    /// destination extent, all final device values.
    #[staticmethod]
    fn device(
        raster: PyRef<'_, Raster>,
        bounds: PyRef<'_, DeviceRect>,
        destination: PyRef<'_, DevicePoint>,
        extent: PyRef<'_, DevicePoint>,
    ) -> Self {
        Self::from_core(CoreImageDraw {
            raster: raster.inner.clone(),
            arrangement: CoreImageArrangement::Device {
                bounds: bounds.inner,
                destination: destination.inner,
                extent: extent.inner,
            },
        })
    }

    /// The image placement family: `"calibrated"`, `"placed"`,
    /// `"body_bounds"` or `"device"`.
    #[getter]
    fn kind(&self) -> &'static str {
        image_arrangement_kind(&self.inner.arrangement)
    }

    /// The raster payload and format.
    #[getter]
    fn raster(&self) -> Raster {
        Raster::from_core(self.inner.raster.clone())
    }

    /// `x` of `calibrated`, `placed` and `body_bounds`.
    #[getter]
    fn x(&self) -> PyResult<f64> {
        match &self.inner.arrangement {
            CoreImageArrangement::Calibrated { x, .. } | CoreImageArrangement::Placed { x, .. } => {
                Ok(*x)
            }
            CoreImageArrangement::BodyBounds { x, .. } => Ok(*x as f64),
            CoreImageArrangement::Device { .. } => Err(absent(self.kind(), "x")),
        }
    }

    /// `y` of `calibrated`, `placed` and `body_bounds`.
    #[getter]
    fn y(&self) -> PyResult<f64> {
        match &self.inner.arrangement {
            CoreImageArrangement::Calibrated { y, .. } | CoreImageArrangement::Placed { y, .. } => {
                Ok(*y)
            }
            CoreImageArrangement::BodyBounds { y, .. } => Ok(*y),
            CoreImageArrangement::Device { .. } => Err(absent(self.kind(), "y")),
        }
    }

    /// `width` of `calibrated`, `placed` and `body_bounds`.
    #[getter]
    fn width(&self) -> PyResult<f64> {
        match &self.inner.arrangement {
            CoreImageArrangement::Calibrated { width, .. }
            | CoreImageArrangement::Placed { width, .. } => Ok(*width),
            CoreImageArrangement::BodyBounds { width, .. } => Ok(*width as f64),
            CoreImageArrangement::Device { .. } => Err(absent(self.kind(), "width")),
        }
    }

    /// `height` of `calibrated`, `placed` and `body_bounds`.
    #[getter]
    fn height(&self) -> PyResult<f64> {
        match &self.inner.arrangement {
            CoreImageArrangement::Calibrated { height, .. }
            | CoreImageArrangement::Placed { height, .. } => Ok(*height),
            CoreImageArrangement::BodyBounds { height, .. } => Ok(*height as f64),
            CoreImageArrangement::Device { .. } => Err(absent(self.kind(), "height")),
        }
    }

    /// The source `bounds` of a `device` placement.
    #[getter]
    fn bounds(&self) -> PyResult<DeviceRect> {
        match &self.inner.arrangement {
            CoreImageArrangement::Device { bounds, .. } => Ok(DeviceRect::from_core(*bounds)),
            _ => Err(absent(self.kind(), "bounds")),
        }
    }

    /// The `destination` point of a `device` placement.
    #[getter]
    fn destination(&self) -> PyResult<DevicePoint> {
        match &self.inner.arrangement {
            CoreImageArrangement::Device { destination, .. } => {
                Ok(DevicePoint::from_core(*destination))
            }
            _ => Err(absent(self.kind(), "destination")),
        }
    }

    /// The `extent` of a `device` placement.
    #[getter]
    fn extent(&self) -> PyResult<DevicePoint> {
        match &self.inner.arrangement {
            CoreImageArrangement::Device { extent, .. } => Ok(DevicePoint::from_core(*extent)),
            _ => Err(absent(self.kind(), "extent")),
        }
    }

    fn __repr__(&self) -> String {
        format!("ImageDraw(kind={})", str_repr(self.kind()))
    }
}

fn draw_body_kind(body: &CoreDrawBody) -> &'static str {
    match body {
        CoreDrawBody::Shape(_) => "shape",
        CoreDrawBody::Path(_) => "path",
        CoreDrawBody::Text(_) => "text",
        CoreDrawBody::Image(_) => "image",
        CoreDrawBody::BareRect(_) => "bare_rect",
    }
}

/// The drawn geometry of a run: `"shape"`, `"path"`, `"text"`, `"image"` or
/// `"bare_rect"`.
///
/// The payload fields are attributes of the matching kind; reading a field
/// the kind does not carry raises `AttributeError`.
#[pyclass(name = "DrawBody", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DrawBody {
    pub(crate) inner: CoreDrawBody,
}

impl DrawBody {
    pub(crate) fn from_core(inner: CoreDrawBody) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl DrawBody {
    /// `DrawBody.from_shape(shape)` — a drawn shape body.
    #[staticmethod]
    fn from_shape(shape: PyRef<'_, ShapeDraw>) -> Self {
        Self::from_core(CoreDrawBody::Shape(shape.inner.clone()))
    }

    /// `DrawBody.from_path(path)` — a drawn path body.
    #[staticmethod]
    fn from_path(path: PyRef<'_, PathDraw>) -> Self {
        Self::from_core(CoreDrawBody::Path(path.inner.clone()))
    }

    /// `DrawBody.from_text(text)` — a drawn text body.
    #[staticmethod]
    fn from_text(text: PyRef<'_, TextDraw>) -> Self {
        Self::from_core(CoreDrawBody::Text(text.inner.clone()))
    }

    /// `DrawBody.from_image(image)` — a placed embedded image body.
    #[staticmethod]
    fn from_image(image: PyRef<'_, ImageDraw>) -> Self {
        Self::from_core(CoreDrawBody::Image(image.inner.clone()))
    }

    /// `DrawBody.from_bare_rect(rect)` — a provenance bare-rectangle body.
    #[staticmethod]
    fn from_bare_rect(rect: PyRef<'_, BareRect>) -> Self {
        Self::from_core(CoreDrawBody::BareRect(rect.inner.clone()))
    }

    /// The body kind.
    #[getter]
    fn kind(&self) -> &'static str {
        draw_body_kind(&self.inner)
    }

    /// The `shape` of a `shape` body.
    #[getter]
    fn shape(&self) -> PyResult<ShapeDraw> {
        match &self.inner {
            CoreDrawBody::Shape(shape) => Ok(ShapeDraw::from_core(shape.clone())),
            _ => Err(absent(self.kind(), "shape")),
        }
    }

    /// The `path` of a `path` body.
    #[getter]
    fn path(&self) -> PyResult<PathDraw> {
        match &self.inner {
            CoreDrawBody::Path(path) => Ok(PathDraw {
                inner: path.clone(),
            }),
            _ => Err(absent(self.kind(), "path")),
        }
    }

    /// The `text` run of a `text` body.
    #[getter]
    fn text(&self) -> PyResult<TextDraw> {
        match &self.inner {
            CoreDrawBody::Text(text) => Ok(TextDraw {
                inner: text.clone(),
            }),
            _ => Err(absent(self.kind(), "text")),
        }
    }

    /// The `image` draw of an `image` body.
    #[getter]
    fn image(&self) -> PyResult<ImageDraw> {
        match &self.inner {
            CoreDrawBody::Image(image) => Ok(ImageDraw::from_core(image.clone())),
            _ => Err(absent(self.kind(), "image")),
        }
    }

    /// The provenance `bare_rect` of a `bare_rect` body.
    #[getter]
    fn bare_rect(&self) -> PyResult<BareRect> {
        match &self.inner {
            CoreDrawBody::BareRect(rect) => Ok(BareRect {
                inner: rect.clone(),
            }),
            _ => Err(absent(self.kind(), "bare_rect")),
        }
    }

    fn __repr__(&self) -> String {
        format!("DrawBody(kind={})", str_repr(self.kind()))
    }
}

/// A drawn run: geometry, paint and the authoring arrangement, plus the
/// run's resolved lowering facts (origin, scale override, clip bracket,
/// clip join, world transform, provenance, and device paint).
///
/// The constructor defaults are the Rust `Draw::default()`: an empty paint,
/// the `region_fill_first` arrangement, a zero-size rectangle shape, and
/// every optional fact absent.
#[pyclass(name = "Draw", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Draw {
    pub(crate) inner: CoreDraw,
}

#[pymethods]
impl Draw {
    /// A drawn run from its paint, arrangement, body, and optional lowering
    /// facts.
    #[new]
    #[pyo3(signature = (paint = None, arrangement = None, body = None, origin = None, scale = None, clip_bracket = None, clip_join = false, world_transform = None, provenance = None, device_paint = None))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        paint: Option<PyRef<'_, PathPaint>>,
        arrangement: Option<PyRef<'_, Arrangement>>,
        body: Option<PyRef<'_, DrawBody>>,
        origin: Option<PyRef<'_, DevicePoint>>,
        scale: Option<u64>,
        clip_bracket: Option<PyRef<'_, DeviceRect>>,
        clip_join: bool,
        world_transform: Option<PyRef<'_, Matrix>>,
        provenance: Option<PyRef<'_, Provenance>>,
        device_paint: Option<PyRef<'_, DevicePaint>>,
    ) -> Self {
        let default = CoreDraw::default();
        Self {
            inner: CoreDraw {
                paint: paint
                    .map(|paint| paint.inner.clone())
                    .unwrap_or(default.paint),
                arrangement: arrangement
                    .map(|arrangement| arrangement.inner)
                    .unwrap_or(default.arrangement),
                body: body.map(|body| body.inner.clone()).unwrap_or(default.body),
                origin: origin.map(|origin| origin.inner),
                scale,
                clip_bracket: clip_bracket.map(|rect| rect.inner),
                clip_join,
                world_transform: world_transform.map(|matrix| matrix.inner),
                provenance: provenance.map(|provenance| provenance.inner.clone()),
                device_paint: device_paint.map(|paint| paint.inner.clone()),
            },
        }
    }

    /// The run's paint: fill, stroke and clip reference.
    #[getter]
    fn paint(&self) -> PathPaint {
        PathPaint::from_core(self.inner.paint.clone())
    }

    /// How the paint attaches to the geometry.
    #[getter]
    fn arrangement(&self) -> Arrangement {
        Arrangement::from_core(self.inner.arrangement)
    }

    /// The drawn geometry.
    #[getter]
    fn body(&self) -> DrawBody {
        DrawBody::from_core(self.inner.body.clone())
    }

    /// The device-space local origin the run's coordinates are relative to.
    #[getter]
    fn origin(&self) -> Option<DevicePoint> {
        self.inner.origin.map(DevicePoint::from_core)
    }

    /// The run's device-unit scale override, if any.
    #[getter]
    fn scale(&self) -> Option<u64> {
        self.inner.scale
    }

    /// The rectangular clip bracket wrapped around this run alone, if any.
    #[getter]
    fn clip_bracket(&self) -> Option<DeviceRect> {
        self.inner.clip_bracket.map(DeviceRect::from_core)
    }

    /// Whether the run joins the previous run's clip bracket.
    #[getter]
    fn clip_join(&self) -> bool {
        self.inner.clip_join
    }

    /// The world transform the run applies to its own geometry, if any.
    #[getter]
    fn world_transform(&self) -> Option<Matrix> {
        self.inner
            .world_transform
            .map(|matrix| Matrix { inner: matrix })
    }

    /// The run's carried provenance payload, if any.
    #[getter]
    fn provenance(&self) -> Option<Provenance> {
        self.inner
            .provenance
            .clone()
            .map(|provenance| Provenance { inner: provenance })
    }

    /// The run's resolved device paint, if any.
    #[getter]
    fn device_paint(&self) -> Option<DevicePaint> {
        self.inner.device_paint.clone().map(DevicePaint::from_core)
    }

    fn __repr__(&self) -> String {
        format!("Draw(body={})", str_repr(draw_body_kind(&self.inner.body)))
    }
}

/// One display-list item.
///
/// `kind` is `"group_open"`, `"group_close"`, `"state_push"`, `"state_pop"`,
/// `"define_clip"`, `"define_raster_pattern"`, `"define_hatch_pattern"`,
/// `"clip_rectangle"`, `"clip_reset"`, `"clip_from_path"` or `"draw"`. The
/// payload fields are attributes of the matching kind; reading a field the
/// kind does not carry raises `AttributeError`.
#[pyclass(name = "Item", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Item {
    pub(crate) inner: CoreItem,
}

impl Item {
    pub(crate) fn from_core(inner: CoreItem) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Item {
    /// `Item.group_open(transform)` — open a transform group; all content
    /// until the matching `group_close()` is transformed.
    #[staticmethod]
    fn group_open(transform: PyRef<'_, Matrix>) -> Self {
        Self::from_core(CoreItem::GroupOpen {
            transform: transform.inner,
        })
    }

    /// `Item.group_close()` — close the innermost open transform group.
    #[staticmethod]
    fn group_close() -> Self {
        Self::from_core(CoreItem::GroupClose)
    }

    /// `Item.state_push()` — push the canvas state (no transform change).
    #[staticmethod]
    fn state_push() -> Self {
        Self::from_core(CoreItem::StatePush)
    }

    /// `Item.state_pop()` — pop the innermost pushed canvas state.
    #[staticmethod]
    fn state_pop() -> Self {
        Self::from_core(CoreItem::StatePop)
    }

    /// `Item.define_clip(clip)` — define a clip: an id plus the clip shape.
    #[staticmethod]
    fn define_clip(clip: PyRef<'_, ClipDef>) -> Self {
        Self::from_core(CoreItem::DefineClip(clip.inner.clone()))
    }

    /// `Item.define_raster_pattern(pattern)` — define a raster pattern.
    #[staticmethod]
    fn define_raster_pattern(pattern: PyRef<'_, RasterPatternDef>) -> Self {
        Self::from_core(CoreItem::DefineRasterPattern(pattern.inner.clone()))
    }

    /// `Item.define_hatch_pattern(pattern)` — define a hatch pattern.
    #[staticmethod]
    fn define_hatch_pattern(pattern: PyRef<'_, HatchPatternDef>) -> Self {
        Self::from_core(CoreItem::DefineHatchPattern(pattern.inner.clone()))
    }

    /// `Item.clip_rectangle(rect)` — intersect the canvas clip with a
    /// device-space rectangle.
    #[staticmethod]
    fn clip_rectangle(rect: PyRef<'_, DeviceRect>) -> Self {
        Self::from_core(CoreItem::ClipRectangle(rect.inner))
    }

    /// `Item.clip_reset()` — reset the canvas clip to the default region.
    #[staticmethod]
    fn clip_reset() -> Self {
        Self::from_core(CoreItem::ClipReset)
    }

    /// `Item.clip_from_path()` — select the current drawing path as the
    /// canvas clip.
    #[staticmethod]
    fn clip_from_path() -> Self {
        Self::from_core(CoreItem::ClipFromPath)
    }

    /// `Item.from_draw(draw)` — a drawn run (the Rust `Item::Draw`).
    #[staticmethod]
    fn from_draw(draw: PyRef<'_, Draw>) -> Self {
        Self::from_core(CoreItem::Draw(draw.inner.clone()))
    }

    /// The item kind.
    #[getter]
    fn kind(&self) -> &'static str {
        match &self.inner {
            CoreItem::GroupOpen { .. } => "group_open",
            CoreItem::GroupClose => "group_close",
            CoreItem::StatePush => "state_push",
            CoreItem::StatePop => "state_pop",
            CoreItem::DefineClip(_) => "define_clip",
            CoreItem::DefineRasterPattern(_) => "define_raster_pattern",
            CoreItem::DefineHatchPattern(_) => "define_hatch_pattern",
            CoreItem::ClipRectangle(_) => "clip_rectangle",
            CoreItem::ClipReset => "clip_reset",
            CoreItem::ClipFromPath => "clip_from_path",
            CoreItem::Draw(_) => "draw",
        }
    }

    /// The `transform` of a `group_open` item.
    #[getter]
    fn transform(&self) -> PyResult<Matrix> {
        match &self.inner {
            CoreItem::GroupOpen { transform } => Ok(Matrix { inner: *transform }),
            _ => Err(absent(self.kind(), "transform")),
        }
    }

    /// The clip definition of a `define_clip` item.
    #[getter]
    fn clip(&self) -> PyResult<ClipDef> {
        match &self.inner {
            CoreItem::DefineClip(clip) => Ok(ClipDef {
                inner: clip.clone(),
            }),
            _ => Err(absent(self.kind(), "clip")),
        }
    }

    /// The raster pattern definition of a `define_raster_pattern` item.
    #[getter]
    fn raster_pattern(&self) -> PyResult<RasterPatternDef> {
        match &self.inner {
            CoreItem::DefineRasterPattern(pattern) => Ok(RasterPatternDef {
                inner: pattern.clone(),
            }),
            _ => Err(absent(self.kind(), "raster_pattern")),
        }
    }

    /// The hatch pattern definition of a `define_hatch_pattern` item.
    #[getter]
    fn hatch_pattern(&self) -> PyResult<HatchPatternDef> {
        match &self.inner {
            CoreItem::DefineHatchPattern(pattern) => Ok(HatchPatternDef {
                inner: pattern.clone(),
            }),
            _ => Err(absent(self.kind(), "hatch_pattern")),
        }
    }

    /// The device rectangle of a `clip_rectangle` item.
    #[getter]
    fn rect(&self) -> PyResult<DeviceRect> {
        match &self.inner {
            CoreItem::ClipRectangle(rect) => Ok(DeviceRect::from_core(*rect)),
            _ => Err(absent(self.kind(), "rect")),
        }
    }

    /// The drawn run of a `draw` item.
    #[getter]
    fn draw(&self) -> PyResult<Draw> {
        match &self.inner {
            CoreItem::Draw(draw) => Ok(Draw {
                inner: draw.clone(),
            }),
            _ => Err(absent(self.kind(), "draw")),
        }
    }

    fn __repr__(&self) -> String {
        format!("Item(kind={})", str_repr(self.kind()))
    }
}

/// The drawing: canvas plus ordered display list.
///
/// Mutable: `push(item)` and `extend(items)` append display-list items
/// (the Rust `Drawing::items` vector). `items` returns a fresh list of the
/// current items.
#[pyclass(name = "Drawing", module = "eikogram", eq)]
#[derive(Clone, PartialEq)]
pub struct Drawing {
    pub(crate) inner: CoreDrawing,
}

#[pymethods]
impl Drawing {
    /// A drawing on the given `canvas`, with the given display-list `items`
    /// (empty by default; the Rust `Drawing::new`).
    #[new]
    #[pyo3(signature = (canvas, items = None))]
    fn new(canvas: PyRef<'_, Canvas>, items: Option<Vec<PyRef<'_, Item>>>) -> Self {
        let mut inner = CoreDrawing::new(canvas.inner.clone());
        if let Some(items) = items {
            inner.items = items.iter().map(|item| item.inner.clone()).collect();
        }
        Self { inner }
    }

    /// The drawing canvas: output dimensions and the preamble anchor.
    #[getter]
    fn canvas(&self) -> Canvas {
        Canvas {
            inner: self.inner.canvas.clone(),
        }
    }

    /// The ordered display list: transform groups, definitions, clips and
    /// drawn runs.
    #[getter]
    fn items(&self) -> Vec<Item> {
        self.inner
            .items
            .iter()
            .cloned()
            .map(Item::from_core)
            .collect()
    }

    /// Append one display-list item.
    fn push(&mut self, item: PyRef<'_, Item>) {
        self.inner.items.push(item.inner.clone());
    }

    /// Append several display-list items.
    fn extend(&mut self, items: Vec<PyRef<'_, Item>>) {
        self.inner
            .items
            .extend(items.iter().map(|item| item.inner.clone()));
    }

    fn __len__(&self) -> usize {
        self.inner.items.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "Drawing(canvas=Canvas(width={:?}, height={:?}), items={})",
            self.inner.canvas.width,
            self.inner.canvas.height,
            self.inner.items.len()
        )
    }
}
