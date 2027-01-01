//! Python wrappers for the Drawing Model painting vocabulary: colours,
//! fills, strokes, gradients, resolved device paint, and the arrangement a
//! drawn shape's paint attaches to its geometry with.

use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;
use pyo3::types::PyAny;

use ::eikogram::{
    Arrangement as CoreArrangement, Color as CoreColor, Dash as CoreDash,
    DeviceBrush as CoreDeviceBrush, DevicePaint as CoreDevicePaint, DevicePen as CoreDevicePen,
    Fill as CoreFill, FillStyle as CoreFillStyle, Gradient as CoreGradient,
    GradientKind as CoreGradientKind, GradientPoint as CoreGradientPoint,
    GradientSpread as CoreGradientSpread, GradientStop as CoreGradientStop,
    GradientUnits as CoreGradientUnits, LineCap as CoreLineCap, LineJoin as CoreLineJoin,
    PathPaint as CorePathPaint, Stroke as CoreStroke, Width as CoreWidth,
};

use crate::drawing::DevicePoint;
use crate::geometry::Matrix;
use crate::{opt_float_repr, py_bool, str_repr, EikogramError};

fn absent(kind: &str, field: &str) -> PyErr {
    PyAttributeError::new_err(format!("{kind} has no attribute {field:?}"))
}

fn channel(value: i64, name: &str) -> PyResult<u8> {
    u8::try_from(value).map_err(|_| {
        EikogramError::new_err(format!(
            "colour component {name}={value} is outside 0..=255"
        ))
    })
}

fn color_repr(color: &CoreColor) -> String {
    format!(
        "Color(red={}, green={}, blue={})",
        color.red, color.green, color.blue
    )
}

/// An opaque sRGB colour carried channel-wise. Alpha is carried by the
/// paint (the fill's, stroke's, or gradient stop's opacity), never by the
/// colour.
#[pyclass(name = "Color", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Color {
    pub(crate) inner: CoreColor,
}

impl Color {
    pub(crate) fn from_core(inner: CoreColor) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Color {
    /// Build a colour from its `red`, `green` and `blue` channels (0-255).
    #[new]
    fn new(red: i64, green: i64, blue: i64) -> PyResult<Self> {
        Ok(Self {
            inner: CoreColor::new(
                channel(red, "red")?,
                channel(green, "green")?,
                channel(blue, "blue")?,
            ),
        })
    }

    /// `Color.black()` — `(0, 0, 0)`.
    #[staticmethod]
    fn black() -> Self {
        Self {
            inner: CoreColor::black(),
        }
    }

    /// `Color.white()` — `(255, 255, 255)`.
    #[staticmethod]
    fn white() -> Self {
        Self {
            inner: CoreColor::white(),
        }
    }

    /// The red channel (0-255).
    #[getter]
    fn red(&self) -> u8 {
        self.inner.red
    }

    /// The green channel (0-255).
    #[getter]
    fn green(&self) -> u8 {
        self.inner.green
    }

    /// The blue channel (0-255).
    #[getter]
    fn blue(&self) -> u8 {
        self.inner.blue
    }

    fn __repr__(&self) -> String {
        color_repr(&self.inner)
    }
}

/// A 2D point in a gradient's coordinate space (units carried by the
/// gradient).
#[pyclass(name = "GradientPoint", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct GradientPoint {
    pub(crate) inner: CoreGradientPoint,
}

#[pymethods]
impl GradientPoint {
    #[new]
    fn new(x: f64, y: f64) -> Self {
        Self {
            inner: CoreGradientPoint::new(x, y),
        }
    }

    /// The x coordinate.
    #[getter]
    fn x(&self) -> f64 {
        self.inner.x
    }

    /// The y coordinate.
    #[getter]
    fn y(&self) -> f64 {
        self.inner.y
    }

    fn __repr__(&self) -> String {
        format!("GradientPoint(x={:?}, y={:?})", self.inner.x, self.inner.y)
    }
}

/// One gradient colour stop: a position along the gradient (`0.0..=1.0`)
/// and the stop's colour with its alpha (`0.0..=1.0`, `1.0` fully opaque).
#[pyclass(name = "GradientStop", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct GradientStop {
    pub(crate) inner: CoreGradientStop,
}

#[pymethods]
impl GradientStop {
    /// A stop at the given offset, colour, and alpha (alpha defaults to
    /// `1.0`, fully opaque).
    #[new]
    #[pyo3(signature = (offset, color, alpha = 1.0))]
    fn new(offset: f64, color: PyRef<'_, Color>, alpha: f32) -> Self {
        Self {
            inner: CoreGradientStop::new(offset, color.inner, alpha),
        }
    }

    /// `GradientStop.opaque(offset, color)` — an opaque stop at the given
    /// offset.
    #[staticmethod]
    fn opaque(offset: f64, color: PyRef<'_, Color>) -> Self {
        Self {
            inner: CoreGradientStop::opaque(offset, color.inner),
        }
    }

    /// The stop position along the gradient (`0.0..=1.0`).
    #[getter]
    fn offset(&self) -> f64 {
        self.inner.offset
    }

    /// The stop colour.
    #[getter]
    fn color(&self) -> Color {
        Color::from_core(self.inner.color)
    }

