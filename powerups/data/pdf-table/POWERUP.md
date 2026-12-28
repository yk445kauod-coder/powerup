---
name: pdf-table
description: Extract positioned tables from text, compressed, encrypted, vector-ruled, or image-only scanned PDF pages with a Rust/WebAssembly guest and an embedded OCR engine.
license: MIT
compatibility: Runs as an isolated WebAssembly guest in the Powerup host; no Python, WASI filesystem, or network access is required.
metadata:
  version: 0.5.0
  author: Powerup Library
  category: data
  tags: pdf, tables, extraction, data, wasm, rust, encryption, vector, scanned, ocr, jpeg, ccitt
---

# pdf-table

Extract the rows of a positioned text table from a PDF page and return them as
CSV or JSON. The implementation is Rust compiled to WebAssembly; the PDF bytes
are passed by the host, so the guest never opens the filesystem itself.

Use it for invoices, statements, reports, exports, and scanned documents. Pages
that already carry an invisible OCR text layer are parsed directly. Image-only
scans are decoded and read by the embedded OCR engine, so the powerup works
offline with no external OCR package or text-layer pass.

## Quick start

```sh
powerup run pdf-table --input pdf=report.pdf
powerup run pdf-table --input pdf=report.pdf --input page=2
powerup run pdf-table --input pdf=report.pdf --input page=0 --input format=json
powerup run pdf-table --input pdf=locked.pdf --input password=open-sesame
powerup run pdf-table --input pdf=scan.pdf --input ocr=always
powerup run pdf-table --input pdf=report.pdf --input ocr=off
```

The path resolves from the directory where you ran `powerup`, including for an
installed copy of this powerup.

## Inputs

| Name | Type | Required | Default | Accepted values |
| --- | --- | :---: | --- | --- |
| `pdf` | `path` | yes | — | Path to a PDF file |
| `format` | `string` | no | `csv` | `csv`, `json` |
| `page` | `integer` | no | `1` | `1` through the page count, or `0` for every page |
| `password` | `string` | no | — | User or owner password for an encrypted PDF |
| `ocr` | `string` | no | `auto` | `auto`, `always`, `off` |

The package rejects unknown inputs before the Wasm guest starts. A relative
`pdf` path is resolved against the caller's working directory.

## Output contract

### CSV

The first row is the detected header. Each following row is one data row. Fields
are quoted only when they contain a comma, a double quote, CR, or LF; embedded
quotes are doubled.

```csv
Product,Qty,Price
Widget,2,10.00
Gadget,1,20.00
Cable,3,5.00
```

### JSON

One JSON object is written per selected page:

```json
{"page": 1, "header": ["Product", "Qty", "Price"], "rows": [{"Product": "Widget", "Qty": "2", "Price": "10.00"}]}
```

`page` is the real 1-based page number, even with `page=0`. With `page=0`, a
repeated table header on a continuation page is emitted only once.

## What the extractor does

The pipeline is deliberately narrow and ordered:

1. Parse indirect PDF objects, dictionaries, arrays, references, literal strings,
   hexadecimal strings, and object streams (`/Type /ObjStm`).
2. Walk the catalog and page tree instead of counting streams, and inherit
   `/Resources` from parent page-tree nodes.
3. Decode `FlateDecode`, `ASCII85Decode`, `ASCIIHexDecode`,
   `RunLengthDecode`, and `LZWDecode` streams, including PNG predictors on Flate
   data. Image XObjects additionally decode JPEG (`DCTDecode`), CCITT Group 3/4
   fax, raw gray/RGB/CMYK, indexed, and image-mask samples.
4. Read text operators `Tm`, `Td`, `TD`, `T*`, `Tj`, `TJ`, `'`, and `"` with
   their text matrices and the current transformation matrix. Apply `/ToUnicode`
   CMaps for simple and composite fonts.
5. Decode PDF Standard Security Handler dictionaries for RC4 40/128-bit,
   AES-128, and AES-256 revisions 5 and 6. Both user and owner passwords are
   accepted; the file key is recovered from `/UE` or `/OE` and streams and
   strings are decrypted before parsing.
6. Track stroked and filled path segments (`m`, `l`, `re`, `S`, `s`, `B`, `f`)
   and use vertical rules as column boundaries when a table is drawn with vector
   grid lines. Text cells still supply the values.
7. When a page has no text layer, locate its placed images through `Do` and the
   current transformation matrix, decode them, and run the embedded OCR engine:
   Otsu binarization, skew estimation, connected-component glyph segmentation,
   line/word grouping, baseline handling, and six-font template classification.
   OCR word boxes and long image lines are converted back into PDF page
   coordinates so the same table reconstruction is used for scans and text.
8. Group fragments into rows by baseline, learn column anchors from rows with at
   least two positioned cells, keep the densest vertical table band, and discard
   page titles, footers, repeated headers, and summary rows.
9. Emit CSV or JSON from the cleaned rows.

The parser is built for table pages, not for reconstructing reading order in
flowing prose. Searchable scans work because their invisible OCR text is parsed
exactly like ordinary positioned text. Image-only scans use the same row and
column reconstruction after the embedded OCR engine supplies positioned words.

