"""The Python snippets in README.md execute against the built package."""

from __future__ import annotations

import pathlib
import re

README = pathlib.Path(__file__).resolve().parent.parent / "README.md"


def python_blocks() -> list[str]:
    text = README.read_text(encoding="utf-8")
    return re.findall(r"```python\n(.*?)```", text, re.S)


def test_readme_has_python_examples():
    blocks = python_blocks()
    assert len(blocks) >= 6
    assert any("eikogram." in block for block in blocks)


def test_readme_python_examples_run():
    blocks = python_blocks()
    for index, block in enumerate(blocks):
        namespace: dict[str, object] = {}
        exec(compile(block, f"README.md python block {index}", "exec"), namespace)
