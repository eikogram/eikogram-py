//! Python wrappers for the Drawing Model text vocabulary: text runs, resolved
//! device facts, and recovered native font facts.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

use ::eikogram::{
    BaselineMode as CoreBaselineMode, Color as CoreColor, TextAnchor as CoreTextAnchor,
    TextDraw as CoreTextDraw, TextNative as CoreTextNative, TextRun as CoreTextRun,
};

use crate::drawing::{DevicePoint, DeviceRect};
use crate::paint::Color;
use crate::{opt_float_repr, str_repr, EikogramError};

fn text_anchor_name(anchor: CoreTextAnchor) -> &'static str {
    match anchor {
        CoreTextAnchor::Start => "start",
        CoreTextAnchor::Middle => "middle",
        CoreTextAnchor::End => "end",
    }
}

fn parse_text_anchor(value: &str) -> PyResult<CoreTextAnchor> {
    match value.to_ascii_lowercase().as_str() {
        "start" => Ok(CoreTextAnchor::Start),
        "middle" => Ok(CoreTextAnchor::Middle),
        "end" => Ok(CoreTextAnchor::End),
        _ => Err(EikogramError::new_err(format!(
            "unknown text anchor {value:?} (expected 'start', 'middle' or 'end')"
        ))),
    }
}

fn baseline_mode_name(mode: CoreBaselineMode) -> &'static str {
    match mode {
        CoreBaselineMode::AtY => "at_y",
        CoreBaselineMode::Raised => "raised",
    }
}

fn parse_baseline_mode(value: &str) -> PyResult<CoreBaselineMode> {
    match value.to_ascii_lowercase().as_str() {
        "at_y" => Ok(CoreBaselineMode::AtY),
        "raised" => Ok(CoreBaselineMode::Raised),
        _ => Err(EikogramError::new_err(format!(
            "unknown baseline mode {value:?} (expected 'at_y' or 'raised')"
        ))),
    }
}

/// The recovered native font facts of a canonical rotated text run.
#[pyclass(name = "TextNative", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct TextNative {
    pub(crate) inner: CoreTextNative,
}

#[pymethods]
impl TextNative {
    /// Recovered native font facts: the escapement (tenths of a degree) and
    /// the optional native height and baseline.
    #[new]
    #[pyo3(signature = (escapement, height = None, y = None))]
    fn new(escapement: i32, height: Option<f64>, y: Option<f64>) -> Self {
        Self {
            inner: CoreTextNative {
                escapement,
                height,
                y,
            },
        }
    }

    /// The escapement in tenths of a degree.
    #[getter]
    fn escapement(&self) -> i32 {
        self.inner.escapement
    }

    /// The recovered native height, if any.
    #[getter]
    fn height(&self) -> Option<f64> {
        self.inner.height
    }

    /// The recovered native baseline, if any.
    #[getter]
    fn y(&self) -> Option<f64> {
        self.inner.y
    }

    fn __repr__(&self) -> String {
        format!(
            "TextNative(escapement={}, height={}, y={})",
            self.inner.escapement,
            opt_float_repr(self.inner.height),
            opt_float_repr(self.inner.y)
        )
    }
}

/// A text run's resolved device facts: the declared bounds, the reference
/// point, the selected font identity bytes, and the alignment mode.
#[pyclass(name = "TextRun", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct TextRun {
    pub(crate) inner: CoreTextRun,
}

#[pymethods]
impl TextRun {
    /// Resolved device facts from its bounds, reference point, font identity
    /// bytes, and alignment mode.
    #[new]
    #[pyo3(signature = (bounds, reference, font, align))]
    fn new(
        bounds: PyRef<'_, DeviceRect>,
        reference: PyRef<'_, DevicePoint>,
        font: Vec<u8>,
        align: u32,
    ) -> Self {
        Self {
            inner: CoreTextRun {
                bounds: bounds.inner,
                reference: reference.inner,
                font,
                align,
            },
        }
    }

    /// The declared run bounds (device units).
    #[getter]
    fn bounds(&self) -> DeviceRect {
        DeviceRect::from_core(self.inner.bounds)
    }

    /// The reference point (device units).
    #[getter]
    fn reference(&self) -> DevicePoint {
        DevicePoint::from_core(self.inner.reference)
    }

    /// The selected font identity bytes.
    #[getter]
    fn font<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.font)
    }

    /// The alignment mode.
    #[getter]
    fn align(&self) -> u32 {
        self.inner.align
    }

    fn __repr__(&self) -> String {
        format!(
            "TextRun(align={}, font_bytes={})",
            self.inner.align,
            self.inner.font.len()
        )
    }
}

