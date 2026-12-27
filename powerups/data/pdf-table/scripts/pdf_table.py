#!/usr/bin/env python3
"""Extract positioned text tables from PDF pages using only the standard library.

The parser understands ordinary indirect objects, compressed object streams
(PDF 1.5+), Flate/ASCII85/ASCIIHex/RunLength filters, page trees, inherited
resources and ToUnicode CMaps. It is deliberately read-only and does not try
to render a page; it reads the text-showing operators that produce positioned
table cells.

Scanned pages, encrypted PDFs and vector-drawn tables remain out of scope.
"""

from __future__ import annotations

import argparse
import base64
import csv
import io
import json
import re
import statistics
import sys
import zlib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any


class PdfError(Exception):
    """A user-facing extraction error."""


@dataclass(frozen=True)
class Ref:
    number: int
    generation: int


@dataclass
class Stream:
    dictionary: dict[str, Any]
    data: bytes


@dataclass
class FontInfo:
    cmap: dict[bytes, str] | None = None
    two_byte: bool = False


@dataclass
class Fragment:
    x: float
    y: float
    text: str
    size: float = 0.0


@dataclass
class Page:
    number: int
    fragments: list[Fragment]


@dataclass
class Row:
    y: float
    fragments: list[Fragment] = field(default_factory=list)


WHITESPACE = b"\x00\t\n\f\r "
DELIMITERS = b"()<>[]{}/%"
NUMBER_RE = re.compile(rb"[+-]?(?:\d+\.\d*|\.\d+|\d+)")
OBJECT_RE = re.compile(rb"(?m)^[\t ]*(\d+)[\t ]+(\d+)[\t ]+obj\b")


@dataclass
class Token:
    kind: str
    value: Any


def _name(value: bytes) -> str:
    raw = bytearray()
    index = 0
    while index < len(value):
        if value[index] == 0x23 and index + 2 < len(value):
            try:
                raw.append(int(value[index + 1 : index + 3], 16))
                index += 3
                continue
            except ValueError:
                pass
        raw.append(value[index])
        index += 1
    return raw.decode("latin-1", "replace")


def _literal_string(data: bytes, start: int) -> tuple[bytes, int]:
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


def _hex_string(data: bytes, start: int) -> tuple[bytes, int]:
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


class Lexer:
    """Small tokenizer for PDF object syntax and content streams."""

    def __init__(self, data: bytes, position: int = 0) -> None:
        self.data = data
        self.position = position
        self.pending: list[Token] = []

    def mark(self) -> tuple[int, tuple[Token, ...]]:
        return self.position, tuple(self.pending)

    def restore(self, mark: tuple[int, tuple[Token, ...]]) -> None:
        self.position, pending = mark
        self.pending = list(pending)

    def next(self) -> Token | None:
        if self.pending:
            return self.pending.pop()
        data = self.data
        length = len(data)
        while self.position < length:
            byte = data[self.position]
            if byte in WHITESPACE:
                self.position += 1
            elif byte == 0x25:  # comment
                newline = data.find(b"\n", self.position)
                self.position = length if newline < 0 else newline + 1
            else:
                break
        if self.position >= length:
            return None

        byte = data[self.position]
        if byte == 0x28:
            value, self.position = _literal_string(data, self.position)
            return Token("string", value)
        if byte == 0x3C:
            if self.position + 1 < length and data[self.position + 1] == 0x3C:
                self.position += 2
                return Token("dict_start", None)
            value, self.position = _hex_string(data, self.position)
            return Token("string", value)
        if byte == 0x3E and self.position + 1 < length and data[self.position + 1] == 0x3E:
            self.position += 2
            return Token("dict_end", None)
        if byte == 0x5B:
            self.position += 1
            return Token("array_start", None)
        if byte == 0x5D:
            self.position += 1
            return Token("array_end", None)
        if byte == 0x2F:
            end = self.position + 1
            while end < length and data[end] not in WHITESPACE + DELIMITERS:
                end += 1
            value = _name(data[self.position + 1 : end])
            self.position = end
            return Token("name", value)
        if byte in b"+-.0123456789":
            match = NUMBER_RE.match(data, self.position)
            if match:
                raw = match.group(0)
                self.position = match.end()
                try:
                    return Token("number", float(raw))
                except ValueError:
                    self.position = match.start() + 1
                    return Token("word", raw.decode("latin-1"))
        if byte in b"]}>":
            self.position += 1
            return Token("word", chr(byte))

        end = self.position
        while end < length and data[end] not in WHITESPACE + DELIMITERS:
            end += 1
        word = data[self.position:end].decode("latin-1", "replace")
        self.position = end if end > self.position else self.position + 1
        if word == "true":
            return Token("boolean", True)
        if word == "false":
            return Token("boolean", False)
        if word == "null":
            return Token("null", None)
        return Token("word", word)