    /// The stop alpha (`0.0..=1.0`).
    #[getter]
    fn alpha(&self) -> f32 {
        self.inner.alpha
    }

    fn __repr__(&self) -> String {
        format!(
            "GradientStop(offset={:?}, color={}, alpha={:?})",
            self.inner.offset,
            color_repr(&self.inner.color),
            self.inner.alpha
        )
    }
}

fn gradient_units_name(units: CoreGradientUnits) -> &'static str {
    match units {
        CoreGradientUnits::ObjectBoundingBox => "object_bounding_box",
        CoreGradientUnits::UserSpaceOnUse => "user_space_on_use",
    }
}

fn parse_gradient_units(value: &str) -> PyResult<CoreGradientUnits> {
    match value.to_ascii_lowercase().as_str() {
        "object_bounding_box" => Ok(CoreGradientUnits::ObjectBoundingBox),
        "user_space_on_use" => Ok(CoreGradientUnits::UserSpaceOnUse),
        _ => Err(EikogramError::new_err(format!(
            "unknown gradient units {value:?} (expected 'object_bounding_box' or 'user_space_on_use')"
        ))),
    }
}

fn gradient_spread_name(spread: CoreGradientSpread) -> &'static str {
    match spread {
        CoreGradientSpread::Pad => "pad",
        CoreGradientSpread::Reflect => "reflect",
        CoreGradientSpread::Repeat => "repeat",
    }
}

fn parse_gradient_spread(value: &str) -> PyResult<CoreGradientSpread> {
    match value.to_ascii_lowercase().as_str() {
        "pad" => Ok(CoreGradientSpread::Pad),
        "reflect" => Ok(CoreGradientSpread::Reflect),
        "repeat" => Ok(CoreGradientSpread::Repeat),
        _ => Err(EikogramError::new_err(format!(
            "unknown gradient spread {value:?} (expected 'pad', 'reflect' or 'repeat')"
        ))),
    }
}

fn gradient_kind_name(kind: &CoreGradientKind) -> &'static str {
    match kind {
        CoreGradientKind::Linear { .. } => "linear",
        CoreGradientKind::Radial { .. } => "radial",
    }
}

/// A gradient fill: the geometry, the coordinate units, the spread rule, an
/// optional coordinate transform, and the ordered colour stops.
///
/// The Rust `GradientKind` geometry is flattened into this class: `kind` is
/// `"linear"` or `"radial"`; `start`/`end` belong to `"linear"`,
/// `center`/`radius`/`focal`/`focal_radius` to `"radial"`. Reading a field
/// the kind does not carry raises `AttributeError`.
#[pyclass(name = "Gradient", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Gradient {
    pub(crate) inner: CoreGradient,
}

#[pymethods]
impl Gradient {
    /// `Gradient.linear(start, end, stops, ...)` — a linear gradient from
    /// `start` to `end` in the default units (`"object_bounding_box"`), the
    /// default spread (`"pad"`) and no transform (the Rust
    /// `Gradient::linear`).
    #[staticmethod]
    #[pyo3(signature = (start, end, stops, units = "object_bounding_box", spread = "pad", transform = None))]
    fn linear(
        start: PyRef<'_, GradientPoint>,
        end: PyRef<'_, GradientPoint>,
        stops: Vec<PyRef<'_, GradientStop>>,
        units: &str,
        spread: &str,
        transform: Option<PyRef<'_, Matrix>>,
    ) -> PyResult<Self> {
        let gradient = CoreGradient {
            kind: CoreGradientKind::Linear {
                start: start.inner,
                end: end.inner,
            },
            units: parse_gradient_units(units)?,
            spread: parse_gradient_spread(spread)?,
            transform: transform.map(|matrix| matrix.inner),
            stops: stops.iter().map(|stop| stop.inner).collect(),
        };
        Ok(Self { inner: gradient })
    }

    /// `Gradient.radial(center, radius, stops, ...)` — a radial gradient
    /// from the inner circle (the optional focal circle: `focal` point and
    /// `focal_radius`; absent means the centre point with zero radius) to
    /// the outer circle (`center`, `radius`), in the default units
    /// (`"object_bounding_box"`), the default spread (`"pad"`) and no
    /// transform (the Rust `Gradient::radial`).
    #[staticmethod]
    #[pyo3(signature = (center, radius, stops, focal = None, focal_radius = None, units = "object_bounding_box", spread = "pad", transform = None))]
    #[allow(clippy::too_many_arguments)]
    fn radial(
        center: PyRef<'_, GradientPoint>,
        radius: f64,
        stops: Vec<PyRef<'_, GradientStop>>,
        focal: Option<PyRef<'_, GradientPoint>>,
        focal_radius: Option<f64>,
        units: &str,
        spread: &str,
        transform: Option<PyRef<'_, Matrix>>,
    ) -> PyResult<Self> {
        let gradient = CoreGradient {
            kind: CoreGradientKind::Radial {
                center: center.inner,
                radius,
                focal: focal.map(|point| point.inner),
                focal_radius,
            },
            units: parse_gradient_units(units)?,
            spread: parse_gradient_spread(spread)?,
            transform: transform.map(|matrix| matrix.inner),
            stops: stops.iter().map(|stop| stop.inner).collect(),
        };
        Ok(Self { inner: gradient })
    }