/// A text run in output space: resolved placement, font identity, anchors,
/// and content.
///
/// `anchor` is `"start"`, `"middle"` or `"end"`; `baseline` is `"at_y"` or
/// `"raised"`. `color` defaults to black (`Color(0, 0, 0)`).
#[pyclass(name = "TextDraw", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct TextDraw {
    pub(crate) inner: CoreTextDraw,
}

#[pymethods]
impl TextDraw {
    /// A text run: placement (`x`, `y`, `font_height`), `content`, and the
    /// optional font facts.
    #[new]
    #[pyo3(signature = (x, y, font_height, content, face = None, color = None, rotation = None, italic = false, underline = false, strikeout = false, weight = 0, anchor = "start", baseline = "at_y", native = None, font_continuation = false, device_run = None))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        x: f64,
        y: f64,
        font_height: f64,
        content: String,
        face: Option<String>,
        color: Option<PyRef<'_, Color>>,
        rotation: Option<i32>,
        italic: bool,
        underline: bool,
        strikeout: bool,
        weight: i64,
        anchor: &str,
        baseline: &str,
        native: Option<PyRef<'_, TextNative>>,
        font_continuation: bool,
        device_run: Option<PyRef<'_, TextRun>>,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: CoreTextDraw {
                x,
                y,
                font_height,
                face,
                color: color
                    .map(|color| color.inner)
                    .unwrap_or_else(CoreColor::black),
                rotation,
                italic,
                underline,
                strikeout,
                weight,
                anchor: parse_text_anchor(anchor)?,
                baseline: parse_baseline_mode(baseline)?,
                content,
                native: native.map(|native| native.inner),
                font_continuation,
                device_run: device_run.map(|run| run.inner.clone()),
            },
        })
    }

    /// The run's x coordinate in output space.
    #[getter]
    fn x(&self) -> f64 {
        self.inner.x
    }

    /// The run's y coordinate in output space.
    #[getter]
    fn y(&self) -> f64 {
        self.inner.y
    }

    /// The resolved font height in output units.
    #[getter]
    fn font_height(&self) -> f64 {
        self.inner.font_height
    }

    /// The font family identity, or `None` when the run carries none.
    #[getter]
    fn face(&self) -> Option<&str> {
        self.inner.face.as_deref()
    }

    /// The run colour.
    #[getter]
    fn color(&self) -> Color {
        Color::from_core(self.inner.color)
    }

    /// The whole-degree rotation, when the font carries an escapement.
    #[getter]
    fn rotation(&self) -> Option<i32> {
        self.inner.rotation
    }

    /// Whether the run is italic.
    #[getter]
    fn italic(&self) -> bool {
        self.inner.italic
    }

    /// Whether the run is underlined.
    #[getter]
    fn underline(&self) -> bool {
        self.inner.underline
    }

    /// Whether the run is struck out.
    #[getter]
    fn strikeout(&self) -> bool {
        self.inner.strikeout
    }

    /// The font weight (zero weights are omitted at emission).
    #[getter]
    fn weight(&self) -> i64 {
        self.inner.weight
    }

    /// The horizontal anchor: `"start"`, `"middle"` or `"end"`.
    #[getter]
    fn anchor(&self) -> &'static str {
        text_anchor_name(self.inner.anchor)
    }

    /// The vertical placement: `"at_y"` or `"raised"`.
    #[getter]
    fn baseline(&self) -> &'static str {
        baseline_mode_name(self.inner.baseline)
    }

    /// The text content.
    #[getter]
    fn content(&self) -> &str {
        &self.inner.content
    }

    /// The recovered native font facts, if any.
    #[getter]
    fn native(&self) -> Option<TextNative> {
        self.inner.native.map(|native| TextNative { inner: native })
    }

    /// Whether the run continues the previous run's font state.
    #[getter]
    fn font_continuation(&self) -> bool {
        self.inner.font_continuation
    }

    /// The run's resolved device facts, if any.
    #[getter]
    fn device_run(&self) -> Option<TextRun> {
        self.inner
            .device_run
            .clone()
            .map(|run| TextRun { inner: run })
    }

    fn __repr__(&self) -> String {
        format!(
            "TextDraw(x={:?}, y={:?}, content={})",
            self.inner.x,
            self.inner.y,
            str_repr(&self.inner.content)
        )
    }
}