def parse_value(lexer: Lexer, token: Token | None = None) -> Any:
    token = token or lexer.next()
    if token is None:
        raise PdfError("unexpected end of PDF object")
    if token.kind == "number":
        mark = lexer.mark()
        second = lexer.next()
        if second is not None and second.kind == "number":
            third = lexer.next()
            if third is not None and third.kind == "word" and third.value == "R":
                return Ref(int(token.value), int(second.value))
        lexer.restore(mark)
        value = token.value
        return int(value) if float(value).is_integer() else value
    if token.kind in ("string", "name", "boolean", "null", "word"):
        return token.value
    if token.kind == "array_start":
        values: list[Any] = []
        while True:
            item = lexer.next()
            if item is None or item.kind == "array_end":
                return values
            values.append(parse_value(lexer, item))
    if token.kind == "dict_start":
        values: dict[str, Any] = {}
        while True:
            key = lexer.next()
            if key is None or key.kind == "dict_end":
                return values
            if key.kind != "name":
                raise PdfError("dictionary key is not a name")
            values[key.value] = parse_value(lexer)
    return token.value


def _inflate(data: bytes) -> bytes:
    try:
        return zlib.decompress(data)
    except zlib.error:
        try:
            return zlib.decompress(data, -15)
        except zlib.error as error:
            raise PdfError(f"invalid Flate stream: {error}") from error