    /// The gradient kind: `"linear"` or `"radial"`.
    #[getter]
    fn kind(&self) -> &'static str {
        gradient_kind_name(&self.inner.kind)
    }

    /// The linear axis `start` point (of a `"linear"` gradient).
    #[getter]
    fn start(&self) -> PyResult<GradientPoint> {
        match &self.inner.kind {
            CoreGradientKind::Linear { start, .. } => Ok(GradientPoint { inner: *start }),
            CoreGradientKind::Radial { .. } => Err(absent("radial", "start")),
        }
    }

    /// The linear axis `end` point (of a `"linear"` gradient).
    #[getter]
    fn end(&self) -> PyResult<GradientPoint> {
        match &self.inner.kind {
            CoreGradientKind::Linear { end, .. } => Ok(GradientPoint { inner: *end }),
            CoreGradientKind::Radial { .. } => Err(absent("radial", "end")),
        }
    }

    /// The outer circle `center` of a `"radial"` gradient.
    #[getter]
    fn center(&self) -> PyResult<GradientPoint> {
        match &self.inner.kind {
            CoreGradientKind::Radial { center, .. } => Ok(GradientPoint { inner: *center }),
            CoreGradientKind::Linear { .. } => Err(absent("linear", "center")),
        }
    }

    /// The outer circle `radius` of a `"radial"` gradient.
    #[getter]
    fn radius(&self) -> PyResult<f64> {
        match &self.inner.kind {
            CoreGradientKind::Radial { radius, .. } => Ok(*radius),
            CoreGradientKind::Linear { .. } => Err(absent("linear", "radius")),
        }
    }

    /// The optional focal circle `focal` point of a `"radial"` gradient.
    #[getter]
    fn focal(&self) -> PyResult<Option<GradientPoint>> {
        match &self.inner.kind {
            CoreGradientKind::Radial { focal, .. } => {
                Ok(focal.map(|point| GradientPoint { inner: point }))
            }
            CoreGradientKind::Linear { .. } => Err(absent("linear", "focal")),
        }
    }

    /// The optional focal circle `focal_radius` of a `"radial"` gradient.
    #[getter]
    fn focal_radius(&self) -> PyResult<Option<f64>> {
        match &self.inner.kind {
            CoreGradientKind::Radial { focal_radius, .. } => Ok(*focal_radius),
            CoreGradientKind::Linear { .. } => Err(absent("linear", "focal_radius")),
        }
    }

    /// The coordinate space: `"object_bounding_box"` or
    /// `"user_space_on_use"`.
    #[getter]
    fn units(&self) -> &'static str {
        gradient_units_name(self.inner.units)
    }

    /// How the gradient behaves outside its span: `"pad"`, `"reflect"` or
    /// `"repeat"`.
    #[getter]
    fn spread(&self) -> &'static str {
        gradient_spread_name(self.inner.spread)
    }

    /// The coordinate transform applied to the gradient's geometry, if any.
    #[getter]
    fn transform(&self) -> Option<Matrix> {
        self.inner.transform.map(|matrix| Matrix { inner: matrix })
    }

    /// The ordered colour stops.
    #[getter]
    fn stops(&self) -> Vec<GradientStop> {
        self.inner
            .stops
            .iter()
            .map(|stop| GradientStop { inner: *stop })
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "Gradient(kind={}, units={}, spread={}, stops={})",
            str_repr(self.kind()),
            str_repr(self.units()),
            str_repr(self.spread()),
            self.inner.stops.len()
        )
    }
}

fn fill_style_kind(style: &CoreFillStyle) -> &'static str {
    match style {
        CoreFillStyle::None => "none",
        CoreFillStyle::Solid { .. } => "solid",
        CoreFillStyle::PatternRef { .. } => "pattern",
        CoreFillStyle::HatchRef { .. } => "hatch",
        CoreFillStyle::Gradient(_) => "gradient",
    }
}

/// A fill style: no paint, a solid colour, a reference to a defined raster
/// or hatch pattern, or a gradient.
///
/// `kind` is `"none"`, `"solid"`, `"pattern"` (the Rust `PatternRef`),
/// `"hatch"` (the Rust `HatchRef`) or `"gradient"`. The payload fields are
/// attributes of the matching kind; reading a field the kind does not carry
/// raises `AttributeError`.
#[pyclass(name = "FillStyle", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct FillStyle {
    pub(crate) inner: CoreFillStyle,
}

impl FillStyle {
    pub(crate) fn from_core(inner: CoreFillStyle) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl FillStyle {
    /// `FillStyle.none()` — no paint.
    #[staticmethod]
    fn none() -> Self {
        Self::from_core(CoreFillStyle::None)
    }

    /// `FillStyle.solid(color)` — a solid colour fill.
    #[staticmethod]
    fn solid(color: PyRef<'_, Color>) -> Self {
        Self::from_core(CoreFillStyle::Solid { color: color.inner })
    }

    /// `FillStyle.pattern_ref(id)` — a fill through the raster pattern
    /// definition `id`.
    #[staticmethod]
    fn pattern_ref(id: String) -> Self {
        Self::from_core(CoreFillStyle::PatternRef { id })
    }

    /// `FillStyle.hatch_ref(id)` — a fill through the hatch pattern
    /// definition `id`.
    #[staticmethod]
    fn hatch_ref(id: String) -> Self {
        Self::from_core(CoreFillStyle::HatchRef { id })
    }

    /// `FillStyle.from_gradient(gradient)` — a linear or radial gradient
    /// fill (the Rust `FillStyle::Gradient`).
    #[staticmethod]
    fn from_gradient(gradient: PyRef<'_, Gradient>) -> Self {
        Self::from_core(CoreFillStyle::Gradient(gradient.inner.clone()))
    }

    /// The style kind: `"none"`, `"solid"`, `"pattern"`, `"hatch"` or
    /// `"gradient"`.
    #[getter]
    fn kind(&self) -> &'static str {
        fill_style_kind(&self.inner)
    }

