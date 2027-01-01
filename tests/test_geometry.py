"""Geometry vocabulary: matrices, path segments, and path geometry."""

from __future__ import annotations

import pytest

import eikogram


def test_matrix():
    identity = eikogram.Matrix.identity()
    assert (
        identity.m11,
        identity.m12,
        identity.m21,
        identity.m22,
        identity.dx,
        identity.dy,
    ) == (1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    assert identity == eikogram.Matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    assert identity != eikogram.Matrix(2.0, 0.0, 0.0, 1.0, 0.0, 0.0)

    matrix = eikogram.Matrix(m11=2.0, m12=0.5, m21=-0.5, m22=3.0, dx=10.0, dy=20.0)
    assert (matrix.m11, matrix.m12, matrix.m21, matrix.m22) == (2.0, 0.5, -0.5, 3.0)
    assert (matrix.dx, matrix.dy) == (10.0, 20.0)
    assert (
        repr(matrix)
        == "Matrix(m11=2.0, m12=0.5, m21=-0.5, m22=3.0, dx=10.0, dy=20.0)"
    )
    assert matrix == eikogram.Matrix(2.0, 0.5, -0.5, 3.0, 10.0, 20.0)
    assert matrix != identity


def test_segment_move_to():
    segment = eikogram.Segment.move_to(10.0, 20.0)
    assert segment.kind == "move_to"
    assert (segment.x, segment.y) == (10.0, 20.0)
    assert repr(segment) == "Segment(kind='move_to', x=10.0, y=20.0)"
    assert segment == eikogram.Segment.move_to(10.0, 20.0)
    assert segment != eikogram.Segment.line_to(10.0, 20.0)
    for field in ("x1", "y1", "x2", "y2", "rx", "ry", "rotation", "large", "sweep"):
        with pytest.raises(AttributeError):
            getattr(segment, field)


def test_segment_line_to():
    segment = eikogram.Segment.line_to(3.5, -4.5)
    assert segment.kind == "line_to"
    assert (segment.x, segment.y) == (3.5, -4.5)
    assert repr(segment) == "Segment(kind='line_to', x=3.5, y=-4.5)"


def test_segment_cubic_to():
    segment = eikogram.Segment.cubic_to(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
    assert segment.kind == "cubic_to"
    assert (segment.x1, segment.y1) == (1.0, 2.0)
    assert (segment.x2, segment.y2) == (3.0, 4.0)
    assert (segment.x, segment.y) == (5.0, 6.0)
    assert (
        repr(segment)
        == "Segment(kind='cubic_to', x1=1.0, y1=2.0, x2=3.0, y2=4.0, x=5.0, y=6.0)"
    )
    assert segment == eikogram.Segment.cubic_to(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
    with pytest.raises(AttributeError):
        _ = segment.rx


def test_segment_arc_to():
    segment = eikogram.Segment.arc_to(10.0, 5.0, 30.0, True, False, 7.0, 8.0)
    assert segment.kind == "arc_to"
    assert (segment.rx, segment.ry, segment.rotation) == (10.0, 5.0, 30.0)
    assert (segment.large, segment.sweep) == (True, False)
    assert (segment.x, segment.y) == (7.0, 8.0)
    assert (
        repr(segment)
        == "Segment(kind='arc_to', rx=10.0, ry=5.0, rotation=30.0, large=True, "
        "sweep=False, x=7.0, y=8.0)"
    )
    assert segment == eikogram.Segment.arc_to(10.0, 5.0, 30.0, True, False, 7.0, 8.0)


def test_segment_close():
    segment = eikogram.Segment.close()
    assert segment.kind == "close"
    assert repr(segment) == "Segment(kind='close')"
    assert segment == eikogram.Segment.close()
    with pytest.raises(AttributeError):
        _ = segment.x


def test_path_geometry_defaults():
    geometry = eikogram.PathGeometry()
    assert geometry.join == "tuple"
    assert geometry.segments == []
    assert repr(geometry) == "PathGeometry(segments=0, join='tuple')"
    assert geometry == eikogram.PathGeometry("tuple", [])


def test_path_geometry_construction_and_push():
    geometry = eikogram.PathGeometry(
        "sequence",
        [eikogram.Segment.move_to(0.0, 0.0), eikogram.Segment.line_to(10.0, 5.0)],
    )
    assert geometry.join == "sequence"
    assert [segment.kind for segment in geometry.segments] == ["move_to", "line_to"]
    assert repr(geometry) == "PathGeometry(segments=2, join='sequence')"

    geometry.push(eikogram.Segment.close())
    assert [segment.kind for segment in geometry.segments] == [
        "move_to",
        "line_to",
        "close",
    ]
    assert geometry == eikogram.PathGeometry(
        "sequence",
        [
            eikogram.Segment.move_to(0.0, 0.0),
            eikogram.Segment.line_to(10.0, 5.0),
            eikogram.Segment.close(),
        ],
    )

    # `segments` returns a fresh list: mutating the snapshot does not mutate
    # the geometry.
    snapshot = geometry.segments
    snapshot.append(eikogram.Segment.close())
    assert len(geometry.segments) == 3


def test_path_geometry_join_is_case_insensitive():
    assert eikogram.PathGeometry("SEQUENCE").join == "sequence"
    assert eikogram.PathGeometry("Tuple").join == "tuple"


def test_path_geometry_rejects_unknown_join():
    with pytest.raises(eikogram.EikogramError) as info:
        eikogram.PathGeometry("comma")
    assert "tuple" in str(info.value)
    with pytest.raises(ValueError):
        eikogram.PathGeometry(join="comma")
