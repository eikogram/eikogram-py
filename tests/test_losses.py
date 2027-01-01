"""Loss reports: ``LossEntry``, ``LossReport`` and ``LossError``."""

from __future__ import annotations

import pytest

import eikogram


def test_loss_entry():
    entry = eikogram.LossEntry("unsupported-element", "filter dropped")
    assert entry.code == "unsupported-element"
    assert entry.detail == "filter dropped"
    assert str(entry) == "unsupported-element: filter dropped"
    assert (
        repr(entry) == "LossEntry(code='unsupported-element', detail='filter dropped')"
    )
    assert entry == eikogram.LossEntry(code="unsupported-element", detail="filter dropped")
    assert entry != eikogram.LossEntry("font", "font substituted")


def test_faithful_report():
    report = eikogram.LossReport.faithful()
    assert report.is_faithful is True
    assert report.entries == []
    assert len(report) == 0
    assert list(report) == []
    assert str(report) == "faithful projection"
    assert repr(report) == "LossReport(faithful)"
    assert report == eikogram.LossReport()
    assert report == eikogram.LossReport([])
    assert report == eikogram.LossReport.faithful()


def test_loss_report_single_loss():
    report = eikogram.LossReport.loss("unsupported-element", "filter dropped")
    assert report.is_faithful is False
    assert report.entries == [
        eikogram.LossEntry("unsupported-element", "filter dropped")
    ]
    assert len(report) == 1
    assert list(report) == [eikogram.LossEntry("unsupported-element", "filter dropped")]
    assert str(report) == "unsupported-element: filter dropped"
    assert (
        repr(report)
        == "LossReport(entries=[LossEntry(code='unsupported-element', detail='filter dropped')])"
    )
    assert report == eikogram.LossReport(
        [eikogram.LossEntry("unsupported-element", "filter dropped")]
    )
    assert report != eikogram.LossReport.faithful()


def test_loss_report_push_and_merge():
    report = eikogram.LossReport()
    assert report.is_faithful is True
    report.push("clip", "clip approximated")
    assert report.is_faithful is False
    assert [entry.code for entry in report.entries] == ["clip"]
    report.push("font", "font substituted")
    assert [entry.code for entry in report.entries] == ["clip", "font"]
    assert str(report) == "clip: clip approximated; font: font substituted"

    other = eikogram.LossReport.loss("colour", "colour quantised")
    report.merge(other)
    assert [entry.code for entry in report.entries] == ["clip", "font", "colour"]
    assert [entry.code for entry in other.entries] == ["colour"]

    report.merge(eikogram.LossReport.faithful())
    assert len(report) == 3


def test_loss_report_entries_is_a_fresh_list():
    report = eikogram.LossReport.loss("clip", "clip approximated")
    snapshot = report.entries
    snapshot.clear()
    assert len(report) == 1
    assert len(report.entries) == 1


def test_loss_report_raise_for_loss():
    faithful = eikogram.LossReport.faithful()
    assert faithful.raise_for_loss() is None

    report = eikogram.LossReport.loss("clip", "clip approximated")
    report.push("font", "font substituted")
    with pytest.raises(eikogram.LossError) as info:
        report.raise_for_loss()
    error = info.value
    assert error.loss == report
    assert isinstance(error.loss, eikogram.LossReport)
    assert str(error) == "clip: clip approximated; font: font substituted"
    assert isinstance(error, eikogram.EikogramError)
    assert isinstance(error, ValueError)


def test_loss_error_hierarchy():
    assert issubclass(eikogram.EikogramError, ValueError)
    assert issubclass(eikogram.LossError, eikogram.EikogramError)
    assert issubclass(eikogram.LossError, ValueError)