def _png_unpredict(data: bytes, columns: int, colors: int, bits: int) -> bytes:
    row_length = (columns * colors * bits + 7) // 8
    if row_length <= 0:
        return data
    previous = bytearray(row_length)
    output = bytearray()
    index = 0
    while index < len(data):
        filter_type = data[index]
        index += 1
        row = bytearray(data[index : index + row_length])
        if len(row) < row_length:
            row.extend(b"\x00" * (row_length - len(row)))
        index += row_length
        for position in range(row_length):
            left = row[position - 1] if position else 0
            up = previous[position]
            upper_left = previous[position - 1] if position else 0
            if filter_type == 1:
                row[position] = (row[position] + left) & 0xFF
            elif filter_type == 2:
                row[position] = (row[position] + up) & 0xFF
            elif filter_type == 3:
                row[position] = (row[position] + ((left + up) // 2)) & 0xFF
            elif filter_type == 4:
                estimate = left + up - upper_left
                distances = (abs(estimate - left), abs(estimate - up), abs(estimate - upper_left))
                predictor = (left, up, upper_left)[distances.index(min(distances))]
                row[position] = (row[position] + predictor) & 0xFF
        output.extend(row)
        previous = row
    return bytes(output)


def _decode_filter(data: bytes, name: str, parameters: Any, document: PdfDocument) -> bytes:
    name = name.lstrip("/")
    parameters = document.resolve(parameters)
    if name in ("FlateDecode", "Fl"):
        data = _inflate(data)
        if isinstance(parameters, dict):
            predictor = document.resolve(parameters.get("Predictor"))
            if isinstance(predictor, (int, float)) and predictor >= 10:
                columns = int(document.resolve(parameters.get("Columns")) or 1)
                colors = int(document.resolve(parameters.get("Colors")) or 1)
                bits = int(document.resolve(parameters.get("BitsPerComponent")) or 8)
                data = _png_unpredict(data, columns, colors, bits)
        return data
    if name in ("ASCII85Decode", "A85"):
        cleaned = re.sub(rb"\s+", b"", data)
        try:
            return base64.a85decode(cleaned, adobe=True)
        except Exception:
            try:
                return base64.a85decode(cleaned, adobe=False)
            except Exception as error:
                raise PdfError(f"invalid ASCII85 stream: {error}") from error
    if name in ("ASCIIHexDecode", "AHx"):
        cleaned = re.sub(rb"\s+", b"", data).rstrip(b">")
        try:
            return bytes.fromhex(cleaned.decode("ascii"))
        except Exception as error:
            raise PdfError(f"invalid ASCIIHex stream: {error}") from error
    if name in ("RunLengthDecode", "RL"):
        return _run_length_decode(data)
    raise PdfError(f"unsupported PDF stream filter `{name}`")


def _run_length_decode(data: bytes) -> bytes:
    output = bytearray()
    index = 0
    while index < len(data):
        length = data[index]
        index += 1
        if length == 128:
            break
        if length < 128:
            output.extend(data[index : index + length + 1])
            index += length + 1
        else:
            if index >= len(data):
                break
            output.extend(data[index : index + 1] * (257 - length))
            index += 1
    return bytes(output)


class PdfDocument:
    def __init__(self, pdf: bytes) -> None:
        self.pdf = pdf
        self.objects: dict[int, Any] = {}
        self._load_objects()
        self._load_object_streams()

    def _load_objects(self) -> None:
        for match in OBJECT_RE.finditer(self.pdf):
            number = int(match.group(1))
            lexer = Lexer(self.pdf, match.end())
            try:
                value = parse_value(lexer)
            except PdfError:
                continue
            if isinstance(value, dict):
                mark = lexer.mark()
                token = lexer.next()
                if token is not None and token.kind == "word" and token.value == "stream":
                    body_start = lexer.position
                    if self.pdf[body_start : body_start + 2] == b"\r\n":
                        body_start += 2
                    elif self.pdf[body_start : body_start + 1] in (b"\n", b"\r"):
                        body_start += 1
                    length = value.get("Length")
                    body: bytes | None = None
                    if isinstance(length, int) and 0 <= body_start + length <= len(self.pdf):
                        body = self.pdf[body_start : body_start + length]
                    if body is None:
                        end = self.pdf.find(b"endstream", body_start)
                        if end < 0:
                            continue
                        body = self.pdf[body_start:end].rstrip(b"\r\n")
                    value = Stream(value, body)
                else:
                    lexer.restore(mark)
            self.objects[number] = value

    def _load_object_streams(self) -> None:
        for value in list(self.objects.values()):
            if not isinstance(value, Stream):
                continue
            if str(self.resolve(value.dictionary.get("Type"))) != "ObjStm":
                continue
            try:
                data = self.decode_stream(value)
                count = int(self.resolve(value.dictionary.get("N")))
                first = int(self.resolve(value.dictionary.get("First")))
            except (PdfError, TypeError, ValueError):
                continue
            header = Lexer(data[:first])
            pairs: list[tuple[int, int]] = []
            for _ in range(count):
                number_token = header.next()
                offset_token = header.next()
                if number_token is None or offset_token is None:
                    break
                if number_token.kind != "number" or offset_token.kind != "number":
                    break
                pairs.append((int(number_token.value), int(offset_token.value)))
            for index, (number, offset) in enumerate(pairs):
                end = first + (pairs[index + 1][1] if index + 1 < len(pairs) else len(data) - first)
                if number in self.objects:
                    continue
                try:
                    self.objects[number] = parse_value(Lexer(data[first + offset : end]))
                except PdfError:
                    continue

    def resolve(self, value: Any) -> Any:
        seen: set[int] = set()
        while isinstance(value, Ref):
            if value.number in seen:
                return None
            seen.add(value.number)
            value = self.objects.get(value.number)
        return value

    def decode_stream(self, stream: Stream) -> bytes:
        filters = self.resolve(stream.dictionary.get("Filter"))
        if filters is None:
            filters = []
        elif isinstance(filters, str):
            filters = [filters]
        elif not isinstance(filters, list):
            filters = [str(filters)]
        parameters = self.resolve(stream.dictionary.get("DecodeParms"))
        if isinstance(parameters, list):
            parameter_list = parameters
        elif parameters is None:
            parameter_list = [None] * len(filters)
        else:
            parameter_list = [parameters] * len(filters)
        data = stream.data
        for name, parameter in zip(filters, parameter_list):
            data = _decode_filter(data, str(name), parameter, self)
        return data

    def pages(self) -> list[tuple[dict[str, Any], dict[str, Any]]]:
        catalog = next(
            (
                value
                for value in self.objects.values()
                if isinstance(value, dict) and value.get("Type") == "Catalog"
            ),
            None,
        )
        found: list[tuple[dict[str, Any], dict[str, Any]]] = []

        def walk(node: Any, inherited: dict[str, Any]) -> None:
            node = self.resolve(node)
            if not isinstance(node, dict):
                return
            resources = self.resolve(node.get("Resources", inherited))
            if not isinstance(resources, dict):
                resources = inherited
            if node.get("Type") == "Pages" or "Kids" in node:
                kids = self.resolve(node.get("Kids")) or []
                if isinstance(kids, list):
                    for kid in kids:
                        walk(kid, resources)
                return
            if node.get("Type") == "Page" or "Contents" in node:
                found.append((node, resources))

        if isinstance(catalog, dict):
            walk(catalog.get("Pages"), {})
        if not found:
            for value in self.objects.values():
                if isinstance(value, dict) and value.get("Type") == "Page":
                    resources = self.resolve(value.get("Resources")) or {}
                    found.append((value, resources if isinstance(resources, dict) else {}))
        return found


def _utf16(value: bytes) -> str:
    try:
        return value.decode("utf-16-be")
    except UnicodeDecodeError:
        return value.decode("latin-1", "replace")


def _tounicode(document: PdfDocument, stream: Stream) -> dict[bytes, str]:
    try:
        text = document.decode_stream(stream).decode("latin-1", "replace")
    except PdfError:
        return {}
    mapping: dict[bytes, str] = {}
    try:
        return _parse_cmap(text, mapping)
    except (ValueError, IndexError, TypeError):
        return mapping


def _parse_cmap(text: str, mapping: dict[bytes, str]) -> dict[bytes, str]:
    for block in re.findall(r"beginbfchar(.*?)endbfchar", text, re.S):
        for source, target in re.findall(r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block):
            mapping[bytes.fromhex(source)] = _utf16(bytes.fromhex(target))
    range_pattern = re.compile(
        r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*(?:<([0-9A-Fa-f]+)>|\[([^\]]*)\])",
        re.S,
    )
    for block in re.findall(r"beginbfrange(.*?)endbfrange", text, re.S):
        for source, target, base_hex, array_text in range_pattern.findall(block):
            try:
                start_code = int(source, 16)
                end_code = int(target, 16)
            except ValueError:
                continue
            if base_hex:
                base = bytes.fromhex(base_hex)
                if not base:
                    continue
                base_number = int.from_bytes(base, "big")
                width = len(base)
                for offset, code in enumerate(range(start_code, end_code + 1)):
                    mapping[code.to_bytes(width, "big")] = _utf16(
                        (base_number + offset).to_bytes(width, "big")
                    )
            elif array_text:
                values = re.findall(r"<([0-9A-Fa-f]+)>", array_text)
                for code, value in zip(
                    range(start_code, end_code + 1), values, strict=False
                ):
                    try:
                        raw = bytes.fromhex(value)
                    except ValueError:
                        continue
                    mapping[code.to_bytes(len(raw), "big")] = _utf16(raw)
    return mapping


def _fonts(document: PdfDocument, resources: dict[str, Any]) -> dict[str, FontInfo]:
    fonts: dict[str, FontInfo] = {}
    font_dict = document.resolve(resources.get("Font"))
    if not isinstance(font_dict, dict):
        return fonts
    for name, reference in font_dict.items():
        font = document.resolve(reference)
        if not isinstance(font, dict):
            continue
        subtype = font.get("Subtype")
        to_unicode = document.resolve(font.get("ToUnicode"))
        cmap = _tounicode(document, to_unicode) if isinstance(to_unicode, Stream) else None
        fonts[str(name)] = FontInfo(cmap=cmap, two_byte=subtype == "Type0")
    return fonts


def _text(value: bytes, font: FontInfo | None) -> str:
    if value.startswith(b"\xfe\xff"):
        return _utf16(value[2:])
    if font and font.cmap:
        width = 2 if font.two_byte else 1
        pieces: list[str] = []
        mapped = False
        for index in range(0, len(value), width):
            code = value[index : index + width]
            if code in font.cmap:
                pieces.append(font.cmap[code])
                mapped = True
            else:
                pieces.append(code.decode("cp1252", "replace"))
        if mapped:
            return "".join(pieces)
    return value.decode("cp1252", "replace")


def _extract_fragments(content: bytes, fonts: dict[str, FontInfo]) -> list[Fragment]:
    fragments: list[Fragment] = []
    operands: list[Any] = []
    array: list[Any] | None = None
    x = 0.0
    y = 0.0
    line_x = 0.0
    line_y = 0.0
    leading = 14.4
    font_size = 0.0
    current_font: FontInfo | None = None
    lexer = Lexer(content)
    while True:
        token = lexer.next()
        if token is None:
            break
        if token.kind == "array_start":
            array = []
            continue
        if token.kind == "array_end":
            if array is not None:
                operands.append(array)
                array = None
            continue
        if array is not None:
            array.append(parse_value(lexer, token))
            continue
        if token.kind == "dict_start":
            try:
                parse_value(lexer, token)
            except PdfError:
                pass
            continue
        if token.kind != "word":
            operands.append(token.value)
            continue

        operator = token.value
        try:
            if operator == "BT":
                x = y = line_x = line_y = 0.0
            elif operator == "Tf" and len(operands) >= 2:
                current_font = fonts.get(str(operands[-2]))
                font_size = float(operands[-1])
            elif operator == "TL" and operands:
                leading = float(operands[-1])
            elif operator == "Tm" and len(operands) >= 6:
                x = line_x = float(operands[-2])
                y = line_y = float(operands[-1])
            elif operator in ("Td", "TD") and len(operands) >= 2:
                line_x += float(operands[-2])
                line_y += float(operands[-1])
                x, y = line_x, line_y
                if operator == "TD":
                    leading = -float(operands[-1])
            elif operator == "T*":
                line_y -= leading
                x, y = line_x, line_y
            elif operator == "Tj" and operands and isinstance(operands[-1], bytes):
                fragments.append(
                    Fragment(x, y, _text(operands[-1], current_font), font_size)
                )
            elif operator == "TJ" and operands and isinstance(operands[-1], list):
                text = "".join(
                    _text(item, current_font)
                    for item in operands[-1]
                    if isinstance(item, bytes)
                )
                if text:
                    fragments.append(Fragment(x, y, text, font_size))
            elif operator in ("'", '"') and operands and isinstance(operands[-1], bytes):
                line_y -= leading
                x, y = line_x, line_y
                fragments.append(
                    Fragment(x, y, _text(operands[-1], current_font), font_size)
                )
        except (TypeError, ValueError):
            pass
        operands.clear()
    return fragments



def _group_rows(fragments: list[Fragment], tolerance: float = 3.0) -> list[Row]:
    ordered = sorted(
        (fragment for fragment in fragments if fragment.text.strip()),
        key=lambda item: (-item.y, item.x),
    )
    rows: list[Row] = []
    for fragment in ordered:
        if rows and abs(rows[-1].y - fragment.y) <= tolerance:
            rows[-1].fragments.append(fragment)
        else:
            rows.append(Row(fragment.y, [fragment]))
    for row in rows:
        row.fragments.sort(key=lambda item: item.x)
    return rows


def _anchors(rows: list[Row], tolerance: float = 9.0) -> list[float]:
    positions = sorted(
        fragment.x
        for row in rows
        if len([item for item in row.fragments if item.text.strip()]) >= 2
        for fragment in row.fragments
        if fragment.text.strip()
    )
    clusters: list[list[float]] = []
    for position in positions:
        if not clusters or position - clusters[-1][-1] > tolerance:
            clusters.append([position])
        else:
            clusters[-1].append(position)
    candidates = [statistics.median(cluster) for cluster in clusters]
    supported: list[float] = []
    for candidate in candidates:
        count = sum(
            1
            for row in rows
            if any(
                fragment.text.strip() and abs(fragment.x - candidate) <= tolerance
                for fragment in row.fragments
            )
        )
        if count >= min(2, len(rows)):
            supported.append(candidate)
    return supported


def _row_columns(row: Row, anchors: list[float], tolerance: float = 12.0) -> list[tuple[int, Fragment]]:
    result: list[tuple[int, Fragment]] = []
    for fragment in row.fragments:
        if not fragment.text.strip():
            continue
        index = min(
            range(len(anchors)),
            key=lambda item: abs(anchors[item] - fragment.x),
        )
        if abs(anchors[index] - fragment.x) <= tolerance:
            result.append((index, fragment))
    return result


def _vertical_cluster(rows: list[Row]) -> list[Row]:
    if len(rows) < 2:
        return rows
    ordered = sorted(rows, key=lambda row: -row.y)
    gaps = [abs(ordered[index].y - ordered[index + 1].y) for index in range(len(ordered) - 1)]
    typical = statistics.median(gaps) if gaps else 0
    threshold = max(16.0, min(60.0, typical * 1.8))
    clusters: list[list[Row]] = [[ordered[0]]]
    for row in ordered[1:]:
        if clusters[-1][-1].y - row.y > threshold:
            clusters.append([row])
        else:
            clusters[-1].append(row)
    return max(clusters, key=len)


def _body_size(rows: list[Row]) -> float | None:
    sizes = [
        round(fragment.size, 1)
        for row in rows
        for fragment in row.fragments
        if fragment.text.strip() and fragment.size > 0
    ]
    if not sizes:
        return None
    return Counter(sizes).most_common(1)[0][0]


def _filter_by_size(rows: list[Row]) -> list[Row]:
    body = _body_size(rows)
    if body is None:
        return rows
    limit = body * 1.5
    filtered: list[Row] = []
    for row in rows:
        fragments = [
            fragment
            for fragment in row.fragments
            if fragment.size <= 0 or fragment.size <= limit
        ]
        if fragments:
            filtered.append(Row(row.y, fragments))
    return filtered


def _table_rows(rows: list[Row]) -> list[list[str]]:
    rows = _filter_by_size(rows)
    anchors = _anchors(rows)
    if len(anchors) < 2:
        return []
    candidates = [row for row in rows if len(_row_columns(row, anchors)) >= 2]
    if not candidates:
        return []
    cluster = _vertical_cluster(candidates)
    refined = _anchors(cluster)
    if len(refined) >= 2:
        anchors = refined
        cluster = [row for row in cluster if len(_row_columns(row, anchors)) >= 2]
    if not cluster:
        return []

    output: list[list[str]] = []
    for row in cluster:
        cells: list[list[str]] = [[] for _ in anchors]
        for index, fragment in _row_columns(row, anchors):
            cells[index].append(fragment.text.strip())
        values = [" ".join(parts).strip() for parts in cells]
        if any(values):
            output.append(values)
    if not output:
        return []

    while output and sum(1 for value in output[0] if value) < len(anchors):
        output.pop(0)
    if not output:
        return []
    header = output[0]
    cleaned = [header]
    for values in output[1:]:
        if values == header:
            continue
        if _is_summary(values):
            continue
        cleaned.append(values)
    return cleaned


SUMMARY = re.compile(
    r"^(?:(?:grand\s+)?total|subtotal|sub-total|tax|vat|amount\s+due|"
    r"balance\s+due|invoice\s+total|shipping|discount)\b",
    re.I,
)


def _is_summary(values: list[str]) -> bool:
    filled = [value.strip() for value in values if value.strip()]
    if not filled:
        return False
    return any(SUMMARY.match(value) for value in filled[:2])


def _page_content(document: PdfDocument, page: dict[str, Any]) -> bytes:
    contents = document.resolve(page.get("Contents"))
    if contents is None:
        return b""
    references = contents if isinstance(contents, list) else [contents]
    chunks: list[bytes] = []
    for reference in references:
        stream = document.resolve(reference)
        if isinstance(stream, Stream):
            chunks.append(document.decode_stream(stream))
    return b"\n".join(chunks)


def parse_pdf(path: Path, page_number: int) -> list[Page]:
    try:
        pdf = path.read_bytes()
    except OSError as error:
        raise PdfError(f"cannot read `{path}`: {error}") from error
    if not pdf.startswith(b"%PDF"):
        raise PdfError(f"`{path}` is not a PDF file")
    document = PdfDocument(pdf)
    pages = document.pages()
    if not pages:
        raise PdfError(f"`{path}` has no readable pages")
    if page_number > len(pages):
        raise PdfError(
            f"page {page_number} does not exist; this PDF has {len(pages)} page(s)"
        )
    selected = list(enumerate(pages, start=1)) if page_number == 0 else [(page_number, pages[page_number - 1])]
    result: list[Page] = []
    for number, (page, resources) in selected:
        content = _page_content(document, page)
        if not content:
            result.append(Page(number, []))
        else:
            result.append(Page(number, _extract_fragments(content, _fonts(document, resources))))
    return result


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
        emitted = False
        seen_headers: set[tuple[str, ...]] = set()
        for page in pages:
            rows = _table_rows(_group_rows(page.fragments))
            if not rows:
                if args.page == 0:
                    continue
                raise PdfError(f"page {page.number} has no positioned table text")
            table_header = rows[0]
            data_rows = rows[1:]
            emit_header = True
            if args.page == 0:
                header_key = tuple(table_header)
                if header_key in seen_headers:
                    emit_header = False
                else:
                    seen_headers.add(header_key)
                if not data_rows and not emit_header:
                    continue
            emitted = True
            if args.format == "json":
                records = [dict(zip(table_header, row, strict=False)) for row in data_rows]
                print(json.dumps({"page": page.number, "header": table_header, "rows": records}))
            else:
                output = io.StringIO()
                writer = csv.writer(output, lineterminator="\n")
                if emit_header:
                    writer.writerow(table_header)
                writer.writerows(data_rows)
                print(output.getvalue(), end="")
        if not emitted:
            raise PdfError("no positioned table text was found in the selected page(s)")
    except PdfError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    except (ValueError, IndexError, TypeError, UnicodeError, RecursionError) as error:
        print(f"error: invalid PDF structure: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