    /// The `color` of a `"solid"` fill.
    #[getter]
    fn color(&self) -> PyResult<Color> {
        match &self.inner {
            CoreFillStyle::Solid { color } => Ok(Color::from_core(*color)),
            _ => Err(absent(self.kind(), "color")),
        }
    }

    /// The pattern definition `id` of a `"pattern"` or `"hatch"` fill.
    #[getter]
    fn id(&self) -> PyResult<&str> {
        match &self.inner {
            CoreFillStyle::PatternRef { id } | CoreFillStyle::HatchRef { id } => Ok(id.as_str()),
            _ => Err(absent(self.kind(), "id")),
        }
    }

    /// The `gradient` of a `"gradient"` fill.
    #[getter]
    fn gradient(&self) -> PyResult<Gradient> {
        match &self.inner {
            CoreFillStyle::Gradient(gradient) => Ok(Gradient {
                inner: gradient.clone(),
            }),
            _ => Err(absent(self.kind(), "gradient")),
        }
    }

    fn __repr__(&self) -> String {
        format!("FillStyle(kind={})", str_repr(self.kind()))
    }
}

/// A fill: the paint style plus its opacity. The opacity multiplies the
/// style's own alpha (a gradient's stop alpha, or a solid colour's implicit
/// opaque alpha); `1.0` is fully opaque, the default.
#[pyclass(name = "Fill", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Fill {
    pub(crate) inner: CoreFill,
}

impl Fill {
    pub(crate) fn from_core(inner: CoreFill) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Fill {
    /// A fill from its style and opacity (default `1.0`, fully opaque).
    #[new]
    #[pyo3(signature = (style, opacity = 1.0))]
    fn new(style: PyRef<'_, FillStyle>, opacity: f32) -> Self {
        Self {
            inner: CoreFill {
                style: style.inner.clone(),
                opacity,
            },
        }
    }

    /// `Fill.none()` — the unfilled fill.
    #[staticmethod]
    fn none() -> Self {
        Self::from_core(CoreFill::none())
    }

    /// `Fill.solid(color)` — a solid colour fill.
    #[staticmethod]
    fn solid(color: PyRef<'_, Color>) -> Self {
        Self::from_core(CoreFill::solid(color.inner))
    }

    /// `Fill.from_gradient(gradient)` — a gradient fill (the Rust
    /// `Fill::gradient`).
    #[staticmethod]
    fn from_gradient(gradient: PyRef<'_, Gradient>) -> Self {
        Self::from_core(CoreFill::gradient(gradient.inner.clone()))
    }

    /// The fill with the given opacity (`0.0..=1.0`); returns a new `Fill`
    /// (the Rust `Fill::with_opacity`).
    #[pyo3(signature = (opacity))]
    fn with_opacity(&self, opacity: f32) -> Self {
        Self {
            inner: self.inner.clone().with_opacity(opacity),
        }
    }

    /// The fill style.
    #[getter]
    fn style(&self) -> FillStyle {
        FillStyle::from_core(self.inner.style.clone())
    }

    /// The fill style kind: `"none"`, `"solid"`, `"pattern"`, `"hatch"` or
    /// `"gradient"`.
    #[getter]
    fn kind(&self) -> &'static str {
        fill_style_kind(&self.inner.style)
    }

    /// The `color` of a `"solid"` fill.
    #[getter]
    fn color(&self) -> PyResult<Color> {
        match &self.inner.style {
            CoreFillStyle::Solid { color } => Ok(Color::from_core(*color)),
            _ => Err(absent(self.kind(), "color")),
        }
    }

    /// The pattern definition `id` of a `"pattern"` or `"hatch"` fill.
    #[getter]
    fn id(&self) -> PyResult<&str> {
        match &self.inner.style {
            CoreFillStyle::PatternRef { id } | CoreFillStyle::HatchRef { id } => Ok(id.as_str()),
            _ => Err(absent(self.kind(), "id")),
        }
    }

    /// The `gradient` of a `"gradient"` fill.
    #[getter]
    fn gradient(&self) -> PyResult<Gradient> {
        match &self.inner.style {
            CoreFillStyle::Gradient(gradient) => Ok(Gradient {
                inner: gradient.clone(),
            }),
            _ => Err(absent(self.kind(), "gradient")),
        }
    }

    /// The fill opacity (`0.0..=1.0`).
    #[getter]
    fn opacity(&self) -> f32 {
        self.inner.opacity
    }

