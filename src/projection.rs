//! Python wrappers for the projection contract's value types: the
//! `LossReport` every projection carries (faithful or loud) and its
//! `LossEntry` records.

use pyo3::prelude::*;
use pyo3::types::PyList;

use ::eikogram::LossReport as CoreLossReport;

use crate::{str_repr, LossError};

/// One recorded loss: a stable machine-readable code and a human-readable
/// detail.
#[pyclass(name = "LossEntry", module = "eikogram", frozen, eq)]
#[derive(Clone, PartialEq, Eq)]
pub struct LossEntry {
    pub(crate) code: String,
    pub(crate) detail: String,
}

impl LossEntry {
    fn from_core(entry: &::eikogram::LossEntry) -> Self {
        Self {
            code: entry.code.clone(),
            detail: entry.detail.clone(),
        }
    }
}

#[pymethods]
impl LossEntry {
    /// A recorded loss: its stable `code` and human-readable `detail`.
    #[new]
    fn new(code: String, detail: String) -> Self {
        Self { code, detail }
    }

    /// The stable machine-readable loss code (for example
    /// `"unsupported-element"`).
    #[getter]
    fn code(&self) -> &str {
        &self.code
    }

    /// The human-readable detail.
    #[getter]
    fn detail(&self) -> &str {
        &self.detail
    }

    fn __str__(&self) -> String {
        format!("{}: {}", self.code, self.detail)
    }

    fn __repr__(&self) -> String {
        format!(
            "LossEntry(code={}, detail={})",
            str_repr(&self.code),
            str_repr(&self.detail)
        )
    }
}

/// The report a projection carries: empty when faithful, one entry per loss
/// when loud. It doubles as the projection error: a projection that cannot
/// run answers with a report whose entry explains the failure.
///
/// Mutable: `push()` records one loss and `merge()` appends another report's
/// losses (the Rust `LossReport::push` / `LossReport::merge`).
#[pyclass(name = "LossReport", module = "eikogram", eq)]
#[derive(Clone, PartialEq, Eq)]
pub struct LossReport {
    pub(crate) inner: CoreLossReport,
}

#[pymethods]
impl LossReport {
    /// A report holding the given entries in order; with no entries the
    /// report is faithful (the Rust `LossReport::default`).
    #[new]
    #[pyo3(signature = (entries = None))]
    fn new(entries: Option<Vec<PyRef<'_, LossEntry>>>) -> Self {
        let mut inner = CoreLossReport::faithful();
        for entry in entries.unwrap_or_default() {
            inner.push(entry.code.clone(), entry.detail.clone());
        }
        Self { inner }
    }

    /// `LossReport.faithful()` — the report that lost nothing.
    #[staticmethod]
    fn faithful() -> Self {
        Self {
            inner: CoreLossReport::faithful(),
        }
    }

    /// `LossReport.loss(code, detail)` — a one-entry report.
    #[staticmethod]
    fn loss(code: String, detail: String) -> Self {
        Self {
            inner: CoreLossReport::loss(code, detail),
        }
    }

    /// The recorded losses in order.
    #[getter]
    fn entries(&self) -> Vec<LossEntry> {
        self.inner
            .entries()
            .iter()
            .map(LossEntry::from_core)
            .collect()
    }

    /// Whether the projection lost nothing.
    #[getter]
    fn is_faithful(&self) -> bool {
        self.inner.is_faithful()
    }

    /// Record one loss.
    fn push(&mut self, code: String, detail: String) {
        self.inner.push(code, detail);
    }

    /// Append another report's losses to this one.
    fn merge(&mut self, other: PyRef<'_, LossReport>) {
        self.inner.merge(other.inner.clone());
    }

    /// Raise `LossError` carrying this report in `.loss` when the report is
    /// not faithful (the "faithful or loud" projection contract); return
    /// `None` when it is faithful.
    fn raise_for_loss(&self, py: Python<'_>) -> PyResult<()> {
        if self.inner.is_faithful() {
            Ok(())
        } else {
            Err(loss_error(py, self.inner.clone()))
        }
    }

    fn __len__(&self) -> usize {
        self.inner.entries().len()
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyResult<Py<PyAny>> {
        let entries: Vec<LossEntry> = slf
            .inner
            .entries()
            .iter()
            .map(LossEntry::from_core)
            .collect();
        let list = PyList::new(slf.py(), entries)?;
        Ok(list.call_method0("__iter__")?.unbind())
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        if self.inner.is_faithful() {
            "LossReport(faithful)".to_string()
        } else {
            let entries: Vec<String> = self
                .inner
                .entries()
                .iter()
                .map(|entry| {
                    format!(
                        "LossEntry(code={}, detail={})",
                        str_repr(&entry.code),
                        str_repr(&entry.detail)
                    )
                })
                .collect();
            format!("LossReport(entries=[{}])", entries.join(", "))
        }
    }
}

/// Build a `LossError` carrying the report in `.loss`.
pub(crate) fn loss_error(py: Python<'_>, report: CoreLossReport) -> PyErr {
    let err = LossError::new_err(report.to_string());
    if let Ok(report) = Py::new(py, LossReport { inner: report }) {
        let _ = err.value(py).setattr("loss", report);
    }
    err
}
