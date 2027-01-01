//! Python bindings for the Eikogram Drawing Model super-model (`eikogram`).
//!
//! The extension module is a thin PyO3 shell over the published `eikogram`
//! crate: every value type — the drawing, its canvas and preamble, the
//! display-list items, shapes, paths, fills, strokes, gradients, text runs,
//! raster references, and the projection `LossReport` — comes from the Rust
//! model; this crate only converts between Python objects and that data
//! model.
//!
//! ```python
//! import eikogram
//!
//! drawing = eikogram.Drawing(
//!     eikogram.Canvas(100.0, 50.0, eikogram.Preamble(10.0, 5.0)),
//!     [
//!         eikogram.Item.from_draw(
//!             eikogram.Draw(
//!                 paint=eikogram.PathPaint(
//!                     fill=eikogram.Fill.solid(eikogram.Color(255, 0, 0))
//!                 ),
//!                 body=eikogram.DrawBody.from_shape(
//!                     eikogram.ShapeDraw.rect(0.0, 0.0, 80.0, 40.0)
//!                 ),
//!             )
//!         )
//!     ],
//! )
//! drawing.canvas.width                 # 100.0
//! drawing.items[0].kind                # "draw"
//! ```

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

mod drawing;
mod geometry;
mod paint;
mod projection;
mod raster;
mod text;

create_exception!(
    eikogram,
    EikogramError,
    PyValueError,
    "An error from eikogram. Subclasses ValueError."
);

create_exception!(
    eikogram,
    LossError,
    EikogramError,
    "A projection that cannot proceed faithfully: it lost content the drawing \
     model cannot carry. `loss` holds the LossReport naming every loss \
     (raised by LossReport.raise_for_loss())."
);

/// A boolean spelled as Python's `repr` writes it (`True` / `False`).
pub(crate) fn py_bool(value: bool) -> &'static str {
    if value {
        "True"
    } else {
        "False"
    }
}

/// `None` or a Python-style float for `repr` strings.
pub(crate) fn opt_float_repr(value: Option<f64>) -> String {
    match value {
        Some(value) => format!("{value:?}"),
        None => "None".to_string(),
    }
}

/// Python-style `repr` of a string: single-quoted with escapes.
pub(crate) fn str_repr(value: &str) -> String {
    let mut out = String::from("'");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// Python bindings for the Eikogram Drawing Model super-model.
#[pymodule]
fn eikogram(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("EikogramError", module.py().get_type::<EikogramError>())?;
    module.add("LossError", module.py().get_type::<LossError>())?;

    // Geometry
    module.add_class::<geometry::Matrix>()?;
    module.add_class::<geometry::Segment>()?;
    module.add_class::<geometry::PathGeometry>()?;

    // Paint
    module.add_class::<paint::Color>()?;
    module.add_class::<paint::GradientPoint>()?;
    module.add_class::<paint::GradientStop>()?;
    module.add_class::<paint::Gradient>()?;
    module.add_class::<paint::FillStyle>()?;
    module.add_class::<paint::Fill>()?;
    module.add_class::<paint::Width>()?;
    module.add_class::<paint::Stroke>()?;
    module.add_class::<paint::PathPaint>()?;
    module.add_class::<paint::Arrangement>()?;
    module.add_class::<paint::DevicePen>()?;
    module.add_class::<paint::DeviceBrush>()?;
    module.add_class::<paint::DevicePaint>()?;

    // Drawing
    module.add_class::<drawing::Preamble>()?;
    module.add_class::<drawing::Canvas>()?;
    module.add_class::<drawing::DevicePoint>()?;
    module.add_class::<drawing::DeviceRect>()?;
    module.add_class::<drawing::ClipShape>()?;
    module.add_class::<drawing::ClipDef>()?;
    module.add_class::<drawing::RasterPatternDef>()?;
    module.add_class::<drawing::HatchPatternDef>()?;
    module.add_class::<drawing::BareRect>()?;
    module.add_class::<drawing::Provenance>()?;
    module.add_class::<drawing::ShapeDraw>()?;
    module.add_class::<drawing::PathDraw>()?;
    module.add_class::<drawing::PathProgram>()?;
    module.add_class::<drawing::ArcForm>()?;
    module.add_class::<drawing::ImageDraw>()?;
    module.add_class::<drawing::DrawBody>()?;
    module.add_class::<drawing::Draw>()?;
    module.add_class::<drawing::Item>()?;
    module.add_class::<drawing::Drawing>()?;

    // Text
    module.add_class::<text::TextNative>()?;
    module.add_class::<text::TextRun>()?;
    module.add_class::<text::TextDraw>()?;

    // Raster references
    module.add_class::<raster::Raster>()?;

    // Loss reports
    module.add_class::<projection::LossEntry>()?;
    module.add_class::<projection::LossReport>()?;

    // maturin's generated package wrapper re-exports through `import *`,
    // which follows `__all__` — keep `__version__` in it so
    // `eikogram.__version__` is visible. Set it last: PyO3 appends every
    // name added through `PyModule::add` to an existing list-valued `__all__`.
    module.add(
        "__all__",
        vec![
            "ArcForm",
            "Arrangement",
            "BareRect",
            "Canvas",
            "ClipDef",
            "ClipShape",
            "Color",
            "DeviceBrush",
            "DevicePaint",
            "DevicePen",
            "DevicePoint",
            "DeviceRect",
            "Draw",
            "DrawBody",
            "Drawing",
            "EikogramError",
            "Fill",
            "FillStyle",
            "Gradient",
            "GradientPoint",
            "GradientStop",
            "HatchPatternDef",
            "ImageDraw",
            "Item",
            "LossEntry",
            "LossError",
            "LossReport",
            "Matrix",
            "PathDraw",
            "PathGeometry",
            "PathPaint",
            "PathProgram",
            "Preamble",
            "Provenance",
            "Raster",
            "RasterPatternDef",
            "Segment",
            "ShapeDraw",
            "Stroke",
            "TextDraw",
            "TextNative",
            "TextRun",
            "Width",
            "__version__",
        ],
    )?;
    Ok(())
}
