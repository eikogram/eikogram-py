//! Python wrappers for the Drawing Model geometry vocabulary: affine
//! matrices, path segments, and authored path geometry.

use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;

use ::eikogram::{
    CoordJoin as CoreCoordJoin, Matrix as CoreMatrix, PathGeometry as CorePathGeometry,
    Segment as CoreSegment,
};

use crate::{py_bool, str_repr, EikogramError};

fn absent(kind: &str, field: &str) -> PyErr {
    PyAttributeError::new_err(format!("{kind} has no attribute {field:?}"))
}

pub(crate) fn coord_join_name(join: CoreCoordJoin) -> &'static str {
    match join {
        CoreCoordJoin::Tuple => "tuple",
        CoreCoordJoin::Sequence => "sequence",
    }
}

fn parse_coord_join(value: &str) -> PyResult<CoreCoordJoin> {
    match value.to_ascii_lowercase().as_str() {
        "tuple" => Ok(CoreCoordJoin::Tuple),
        "sequence" => Ok(CoreCoordJoin::Sequence),
        _ => Err(EikogramError::new_err(format!(
            "unknown coordinate join {value:?} (expected 'tuple' or 'sequence')"
        ))),
    }
}

/// A 2D affine matrix in output space: `[m11 m12; m21 m22]` plus the
/// translation `(dx, dy)`.
#[pyclass(name = "Matrix", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Matrix {
    pub(crate) inner: CoreMatrix,
}

#[pymethods]
impl Matrix {
    /// Build a matrix from its six components.
    #[new]
    #[pyo3(signature = (m11, m12, m21, m22, dx, dy))]
    fn new(m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64) -> Self {
        Self {
            inner: CoreMatrix {
                m11,
                m12,
                m21,
                m22,
                dx,
                dy,
            },
        }
    }

    /// The identity matrix.
    #[staticmethod]
    fn identity() -> Self {
        Self {
            inner: CoreMatrix::identity(),
        }
    }

    /// The `m11` scale component.
    #[getter]
    fn m11(&self) -> f64 {
        self.inner.m11
    }

    /// The `m12` shear component.
    #[getter]
    fn m12(&self) -> f64 {
        self.inner.m12
    }

    /// The `m21` shear component.
    #[getter]
    fn m21(&self) -> f64 {
        self.inner.m21
    }

    /// The `m22` scale component.
    #[getter]
    fn m22(&self) -> f64 {
        self.inner.m22
    }

    /// The `dx` translation component.
    #[getter]
    fn dx(&self) -> f64 {
        self.inner.dx
    }

    /// The `dy` translation component.
    #[getter]
    fn dy(&self) -> f64 {
        self.inner.dy
    }

    fn __repr__(&self) -> String {
        format!(
            "Matrix(m11={:?}, m12={:?}, m21={:?}, m22={:?}, dx={:?}, dy={:?})",
            self.inner.m11,
            self.inner.m12,
            self.inner.m21,
            self.inner.m22,
            self.inner.dx,
            self.inner.dy
        )
    }
}

fn segment_kind(segment: &CoreSegment) -> &'static str {
    match segment {
        CoreSegment::MoveTo { .. } => "move_to",
        CoreSegment::LineTo { .. } => "line_to",
        CoreSegment::CubicTo { .. } => "cubic_to",
        CoreSegment::ArcTo { .. } => "arc_to",
        CoreSegment::Close => "close",
    }
}

/// One path segment in output space.
///
/// `kind` is `"move_to"`, `"line_to"`, `"cubic_to"`, `"arc_to"` or
/// `"close"`. The coordinate fields are attributes of the matching kind;
/// reading a field the kind does not carry raises `AttributeError`.
#[pyclass(name = "Segment", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Segment {
    pub(crate) inner: CoreSegment,
}

impl Segment {
    pub(crate) fn from_core(inner: CoreSegment) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Segment {
    /// `Segment.move_to(x, y)` — start a new subpath at `(x, y)`.
    #[staticmethod]
    fn move_to(x: f64, y: f64) -> Self {
        Self::from_core(CoreSegment::MoveTo { x, y })
    }

    /// `Segment.line_to(x, y)` — append a straight line to `(x, y)`.
    #[staticmethod]
    fn line_to(x: f64, y: f64) -> Self {
        Self::from_core(CoreSegment::LineTo { x, y })
    }

    /// `Segment.cubic_to(x1, y1, x2, y2, x, y)` — append a cubic Bézier curve.
    #[staticmethod]
    #[pyo3(signature = (x1, y1, x2, y2, x, y))]
    fn cubic_to(x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64) -> Self {
        Self::from_core(CoreSegment::CubicTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        })
    }

    /// `Segment.arc_to(rx, ry, rotation, large, sweep, x, y)` — append an
    /// elliptical arc to `(x, y)`.
    #[staticmethod]
    #[pyo3(signature = (rx, ry, rotation, large, sweep, x, y))]
    fn arc_to(rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, x: f64, y: f64) -> Self {
        Self::from_core(CoreSegment::ArcTo {
            rx,
            ry,
            rotation,
            large,
            sweep,
            x,
            y,
        })
    }

    /// `Segment.close()` — close the current subpath.
    #[staticmethod]
    fn close() -> Self {
        Self::from_core(CoreSegment::Close)
    }