    fn __repr__(&self) -> String {
        if self.inner.opacity == 1.0 {
            format!("Fill(kind={})", str_repr(self.kind()))
        } else {
            format!(
                "Fill(kind={}, opacity={:?})",
                str_repr(self.kind()),
                self.inner.opacity
            )
        }
    }
}

fn width_kind(width: &CoreWidth) -> &'static str {
    match width {
        CoreWidth::OnePixel => "one_pixel",
        CoreWidth::OneLegacy => "one_legacy",
        CoreWidth::Scaled(_) => "scaled",
        CoreWidth::Count(_) => "count",
        CoreWidth::Zero => "zero",
    }
}

/// A resolved stroke width.
///
/// `kind` is `"one_pixel"`, `"one_legacy"`, `"scaled"`, `"count"` or
/// `"zero"`; `value` is the width of a `"scaled"` (a `float`) or `"count"`
/// (an `int`) width.
#[pyclass(name = "Width", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Width {
    pub(crate) inner: CoreWidth,
}

#[pymethods]
impl Width {
    /// `Width.one_pixel()` — the literal one-pixel width.
    #[staticmethod]
    fn one_pixel() -> Self {
        Self {
            inner: CoreWidth::OnePixel,
        }
    }

    /// `Width.one_legacy()` — the legacy numeric one form.
    #[staticmethod]
    fn one_legacy() -> Self {
        Self {
            inner: CoreWidth::OneLegacy,
        }
    }

    /// `Width.scaled(value)` — a scaled width in output units.
    #[staticmethod]
    fn scaled(value: f64) -> Self {
        Self {
            inner: CoreWidth::Scaled(value),
        }
    }

    /// `Width.count(value)` — a raw count width (an unscaled integer).
    #[staticmethod]
    fn count(value: i64) -> Self {
        Self {
            inner: CoreWidth::Count(value),
        }
    }

    /// `Width.zero()` — the zero width.
    #[staticmethod]
    fn zero() -> Self {
        Self {
            inner: CoreWidth::Zero,
        }
    }

    /// The width form.
    #[getter]
    fn kind(&self) -> &'static str {
        width_kind(&self.inner)
    }

    /// The width value: a `float` for `"scaled"`, an `int` for `"count"`.
    #[getter]
    fn value<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match &self.inner {
            CoreWidth::Scaled(value) => Ok((*value).into_pyobject(py)?.into_any()),
            CoreWidth::Count(value) => Ok((*value).into_pyobject(py)?.into_any()),
            _ => Err(absent(self.kind(), "value")),
        }
    }

    fn __repr__(&self) -> String {
        format!("Width(kind={})", str_repr(self.kind()))
    }
}

pub(crate) fn line_cap_name(cap: CoreLineCap) -> &'static str {
    match cap {
        CoreLineCap::Round => "round",
        CoreLineCap::Square => "square",
        CoreLineCap::Butt => "butt",
    }
}

fn parse_line_cap(value: &str) -> PyResult<CoreLineCap> {
    match value.to_ascii_lowercase().as_str() {
        "round" => Ok(CoreLineCap::Round),
        "square" => Ok(CoreLineCap::Square),
        "butt" => Ok(CoreLineCap::Butt),
        _ => Err(EikogramError::new_err(format!(
            "unknown line cap {value:?} (expected 'round', 'square' or 'butt')"
        ))),
    }
}

pub(crate) fn line_join_name(join: &CoreLineJoin) -> &'static str {
    match join {
        CoreLineJoin::Round => "round",
        CoreLineJoin::Bevel => "bevel",
        CoreLineJoin::Miter { .. } => "miter",
    }
}

fn parse_line_join(join: Option<&str>, miter_limit: Option<f64>) -> PyResult<Option<CoreLineJoin>> {
    let parsed = match join {
        None => None,
        Some(value) => Some(match value.to_ascii_lowercase().as_str() {
            "round" => CoreLineJoin::Round,
            "bevel" => CoreLineJoin::Bevel,
            "miter" => {
                let limit = miter_limit
                    .ok_or_else(|| EikogramError::new_err("join='miter' requires a miter_limit"))?;
                CoreLineJoin::Miter { limit }
            }
            _ => {
                return Err(EikogramError::new_err(format!(
                    "unknown line join {value:?} (expected 'round', 'bevel' or 'miter')"
                )))
            }
        }),
    };
    let is_miter = matches!(parsed, Some(CoreLineJoin::Miter { .. }));
    if miter_limit.is_some() && !is_miter {
        return Err(EikogramError::new_err(
            "miter_limit only applies to join='miter'",
        ));
    }
    Ok(parsed)
}

fn stroke_kind(stroke: &CoreStroke) -> &'static str {
    match stroke {
        CoreStroke::Solid { .. } => "solid",
        CoreStroke::NoneWithZeroWidth => "none_with_zero_width",
        CoreStroke::FromFill { .. } => "from_fill",
    }
}

/// A stroke, resolved by the producing transformer.
///
/// `kind` is `"solid"`, `"none_with_zero_width"` or `"from_fill"`. The
/// `solid` variant carries `color`, `width`, `dash`, `cap`, `join`,
/// `miter_limit` and `opacity`; `from_fill` carries `color`. Other kinds
/// raise `AttributeError` for a field they do not carry.
#[pyclass(name = "Stroke", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Stroke {
    pub(crate) inner: CoreStroke,
}

