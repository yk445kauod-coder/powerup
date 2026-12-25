#!/usr/bin/env python3
"""Extract simple positioned text tables from PDF pages without dependencies.

Supported text operators: BT/ET, Tm, Td/TD, T*, Tj, TJ, ' and ". The parser
targets text tables whose cells are placed with x/y coordinates. Scanned pages
and complex font encodings are intentionally out of scope.
"""

from __future__ import annotations

import argparse
import base64
import csv
import io
import json
import re
import sys
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable


class PdfError(Exception):
    """A user-facing extraction error."""


@dataclass
class Fragment:
    x: float
    y: float
    text: str


@dataclass
class Page:
    number: int
    fragments: list[Fragment]


def decode_stream(data: bytes, dictionary: bytes) -> bytes:
    filters = re.findall(rb"/(ASCII85Decode|ASCIIHexDecode|FlateDecode)", dictionary)
    for name in filters:
        if name == b"ASCII85Decode":
            try:
                data = base64.a85decode(data, adobe=True)
            except Exception as error:
                raise PdfError(f"invalid ASCII85 stream: {error}") from error
        elif name == b"ASCIIHexDecode":
            cleaned = re.sub(rb"\s+", b"", data).rstrip(b">")
            try:
                data = bytes.fromhex(cleaned.decode("ascii"))
            except Exception as error:
                raise PdfError(f"invalid ASCIIHex stream: {error}") from error
        elif name == b"FlateDecode":
            try:
                data = zlib.decompress(data)
            except zlib.error:
                try:
                    data = zlib.decompress(data, -15)
                except zlib.error as error:
                    raise PdfError(f"invalid Flate stream: {error}") from error
    return data


def streams(pdf: bytes) -> list[bytes]:
    found: list[bytes] = []
    position = 0
    while True:
        start = pdf.find(b"stream", position)
        if start < 0:
            break
        body_start = start + len(b"stream")
        if pdf[body_start : body_start + 2] == b"\r\n":
            body_start += 2
        elif pdf[body_start : body_start + 1] in (b"\n", b"\r"):
            body_start += 1
        end = pdf.find(b"endstream", body_start)
        if end < 0:
            break
        body = pdf[body_start:end].rstrip(b"\r\n")
        dictionary = pdf[max(0, start - 800) : start]
        found.append(decode_stream(body, dictionary))
        position = end + len(b"endstream")
    return found


def literal_string(data: bytes, start: int) -> tuple[bytes, int]:
    out = bytearray()
    depth = 1
    index = start + 1
    while index < len(data) and depth:
        byte = data[index]
        if byte == 0x5C:
            index += 1
            if index >= len(data):
                break
            escaped = data[index]
            mapping = {
                ord("n"): 0x0A,
                ord("r"): 0x0D,
                ord("t"): 0x09,
                ord("b"): 0x08,
                ord("f"): 0x0C,
            }
            if escaped in mapping:
                out.append(mapping[escaped])
            elif 0x30 <= escaped <= 0x37:
                digits = bytes([escaped])
                for _ in range(2):
                    if index + 1 < len(data) and 0x30 <= data[index + 1] <= 0x37:
                        index += 1
                        digits += bytes([data[index]])
                    else:
                        break
                out.append(int(digits, 8) & 0xFF)
            elif escaped in (0x0A, 0x0D):
                if escaped == 0x0D and index + 1 < len(data) and data[index + 1] == 0x0A:
                    index += 1
            else:
                out.append(escaped)
        elif byte == 0x28:
            depth += 1
            out.append(byte)
        elif byte == 0x29:
            depth -= 1
            if depth:
                out.append(byte)
        else:
            out.append(byte)
        index += 1
    if depth:
        raise PdfError("unterminated string in PDF content stream")
    return bytes(out), index


def hex_string(data: bytes, start: int) -> tuple[bytes, int]:
    end = data.find(b">", start + 1)
    if end < 0:
        raise PdfError("unterminated hex string in PDF content stream")
    raw = re.sub(rb"\s+", b"", data[start + 1 : end])
    if len(raw) % 2:
        raw += b"0"
    try:
        return bytes.fromhex(raw.decode("ascii")), end + 1
    except ValueError as error:
        raise PdfError(f"invalid hex string: {error}") from error


def tokens(data: bytes) -> Iterable[tuple[str, object]]:
    index = 0
    length = len(data)
    while index < length:
        byte = data[index]
        if byte in b" \t\r\n\f\x00":
            index += 1
        elif byte == 0x25:
            newline = data.find(b"\n", index)
            index = length if newline < 0 else newline + 1
        elif byte == 0x28:
            value, index = literal_string(data, index)
            yield "string", value
        elif byte == 0x3C and index + 1 < length and data[index + 1] != 0x3C:
            value, index = hex_string(data, index)
            yield "string", value
        elif byte == 0x5B:
            yield "array_start", None
            index += 1
        elif byte == 0x5D:
            yield "array_end", None
            index += 1
        elif byte == 0x2F:
            end = index + 1
            while end < length and data[end] not in b" \t\r\n\f()<>[]{}/%":
                end += 1
            yield "name", data[index + 1 : end].decode("latin-1", "replace")
            index = end
        elif byte in b"+-.0123456789":
            match = re.match(rb"[+-]?(?:\d+\.\d*|\.\d+|\d+)", data[index:])
            if not match:
                index += 1
                continue
            raw = match.group(0)
            index += len(raw)
            try:
                yield "number", float(raw)
            except ValueError:
                yield "operator", raw.decode("latin-1")
        else:
            end = index
            while end < length and data[end] not in b" \t\r\n\f()<>[]{}/%":
                end += 1
            word = data[index:end].decode("latin-1", "replace")
            index = end if end > index else index + 1
            yield "operator", word