    /// The segment kind.
    #[getter]
    fn kind(&self) -> &'static str {
        segment_kind(&self.inner)
    }

    /// The end-point `x` of `move_to`, `line_to`, `cubic_to` and `arc_to`.
    #[getter]
    fn x(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::MoveTo { x, .. }
            | CoreSegment::LineTo { x, .. }
            | CoreSegment::CubicTo { x, .. }
            | CoreSegment::ArcTo { x, .. } => Ok(*x),
            _ => Err(absent(segment_kind(&self.inner), "x")),
        }
    }

    /// The end-point `y` of `move_to`, `line_to`, `cubic_to` and `arc_to`.
    #[getter]
    fn y(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::MoveTo { y, .. }
            | CoreSegment::LineTo { y, .. }
            | CoreSegment::CubicTo { y, .. }
            | CoreSegment::ArcTo { y, .. } => Ok(*y),
            _ => Err(absent(segment_kind(&self.inner), "y")),
        }
    }

    /// First control point `x1` of `cubic_to`.
    #[getter]
    fn x1(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::CubicTo { x1, .. } => Ok(*x1),
            _ => Err(absent(segment_kind(&self.inner), "x1")),
        }
    }

    /// First control point `y1` of `cubic_to`.
    #[getter]
    fn y1(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::CubicTo { y1, .. } => Ok(*y1),
            _ => Err(absent(segment_kind(&self.inner), "y1")),
        }
    }

    /// Second control point `x2` of `cubic_to`.
    #[getter]
    fn x2(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::CubicTo { x2, .. } => Ok(*x2),
            _ => Err(absent(segment_kind(&self.inner), "x2")),
        }
    }

    /// Second control point `y2` of `cubic_to`.
    #[getter]
    fn y2(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::CubicTo { y2, .. } => Ok(*y2),
            _ => Err(absent(segment_kind(&self.inner), "y2")),
        }
    }

    /// The `rx` extent of `arc_to`.
    #[getter]
    fn rx(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::ArcTo { rx, .. } => Ok(*rx),
            _ => Err(absent(segment_kind(&self.inner), "rx")),
        }
    }

    /// The `ry` extent of `arc_to`.
    #[getter]
    fn ry(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::ArcTo { ry, .. } => Ok(*ry),
            _ => Err(absent(segment_kind(&self.inner), "ry")),
        }
    }

    /// The axis `rotation` of `arc_to`.
    #[getter]
    fn rotation(&self) -> PyResult<f64> {
        match &self.inner {
            CoreSegment::ArcTo { rotation, .. } => Ok(*rotation),
            _ => Err(absent(segment_kind(&self.inner), "rotation")),
        }
    }

    /// The `large` extent-choice flag of `arc_to`.
    #[getter]
    fn large(&self) -> PyResult<bool> {
        match &self.inner {
            CoreSegment::ArcTo { large, .. } => Ok(*large),
            _ => Err(absent(segment_kind(&self.inner), "large")),
        }
    }

    /// The `sweep` extent-choice flag of `arc_to`.
    #[getter]
    fn sweep(&self) -> PyResult<bool> {
        match &self.inner {
            CoreSegment::ArcTo { sweep, .. } => Ok(*sweep),
            _ => Err(absent(segment_kind(&self.inner), "sweep")),
        }
    }

    fn __repr__(&self) -> String {
        match &self.inner {
            CoreSegment::MoveTo { x, y } => format!("Segment(kind='move_to', x={x:?}, y={y:?})"),
            CoreSegment::LineTo { x, y } => format!("Segment(kind='line_to', x={x:?}, y={y:?})"),
            CoreSegment::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => format!(
                "Segment(kind='cubic_to', x1={x1:?}, y1={y1:?}, x2={x2:?}, y2={y2:?}, x={x:?}, y={y:?})"
            ),
            CoreSegment::ArcTo {
                rx,
                ry,
                rotation,
                large,
                sweep,
                x,
                y,
            } => format!(
                "Segment(kind='arc_to', rx={rx:?}, ry={ry:?}, rotation={rotation:?}, large={}, sweep={}, x={x:?}, y={y:?})",
                py_bool(*large),
                py_bool(*sweep)
            ),
            CoreSegment::Close => "Segment(kind='close')".to_string(),
        }
    }
}

/// Authored path geometry: an ordered segment list plus the pair-join style
/// of its authoring family.
///
/// Mutable: `push(segment)` appends one segment (the Rust
/// `PathGeometry::push`).
#[pyclass(name = "PathGeometry", module = "eikogram", eq)]
#[derive(Clone, PartialEq)]
pub struct PathGeometry {
    pub(crate) inner: CorePathGeometry,
}

impl PathGeometry {
    pub(crate) fn from_core(inner: CorePathGeometry) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PathGeometry {
    /// Authored path geometry: the pair-join style (`"tuple"` or
    /// `"sequence"`, default `"tuple"`) and the ordered segments.
    #[new]
    #[pyo3(signature = (join = "tuple", segments = None))]
    fn new(join: &str, segments: Option<Vec<PyRef<'_, Segment>>>) -> PyResult<Self> {
        let mut inner = CorePathGeometry::new(parse_coord_join(join)?);
        if let Some(segments) = segments {
            inner.segments = segments.iter().map(|segment| segment.inner).collect();
        }
        Ok(Self { inner })
    }

    /// The ordered segments.
    #[getter]
    fn segments(&self) -> Vec<Segment> {
        self.inner
            .segments
            .iter()
            .map(|segment| Segment::from_core(*segment))
            .collect()
    }

    /// The pair-join style: `"tuple"` (`x,y`) or `"sequence"` (`x y`).
    #[getter]
    fn join(&self) -> &'static str {
        coord_join_name(self.inner.join)
    }

    /// Append one segment.
    fn push(&mut self, segment: PyRef<'_, Segment>) {
        self.inner.push(segment.inner);
    }

    fn __repr__(&self) -> String {
        format!(
            "PathGeometry(segments={}, join={})",
            self.inner.segments.len(),
            str_repr(coord_join_name(self.inner.join))
        )
    }
}