#[pymethods]
impl Stroke {
    /// `Stroke.solid(color, width, dash=None, cap=None, join=None,
    /// miter_limit=None, opacity=1.0)` — a painted stroke.
    ///
    /// `dash` is a sequence of dash lengths in output units. `cap` is
    /// `"round"`, `"square"` or `"butt"`. `join` is `"round"`, `"bevel"` or
    /// `"miter"`; a miter join requires `miter_limit`, which only applies
    /// to a miter join.
    #[staticmethod]
    #[pyo3(signature = (color, width, dash = None, cap = None, join = None, miter_limit = None, opacity = 1.0))]
    #[allow(clippy::too_many_arguments)]
    fn solid(
        color: PyRef<'_, Color>,
        width: PyRef<'_, Width>,
        dash: Option<Vec<f64>>,
        cap: Option<&str>,
        join: Option<&str>,
        miter_limit: Option<f64>,
        opacity: f32,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: CoreStroke::Solid {
                color: color.inner,
                width: width.inner,
                dash: dash.map(CoreDash),
                cap: cap.map(parse_line_cap).transpose()?,
                join: parse_line_join(join, miter_limit)?,
                opacity,
            },
        })
    }

    /// `Stroke.none_with_zero_width()` — stroke suppressed with a zero
    /// width (the doubly-unpainted quirk).
    #[staticmethod]
    fn none_with_zero_width() -> Self {
        Self {
            inner: CoreStroke::NoneWithZeroWidth,
        }
    }

    /// `Stroke.from_fill(color)` — the unpainted-pen quirk: the stroke
    /// falls back to the fill colour at the one-pixel form.
    #[staticmethod]
    fn from_fill(color: PyRef<'_, Color>) -> Self {
        Self {
            inner: CoreStroke::FromFill { color: color.inner },
        }
    }

    /// The stroke kind: `"solid"`, `"none_with_zero_width"` or
    /// `"from_fill"`.
    #[getter]
    fn kind(&self) -> &'static str {
        stroke_kind(&self.inner)
    }

    /// The stroke `color`.
    #[getter]
    fn color(&self) -> PyResult<Color> {
        match &self.inner {
            CoreStroke::Solid { color, .. } | CoreStroke::FromFill { color } => {
                Ok(Color::from_core(*color))
            }
            _ => Err(absent(self.kind(), "color")),
        }
    }

    /// The resolved `width` of a `solid` stroke.
    #[getter]
    fn width(&self) -> PyResult<Width> {
        match &self.inner {
            CoreStroke::Solid { width, .. } => Ok(Width { inner: *width }),
            _ => Err(absent(self.kind(), "width")),
        }
    }

    /// The dash pattern (in output units) of a `solid` stroke, or `None`.
    #[getter]
    fn dash(&self) -> PyResult<Option<Vec<f64>>> {
        match &self.inner {
            CoreStroke::Solid { dash, .. } => Ok(dash.as_ref().map(|dash| dash.0.clone())),
            _ => Err(absent(self.kind(), "dash")),
        }
    }

    /// The line cap of a `solid` stroke (`"round"`, `"square"` or `"butt"`),
    /// or `None`.
    #[getter]
    fn cap(&self) -> PyResult<Option<&'static str>> {
        match &self.inner {
            CoreStroke::Solid { cap, .. } => Ok(cap.map(line_cap_name)),
            _ => Err(absent(self.kind(), "cap")),
        }
    }

    /// The line join of a `solid` stroke (`"round"`, `"bevel"` or
    /// `"miter"`), or `None`.
    #[getter]
    fn join(&self) -> PyResult<Option<&'static str>> {
        match &self.inner {
            CoreStroke::Solid { join, .. } => Ok(join.as_ref().map(line_join_name)),
            _ => Err(absent(self.kind(), "join")),
        }
    }

    /// The miter limit of a `solid` stroke whose join is `"miter"`, or `None`.
    #[getter]
    fn miter_limit(&self) -> PyResult<Option<f64>> {
        match &self.inner {
            CoreStroke::Solid { join, .. } => Ok(match join {
                Some(CoreLineJoin::Miter { limit }) => Some(*limit),
                _ => None,
            }),
            _ => Err(absent(self.kind(), "miter_limit")),
        }
    }

    /// The stroke opacity (`0.0..=1.0`) of a `solid` stroke.
    #[getter]
    fn opacity(&self) -> PyResult<f32> {
        match &self.inner {
            CoreStroke::Solid { opacity, .. } => Ok(*opacity),
            _ => Err(absent(self.kind(), "opacity")),
        }
    }

    fn __repr__(&self) -> String {
        format!("Stroke(kind={})", str_repr(self.kind()))
    }
}

/// The paint attached to a drawn shape: fill, stroke, and an optional clip
/// reference (a `DefineClip` id), plus the stroke-from-fill quirk flag and
/// the run's overall opacity.
#[pyclass(name = "PathPaint", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PathPaint {
    pub(crate) inner: CorePathPaint,
}

