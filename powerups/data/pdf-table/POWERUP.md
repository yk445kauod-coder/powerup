---
name: pdf-table
description: Extract a positioned text table from compressed or object-stream PDF pages without external PDF packages.
---

# pdf-table

Extract a table from a PDF page when the cells are laid out with text
coordinates. The extractor is self-contained: it uses only the Python standard
library, so an agent can add this capability without installing a PDF package.
It resolves the page tree, compressed object streams and inherited font
resources, so it works with the compressed PDFs that ordinary tools emit.

## When to use it

Use this powerup for digitally generated PDFs with selectable text arranged in
columns, including Flate-compressed streams and PDF 1.5+ object streams. Do not
use it for scanned images or PDFs that need OCR.

## Inputs

- `pdf` — path to the PDF file.
- `format` — `csv` (default) or `json`.
- `page` — 1-based page number, or `0` for every page.

## Usage

```sh
powerup run pdf-table --input pdf=report.pdf --input format=csv
powerup run pdf-table --input pdf=report.pdf --input format=json --input page=1
```

CSV is written to stdout, with the first row treated as the header. JSON returns
`{"page": 1, "header": [...], "rows": [{...}]}`. With `page=0`, repeated table
headers on continuation pages are emitted only once.

## How it works

The extractor:

1. Scans indirect objects and expands `/Type /ObjStm` object streams.
2. Follows the catalog and page tree to select real page content streams, rather
   than counting every stream in the file.
3. Decodes Flate, ASCII85, ASCIIHex and RunLength streams, including PNG
   predictors where a stream needs them.
4. Reads the common PDF text operators (`Tm`, `Td`, `T*`, `Tj`, `TJ`, `'`, `"`)
   and applies `/ToUnicode` CMaps when a font provides them.
5. Groups fragments by y, learns the table's column anchors, keeps the densest
   vertical table band, and removes page titles, footers, repeated headers and
   summary rows such as `Total` or `Subtotal`.

The last step is intentional: extracted rows are line items, and totals should be
computed by the caller from those rows.

## Limits

- No OCR, encrypted PDFs or vector-drawn tables.
- Fonts without a usable `/ToUnicode` map fall back to CP1252; unusual
  encodings can therefore produce replacement characters or glyph IDs.
- Multi-line cells are flattened with a space.
- The table must have at least two positioned columns; one-column prose is not a
  table.
- Summary rows are omitted by design; compute totals from the returned rows.

When a PDF is outside these limits, the command exits with code 2 and a clear
message instead of producing a misleading table.

## Tests

```sh
powerup test powerups/data/pdf-table
```

The fixtures are intentionally checked in so the capability can be verified
offline: an uncompressed table, a Flate-compressed invoice with page chrome, and
a PDF whose page tree lives in an object stream.
