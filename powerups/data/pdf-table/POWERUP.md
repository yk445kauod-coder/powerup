---
name: pdf-table
description: Extract a positioned text table from a PDF page without external PDF packages.
---

# pdf-table

Extract a table from a PDF page when the cells are laid out with text
coordinates. The extractor is self-contained: it uses only the Python standard
library, so an agent can add this capability without installing a PDF package.

## When to use it

Use this powerup for digitally generated PDFs with selectable text arranged in
columns. Do not use it for scanned images or PDFs that need OCR.

## Inputs

- `pdf` — path to the PDF file.
- `format` — `csv` (default) or `json`.
- `page` — 1-based page number, or `0` for all content streams.

## Usage

```sh
powerup run pdf-table --input pdf=report.pdf --input format=csv
powerup run pdf-table --input pdf=report.pdf --input format=json --input page=1
```

CSV is written to stdout, with the first row treated as the header. JSON returns
`{"page": 1, "header": [...], "rows": [{...}]}`.

## How it works

The extractor decodes Flate, ASCII85 and ASCIIHex streams, reads the common PDF
text operators (`Tm`, `Td`, `T*`, `Tj`, `TJ`, `'`, `"`), groups fragments by
their y coordinate, and assigns fragments to columns by x coordinate.

## Limits

- No OCR.
- Complex font encodings, object streams, and vector-drawn tables are not
  supported.
- Multi-line cells are flattened with a space.
- A table must have at least one positioned text row.

When a PDF is outside these limits, the command exits with code 2 and a clear
message instead of producing a misleading table.

## Tests

```sh
powerup test powerups/data/pdf-table
```

The fixture `fixtures/simple-table.pdf` is intentionally checked in so the
capability can be verified offline.