## Files

| File | Role |
| --- | --- |
| `powerup.yaml` | Manifest: inputs, Wasm artifact, source, timeout |
| `POWERUP.md` | This contract |
| `src/lib.rs` | Wasm ABI: request decoding, input validation, output formatting |
| `src/pdf.rs` | PDF lexer, object reader, stream filters, page tree, text extraction, image placement |
| `src/image.rs` | JPEG/CCITT/raw/LZW image decoding and grayscale conversion |
| `src/ocr.rs` | Embedded OCR: skew, segmentation, line/word grouping, template classification |
| `src/ocr_templates.bin` | Compact DejaVu glyph templates embedded in the guest |
| `scripts/build_ocr_templates.py` | Reproducible OCR template generator |
| `src/table.rs` | Row grouping, column anchors, table-band filtering, summary removal |
| `pdf_table.wasm` | Reproducible build of the Rust source |
| `fixtures/*.pdf` | Checked-in PDFs for offline verification |
| `tests/*.yaml` | Declarative end-to-end tests |

### Wasm ABI

The host writes a JSON request into guest memory and calls four exports:

```text
powerup_alloc(len) -> ptr
powerup_run(ptr, len) -> exit_code
powerup_output_ptr() -> ptr
powerup_output_len() -> len
```

The request contains `inputs`, the caller `cwd`, and base64 `files` for declared
`path` inputs. The response contains `stdout`, `stderr`, and `exit_code`. The
guest imports no host functions, so it cannot read files, use the network, or
spawn processes.

### Build from source

```sh
rustup target add wasm32-unknown-unknown
powerup build powerups/data/pdf-table
```

`powerup build` runs Cargo for `wasm.source`, then copies the produced
`wasm32-unknown-unknown` module to `wasm.artifact`. The checked-in `.wasm` lets
`powerup install` and `powerup run` work without a Rust toolchain.

## Failure behavior

The command exits `0` on success and `2` on a user or document error. Errors go
to stderr; stdout is never filled with a partial table.

| Situation | Message shape |
| --- | --- |
| Missing file | `cannot read \`<path>\`: ...` |
| Not a PDF | `input is not a PDF file` |
| Page out of range | `page 9 does not exist; this PDF has 3 page(s)` |
| No table on the selected page | `page 1 has no positioned table text` |
| Image-only scan with unreadable pixels | `page 1 is an image-only scan, but the embedded OCR engine could not read any text` |
| Image-only scan with an unsupported image codec | `page 1 is an image-only scan whose image cannot be decoded: ...` |
| OCR explicitly disabled | `page 1 is an image-only scan without an OCR text layer` |
| Encrypted without a password | `PDF is encrypted; the password is missing or incorrect` |
| Wrong password | `PDF is encrypted; the password is missing or incorrect` |
| Unsupported encryption | `unsupported PDF encryption revision ...` |
| Unsupported filter | `unsupported PDF stream filter \`...\`` |
| No multi-column text in any page | `no positioned table text was found; check that the scan contains a readable table` |

## Limits

- The embedded OCR engine recognizes printed Latin text in clean scans. Handwriting,
  very low-resolution faxes, JPX/JPEG 2000, and JBIG2 image data are reported as
  clear errors rather than guessed.
- Password-protected files require the password as an input; there is no
  interactive prompt.
- A font without a usable `/ToUnicode` map falls back to CP1252.
- Multi-line cells are joined with a space.
- A table needs at least two positioned columns.
- Summary rows (`Total`, `Subtotal`, `Tax`, `Amount due`, `Shipping`, `Discount`,
  and close variants) are omitted by design. Compute totals from returned rows.
- `page=0` returns JSON lines for each page rather than one JSON array; this keeps
  the output streamable and matches the CSV behavior.

## Test matrix

```sh
powerup test powerups/data/pdf-table
```

The suite covers:

- a Flate-compressed invoice with a title, footer, and summary row;
- a plain CSV table;
- a heading split into multiple text fragments;
- JSON row objects;
- a two-page table with a repeated header;
- a page tree and page dictionary inside an object stream;
- a composite font decoded through a `/ToUnicode` CMap;
- RC4 40-bit and 128-bit PDFs, AES-128, AES-256 revision 5 user passwords, and
  AES-256 revision 6 owner passwords;
- incorrect and missing password failures;
- a table drawn with vector rules;
- a scanned page with an invisible OCR text layer;
- an image-only RGB/Flate scan read by the embedded OCR engine;
- an image-only JPEG scan read by the embedded OCR engine;
- a deskewed rotated scan;
- an encrypted image-only scan decrypted before OCR.

## Security

The guest runs in the Powerup Wasm interpreter with no imports. The host reads
only the declared `path` input and supplies it as bytes; the guest cannot request
another file. The Wasm timeout is declared in `powerup.yaml` (60 seconds here). OCR and image
decoding happen entirely inside that guest; the host supplies only PDF bytes and
declared path inputs.