def text_from_bytes(value: bytes) -> str:
    try:
        return value.decode("utf-8")
    except UnicodeDecodeError:
        return value.decode("cp1252", "replace")


def extract_fragments(content: bytes) -> list[Fragment]:
    fragments: list[Fragment] = []
    operands: list[object] = []
    array: list[object] | None = None
    x = 0.0
    y = 0.0
    leading = 14.4
    for kind, value in tokens(content):
        if kind == "array_start":
            array = []
            continue
        if kind == "array_end":
            if array is not None:
                operands.append(array)
                array = None
            continue
        if array is not None:
            array.append(value)
            continue
        if kind != "operator":
            operands.append(value)
            continue

        operator = str(value)
        try:
            if operator == "Tm" and len(operands) >= 6:
                x = float(operands[-2])
                y = float(operands[-1])
            elif operator in ("Td", "TD") and len(operands) >= 2:
                x += float(operands[-2])
                y += float(operands[-1])
                if operator == "TD":
                    leading = -float(operands[-1])
            elif operator == "TL" and operands:
                leading = float(operands[-1])
            elif operator == "T*":
                y -= leading
            elif operator == "Tj" and operands and isinstance(operands[-1], bytes):
                fragments.append(Fragment(x, y, text_from_bytes(operands[-1])))
            elif operator == "TJ" and operands and isinstance(operands[-1], list):
                text = "".join(
                    text_from_bytes(item) for item in operands[-1] if isinstance(item, bytes)
                )
                if text:
                    fragments.append(Fragment(x, y, text))
            elif operator in ("'", '"') and operands and isinstance(operands[-1], bytes):
                y -= leading
                fragments.append(Fragment(x, y, text_from_bytes(operands[-1])))
        except (TypeError, ValueError):
            pass
        operands.clear()
    return fragments


def group_rows(fragments: list[Fragment], tolerance: float = 3.0) -> list[list[Fragment]]:
    ordered = sorted(fragments, key=lambda item: (-item.y, item.x))
    rows: list[list[Fragment]] = []
    for fragment in ordered:
        if not fragment.text.strip():
            continue
        if rows and abs(rows[-1][0].y - fragment.y) <= tolerance:
            rows[-1].append(fragment)
        else:
            rows.append([fragment])
    for row in rows:
        row.sort(key=lambda item: item.x)
    return rows


def columns_for(rows: list[list[Fragment]], tolerance: float = 10.0) -> list[float]:
    positions = sorted({round(fragment.x, 2) for row in rows for fragment in row})
    columns: list[float] = []
    for position in positions:
        if not columns or position - columns[-1] > tolerance:
            columns.append(position)
    return columns


def table_rows(rows: list[list[Fragment]]) -> list[list[str]]:
    columns = columns_for(rows)
    if not columns:
        return []
    output: list[list[str]] = []
    for row in rows:
        cells: list[list[str]] = [[] for _ in columns]
        for fragment in row:
            index = min(range(len(columns)), key=lambda i: abs(columns[i] - fragment.x))
            cells[index].append(fragment.text.strip())
        values = [" ".join(parts).strip() for parts in cells]
        if any(values):
            output.append(values)
    return output


def parse_pdf(path: Path, page_number: int) -> list[Page]:
    try:
        pdf = path.read_bytes()
    except OSError as error:
        raise PdfError(f"cannot read `{path}`: {error}") from error
    if not pdf.startswith(b"%PDF"):
        raise PdfError(f"`{path}` is not a PDF file")

    decoded = streams(pdf)
    if not decoded:
        raise PdfError(f"`{path}` has no readable content streams")
    if page_number > len(decoded):
        raise PdfError(
            f"page {page_number} does not exist; this PDF has {len(decoded)} content stream(s)"
        )
    selected = decoded if page_number == 0 else [decoded[page_number - 1]]

    pages: list[Page] = []
    for offset, content in enumerate(selected):
        pages.append(
            Page(
                number=page_number if page_number else offset + 1,
                fragments=extract_fragments(content),
            )
        )
    return pages


def main() -> int:
    parser = argparse.ArgumentParser(description="Extract a text table from a PDF page.")
    parser.add_argument("pdf", type=Path)
    parser.add_argument("--format", choices=("csv", "json"), default="csv")
    parser.add_argument("--page", type=int, default=1, help="1-based page, or 0 for all pages")
    args = parser.parse_args()
    if args.page < 0:
        parser.error("--page must be 0 or greater")

    try:
        pages = parse_pdf(args.pdf, args.page)
        for page in pages:
            rows = table_rows(group_rows(page.fragments))
            if not rows:
                raise PdfError(f"page {page.number} has no extractable table text")
            if args.format == "json":
                header = rows[0]
                records = [dict(zip(header, row, strict=False)) for row in rows[1:]]
                print(json.dumps({"page": page.number, "header": header, "rows": records}))
            else:
                output = io.StringIO()
                writer = csv.writer(output, lineterminator="\n")
                writer.writerows(rows)
                print(output.getvalue(), end="")
    except PdfError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