impl PathPaint {
    pub(crate) fn from_core(inner: CorePathPaint) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PathPaint {
    /// Paint from its parts: fill, stroke, clip definition id, the
    /// stroke-from-fill flag, and the overall opacity (`1.0` fully opaque).
    /// The defaults are the Rust `PathPaint::default()`.
    #[new]
    #[pyo3(signature = (fill = None, stroke = None, clip = None, stroke_from_fill = false, opacity = 1.0))]
    fn new(
        fill: Option<PyRef<'_, Fill>>,
        stroke: Option<PyRef<'_, Stroke>>,
        clip: Option<u32>,
        stroke_from_fill: bool,
        opacity: f32,
    ) -> Self {
        Self {
            inner: CorePathPaint {
                fill: fill.map(|fill| fill.inner.clone()),
                stroke: stroke.map(|stroke| stroke.inner.clone()),
                clip,
                stroke_from_fill,
                opacity,
            },
        }
    }

    /// The fill, if any.
    #[getter]
    fn fill(&self) -> Option<Fill> {
        self.inner.fill.clone().map(Fill::from_core)
    }

    /// The stroke, if any.
    #[getter]
    fn stroke(&self) -> Option<Stroke> {
        self.inner
            .stroke
            .clone()
            .map(|stroke| Stroke { inner: stroke })
    }

    /// The clip definition id the paint references, if any.
    #[getter]
    fn clip(&self) -> Option<u32> {
        self.inner.clip
    }

    /// Whether the stroke fell back to the fill colour at the one-pixel width.
    #[getter]
    fn stroke_from_fill(&self) -> bool {
        self.inner.stroke_from_fill
    }

    /// The run's overall opacity (`0.0..=1.0`, `1.0` fully opaque).
    #[getter]
    fn opacity(&self) -> f32 {
        self.inner.opacity
    }

    fn __repr__(&self) -> String {
        let clip = match self.inner.clip {
            Some(id) => id.to_string(),
            None => "None".to_string(),
        };
        format!(
            "PathPaint(fill={}, stroke={}, clip={})",
            py_bool(self.inner.fill.is_some()),
            py_bool(self.inner.stroke.is_some()),
            clip
        )
    }
}

fn arrangement_kind(arrangement: &CoreArrangement) -> &'static str {
    match arrangement {
        CoreArrangement::RegionStrokeFirst => "region_stroke_first",
        CoreArrangement::RegionFillFirst => "region_fill_first",
        CoreArrangement::ContourOpen { .. } => "contour_open",
        CoreArrangement::DeferredPath => "deferred_path",
        CoreArrangement::FormClosed => "form_closed",
        CoreArrangement::AttrMap => "attr_map",
        CoreArrangement::SolidRectFill => "solid_rect_fill",
        CoreArrangement::BareShape => "bare_shape",
    }
}

/// How a drawn shape's paint attaches to its geometry: one value per
/// authoring family.
#[pyclass(name = "Arrangement", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Arrangement {
    pub(crate) inner: CoreArrangement,
}

impl Arrangement {
    pub(crate) fn from_core(inner: CoreArrangement) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Arrangement {
    /// `Arrangement.region_stroke_first()` — a closed region painted
    /// stroke-first.
    #[staticmethod]
    fn region_stroke_first() -> Self {
        Self::from_core(CoreArrangement::RegionStrokeFirst)
    }

    /// `Arrangement.region_fill_first()` — a closed region painted
    /// fill-first.
    #[staticmethod]
    fn region_fill_first() -> Self {
        Self::from_core(CoreArrangement::RegionFillFirst)
    }

    /// `Arrangement.contour_open(leading_fill_space=False)` — an open
    /// contour painted stroke-only, with an explicit unfilled fallback.
    #[staticmethod]
    #[pyo3(signature = (leading_fill_space = false))]
    fn contour_open(leading_fill_space: bool) -> Self {
        Self::from_core(CoreArrangement::ContourOpen { leading_fill_space })
    }

    /// `Arrangement.deferred_path()` — a deferred path painted at its
    /// closing action.
    #[staticmethod]
    fn deferred_path() -> Self {
        Self::from_core(CoreArrangement::DeferredPath)
    }

    /// `Arrangement.form_closed()` — a closed form painted stroke-then-fill
    /// with the wide tag close.
    #[staticmethod]
    fn form_closed() -> Self {
        Self::from_core(CoreArrangement::FormClosed)
    }

    /// `Arrangement.attr_map()` — the attribute-map family.
    #[staticmethod]
    fn attr_map() -> Self {
        Self::from_core(CoreArrangement::AttrMap)
    }

    /// `Arrangement.solid_rect_fill()` — a solid-filled rectangle expressed
    /// as a path.
    #[staticmethod]
    fn solid_rect_fill() -> Self {
        Self::from_core(CoreArrangement::SolidRectFill)
    }

    /// `Arrangement.bare_shape()` — the bare shape emission.
    #[staticmethod]
    fn bare_shape() -> Self {
        Self::from_core(CoreArrangement::BareShape)
    }

    /// The authoring family kind.
    #[getter]
    fn kind(&self) -> &'static str {
        arrangement_kind(&self.inner)
    }

    /// The `leading_fill_space` flag of a `contour_open` arrangement.
    #[getter]
    fn leading_fill_space(&self) -> PyResult<bool> {
        match &self.inner {
            CoreArrangement::ContourOpen { leading_fill_space } => Ok(*leading_fill_space),
            _ => Err(absent(self.kind(), "leading_fill_space")),
        }
    }

