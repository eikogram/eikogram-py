"""eikogram — the Eikogram Drawing Model (EKM), the format-neutral vector
drawing super-model.

The compiled extension module lives in ``eikogram.eikogram``; this package
re-exports its public API (the drawing model value types, ``Drawing``,
``Canvas``, ``Item``, ``Fill``, ``Stroke``, the gradient types, and the
projection ``LossReport`` / ``LossError``).
"""

from .eikogram import *  # noqa: F403
from . import eikogram

__doc__ = eikogram.__doc__
if hasattr(eikogram, "__all__"):
    __all__ = eikogram.__all__
