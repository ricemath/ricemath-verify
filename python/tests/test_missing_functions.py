#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay field and bin fixtures through ctypes, including failing callbacks."""

import struct
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from pyrmathverify._errors import ERRORS
from pyrmathverify._functions import FUNCTIONS, factory

ROOT = Path(__file__).resolve().parents[2]
NAMES = {"x_bin", "error_bin", "parse_expect", "list", "write_repr_f64"}


def equal(got: object, expected: object) -> None:
    """Fail with both observed values."""
    if got != expected:
        pytest.fail(f"{got!r} != {expected!r}")


def real(text: str) -> float:
    """Decode the binary64 fixture bits."""
    return struct.unpack(">d", bytes.fromhex(text.removeprefix("0x")))[0]


def unescape(text: str) -> str:
    """Decode only the fixture's four text escapes."""
    result, index = [], 0
    while index < len(text):
        char = text[index]
        if char == "\\":
            index += 1
            char = {"\\": "\\", "t": "\t", "n": "\n", "r": "\r"}[text[index]]
        result.append(char)
        index += 1
    return "".join(result)


def replay(name: str, args: str, suffix: str) -> tuple[str, str]:
    """Return the fixture-shaped error and value from a ctypes call."""
    export = name + suffix if name != "write_repr_f64" else name
    call = factory(export, FUNCTIONS[export])
    try:
        value = invoke(call, name, args)
    except ERRORS[0] as error:
        return "InvalidInput:" + error.name, "-"
    return "-", value


def invoke(call: Callable[..., Any], name: str, args: str) -> str:
    """Decode one fixture argument layout and encode its result."""
    if name == "x_bin":
        scale, lo, hi, bins, x = args.split(",")
        tag, index = call((int(scale == "log10"), real(lo), real(hi)), int(bins), real(x))
        return f"bin:{index}" if tag == "bin" else tag
    if name == "error_bin":
        bins, ulps = args.split(",")
        return str(call(int(bins), None if ulps == "none" else int(ulps)))
    if name == "parse_expect":
        tag, field, line = call(unescape(args))
        return {
            "Value": "value",
            "InvalidInput": "InvalidInput:" + field,
            "Format": f"Format:{line}",
        }.get(tag, tag)
    if name == "list":
        separator, text = unescape(args).split("|", 1)
        items = call(text, separator)
        return f"{len(items)}:" + "|".join(items)
    chunks = []
    count = call(chunks.append, real(args))
    text = b"".join(chunks)
    equal(count, len(text))
    return text.decode("utf-8")


def test_field_and_bin_fixtures() -> None:
    """Given fixture rows, when ctypes calls C, then all values and named errors agree."""
    counts = dict.fromkeys(NAMES, 0)
    for row in (ROOT / "tests/fixtures/exact.tsv").read_text().splitlines():
        fields = row.split("\t")
        if fields[0] not in NAMES:
            continue
        name, _, args, error, value, _ = fields
        counts[name] += 1
        for suffix in ("", "_f32"):
            got_error, got_value = replay(name, args, suffix)
            equal(got_error, error)
            if error == "-":
                equal(got_value, unescape(value))
    if not all(counts.values()):
        pytest.fail("missing fixture function rows")


def test_repr_writer_failure() -> None:
    """Given a failing callback, when either repr writer runs, then C raises Io."""

    def fail(_chunk: bytes) -> None:
        raise OSError

    for name in ("write_repr_f64", "write_repr_f32"):
        call = factory(name, FUNCTIONS[name])
        with pytest.raises(ERRORS[3]) as caught:
            call(fail, 1.25)
        equal((caught.value.kind, caught.value.status), (4, 4))


def test_borrowed_unicode_and_narrow_repr() -> None:
    """Given Unicode and binary32 values, when called, then copied text and narrow digits agree."""
    for suffix in ("", "_f32"):
        call = factory("list" + suffix, FUNCTIONS["list" + suffix])
        equal(call("é,水,🙂", ","), ("é", "水", "🙂"))
        equal(call("-", ";"), ())
    chunks = []
    call = factory("write_repr_f32", FUNCTIONS["write_repr_f32"])
    equal(call(chunks.append, 0.1), len(b"".join(chunks)))
    equal(b"".join(chunks), b"0.1")


if __name__ == "__main__":
    # Rust supplies its result for every bin fixture row over stdin, without a state file.
    for row in sys.stdin:
        name, args, error, value = row.rstrip("\n").split("\t")
        for suffix in ("", "_f32"):
            equal(replay(name, args, suffix), (error, value))
    test_field_and_bin_fixtures()
    test_repr_writer_failure()
    test_borrowed_unicode_and_narrow_repr()
