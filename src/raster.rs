//! Python wrapper for the Drawing Model raster reference: an embedded image
//! payload as opaque bytes plus its wire format.

use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use ::eikogram::{Raster as CoreRaster, RasterFormat as CoreRasterFormat};

use crate::{str_repr, EikogramError};

fn raster_format_name(format: &CoreRasterFormat) -> &'static str {
    match format {
        CoreRasterFormat::Png => "png",
        CoreRasterFormat::Jpeg { .. } => "jpeg",
    }
}

fn build(format: &str, payload: Vec<u8>, zero_padded: bool) -> PyResult<CoreRaster> {
    match format.to_ascii_lowercase().as_str() {
        "png" => {
            if zero_padded {
                return Err(EikogramError::new_err(
                    "zero_padded only applies to the 'jpeg' format",
                ));
            }
            Ok(CoreRaster {
                format: CoreRasterFormat::Png,
                payload,
            })
        }
        "jpeg" => Ok(CoreRaster {
            format: CoreRasterFormat::Jpeg { zero_padded },
            payload,
        }),
        _ => Err(EikogramError::new_err(format!(
            "unknown raster format {format:?} (expected 'png' or 'jpeg')"
        ))),
    }
}

/// An embedded raster payload: opaque bytes plus their format.
///
/// `format` is `"png"` or `"jpeg"`; `zero_padded` is carried only by JPEG
/// (whether the payload was zero-padded to a triple boundary, a
/// reference-emission quirk). Reading `zero_padded` on a PNG raster raises
/// `AttributeError`.
#[pyclass(name = "Raster", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct Raster {
    pub(crate) inner: CoreRaster,
}

impl Raster {
    pub(crate) fn from_core(inner: CoreRaster) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Raster {
    /// A raster payload: its `format` (`"png"` or `"jpeg"`), the `payload`
    /// bytes, and the JPEG `zero_padded` flag.
    #[new]
    #[pyo3(signature = (format, payload, zero_padded = false))]
    fn new(format: &str, payload: Vec<u8>, zero_padded: bool) -> PyResult<Self> {
        Ok(Self {
            inner: build(format, payload, zero_padded)?,
        })
    }

    /// `Raster.png(payload)` — a PNG raster payload.
    #[staticmethod]
    fn png(payload: Vec<u8>) -> Self {
        Self {
            inner: CoreRaster {
                format: CoreRasterFormat::Png,
                payload,
            },
        }
    }

    /// `Raster.jpeg(payload, zero_padded=False)` — a JPEG raster payload.
    #[staticmethod]
    #[pyo3(signature = (payload, zero_padded = false))]
    fn jpeg(payload: Vec<u8>, zero_padded: bool) -> Self {
        Self {
            inner: CoreRaster {
                format: CoreRasterFormat::Jpeg { zero_padded },
                payload,
            },
        }
    }

    /// The payload format: `"png"` or `"jpeg"`.
    #[getter]
    fn format(&self) -> &'static str {
        raster_format_name(&self.inner.format)
    }

    /// Whether a JPEG payload was zero-padded to a triple boundary.
    #[getter]
    fn zero_padded(&self) -> PyResult<bool> {
        match &self.inner.format {
            CoreRasterFormat::Jpeg { zero_padded } => Ok(*zero_padded),
            CoreRasterFormat::Png => Err(PyAttributeError::new_err(
                "png has no attribute 'zero_padded'",
            )),
        }
    }

    /// The payload bytes.
    #[getter]
    fn payload<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.payload)
    }

    fn __repr__(&self) -> String {
        format!(
            "Raster(format={}, payload_bytes={})",
            str_repr(self.format()),
            self.inner.payload.len()
        )
    }
}