    fn __repr__(&self) -> String {
        format!("Arrangement(kind={})", str_repr(self.kind()))
    }
}

/// The resolved device pen: style bits, width and colour.
#[pyclass(name = "DevicePen", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DevicePen {
    pub(crate) inner: CoreDevicePen,
}

#[pymethods]
impl DevicePen {
    /// A device pen from its style bits, width and colour.
    #[new]
    fn new(style: u32, width: PyRef<'_, DevicePoint>, color: PyRef<'_, Color>) -> Self {
        Self {
            inner: CoreDevicePen {
                style,
                width: width.inner,
                color: color.inner,
            },
        }
    }

    /// The pen style bits.
    #[getter]
    fn style(&self) -> u32 {
        self.inner.style
    }

    /// The pen width in device units.
    #[getter]
    fn width(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.width)
    }

    /// The pen colour.
    #[getter]
    fn color(&self) -> Color {
        Color::from_core(self.inner.color)
    }

    fn __repr__(&self) -> String {
        format!(
            "DevicePen(style={}, width=DevicePoint(x={}, y={}))",
            self.inner.style, self.inner.width.x, self.inner.width.y
        )
    }
}

fn device_brush_kind(brush: &CoreDeviceBrush) -> &'static str {
    match brush {
        CoreDeviceBrush::Solid { .. } => "solid",
        CoreDeviceBrush::Pattern { .. } => "pattern",
    }
}

/// The resolved device brush: a solid colour or a raster pattern reference.
#[pyclass(name = "DeviceBrush", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DeviceBrush {
    pub(crate) inner: CoreDeviceBrush,
}

#[pymethods]
impl DeviceBrush {
    /// `DeviceBrush.solid(style, color)` — a solid (or null) colour brush.
    #[staticmethod]
    fn solid(style: u32, color: PyRef<'_, Color>) -> Self {
        Self {
            inner: CoreDeviceBrush::Solid {
                style,
                color: color.inner,
            },
        }
    }

    /// `DeviceBrush.pattern(id)` — a reference to the raster pattern
    /// definition `id`.
    #[staticmethod]
    fn pattern(id: String) -> Self {
        Self {
            inner: CoreDeviceBrush::Pattern { id },
        }
    }

    /// `"solid"` or `"pattern"`.
    #[getter]
    fn kind(&self) -> &'static str {
        device_brush_kind(&self.inner)
    }

    /// The style bits of a `solid` brush.
    #[getter]
    fn style(&self) -> PyResult<u32> {
        match &self.inner {
            CoreDeviceBrush::Solid { style, .. } => Ok(*style),
            _ => Err(absent(self.kind(), "style")),
        }
    }

    /// The colour of a `solid` brush.
    #[getter]
    fn color(&self) -> PyResult<Color> {
        match &self.inner {
            CoreDeviceBrush::Solid { color, .. } => Ok(Color::from_core(*color)),
            _ => Err(absent(self.kind(), "color")),
        }
    }

    /// The pattern definition `id` of a `pattern` brush.
    #[getter]
    fn id(&self) -> PyResult<&str> {
        match &self.inner {
            CoreDeviceBrush::Pattern { id } => Ok(id.as_str()),
            _ => Err(absent(self.kind(), "id")),
        }
    }

    fn __repr__(&self) -> String {
        format!("DeviceBrush(kind={})", str_repr(self.kind()))
    }
}

/// The resolved device paint a drawn run selects.
#[pyclass(name = "DevicePaint", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct DevicePaint {
    pub(crate) inner: CoreDevicePaint,
}

impl DevicePaint {
    pub(crate) fn from_core(inner: CoreDevicePaint) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl DevicePaint {
    /// Device paint from its pen, brush and miter limit (all optional).
    #[new]
    #[pyo3(signature = (pen = None, brush = None, miter_limit = None))]
    fn new(
        pen: Option<PyRef<'_, DevicePen>>,
        brush: Option<PyRef<'_, DeviceBrush>>,
        miter_limit: Option<f32>,
    ) -> Self {
        Self {
            inner: CoreDevicePaint {
                pen: pen.map(|pen| pen.inner),
                brush: brush.map(|brush| brush.inner.clone()),
                miter_limit,
            },
        }
    }

    /// The resolved pen, if any.
    #[getter]
    fn pen(&self) -> Option<DevicePen> {
        self.inner.pen.map(|pen| DevicePen { inner: pen })
    }

    /// The resolved brush, if any.
    #[getter]
    fn brush(&self) -> Option<DeviceBrush> {
        self.inner
            .brush
            .clone()
            .map(|brush| DeviceBrush { inner: brush })
    }

    /// The miter limit the run sets, if any.
    #[getter]
    fn miter_limit(&self) -> Option<f32> {
        self.inner.miter_limit
    }

    fn __repr__(&self) -> String {
        format!(
            "DevicePaint(pen={}, brush={}, miter_limit={})",
            py_bool(self.inner.pen.is_some()),
            py_bool(self.inner.brush.is_some()),
            opt_float_repr(self.inner.miter_limit.map(f64::from))
        )
    }
}
