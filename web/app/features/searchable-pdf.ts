// Builds a searchable PDF from recognized PDF pages (APP-023).
//
// The original page artwork is preserved by copying each source page with
// pdf-lib; an invisible text layer (PDF text rendering mode 3) of the reviewed
// lines is overlaid so the result is selectable and full-text searchable.
// Recognized line bounds are captured in raster pixels at OCR render time; the
// PDF.js viewport transform recorded for that render is inverted to map them
// back to unrotated PDF user-space points.
//
// Scope limits (documented, not silently dropped):
//  - Text is drawn with the Helvetica standard font (WinAnsi/Latin-1). Code
//    points outside WinAnsi are replaced with "?" so the export never throws.
//  - Text orientation on rotated pages (/Rotate != 0) is approximate: positions
//    are correct but the glyph baseline is drawn horizontally in user space.
//  - Only pages the user explicitly OCR'd receive a layer. A page that already
//    carries embedded text is not re-layered unless the user OCR'd it, so mixed
//    documents never gain duplicate text from pages they did not process.

import {
  PDFDocument,
  StandardFonts,
  pushGraphicsState,
  popGraphicsState,
  beginText,
  endText,
  setFontAndSize,
  setTextRenderingMode,
  setTextMatrix,
  showText,
  TextRenderingMode,
} from "pdf-lib";

// The subset of the review model the export needs. Declared structurally so this
// module stays independent of the review UI's internal types.
type ExportLine = { pageIndex: number; currentText: string; selected: boolean; bounds: { x: number; y: number; width: number; height: number } };
type ExportDocument = {
  fileName: string;
  document: { pages: { width: number; height: number }[] };
  lines: ExportLine[];
  pdfSource?: {
    source: { bytes: ArrayBuffer; name: string };
    pages: { index: number; rasterWidth: number; rasterHeight: number; viewportTransform: number[]; hadEmbeddedText: boolean }[];
  };
};
type ExportScope = { kind: "all" } | { kind: "selected" } | { kind: "page"; docId: number; pageIndex: number };

// WinAnsi (CP1252) covers Latin-1 plus the printable CP1252 punctuation. Any
// code point outside this set is replaced so pdf-lib's standard-font encoder
// (which throws on unmappable code points) never aborts the export.
const CP1252_EXTRA = new Set([
  0x20ac, // € euro
  0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160, 0x2039, 0x0152, 0x017d,
  0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0x017e, 0x0178,
]);

function toWinAnsiText(text: string): string {
  let out = "";
  for (const char of text) {
    const code = char.codePointAt(0) ?? 0;
    if (code === 0x0a || code === 0x0d || code === 0x09) {
      out += " ";
    } else if (code >= 0x20 && code <= 0x7e) {
      out += char; // printable ASCII
    } else if (code >= 0xa0 && code <= 0xff) {
      out += char; // Latin-1 supplement
    } else if (CP1252_EXTRA.has(code)) {
      out += char; // CP1252 punctuation and letters
    } else {
      out += "?";
    }
  }
  return out;
}

// Inverts the PDF.js viewport transform [a, b, c, d, e, f], which maps unrotated
// PDF user-space points to raster pixels, so raster pixel bounds can be mapped
// back to PDF points. Returns null for a degenerate (singular) matrix.
function invertViewportTransform(transform: number[]): { a: number; b: number; c: number; d: number; e: number; f: number } | null {
  const [a, b, c, d, e, f] = transform;
  const det = a * d - b * c;
  if (!Number.isFinite(det) || det === 0) return null;
  return {
    a: d / det,
    b: -b / det,
    c: -c / det,
    d: a / det,
    e: (c * f - d * e) / det,
    f: (b * e - a * f) / det,
  };
}

// Maps a raster pixel point (top-left origin, y down) to unrotated PDF user
// space (bottom-left origin, y up) using the inverted viewport transform.
function rasterToPdfPoint(inverse: { a: number; b: number; c: number; d: number; e: number; f: number }, x: number, y: number): { x: number; y: number } {
  return {
    x: inverse.a * x + inverse.c * y + inverse.e,
    y: inverse.b * x + inverse.d * y + inverse.f,
  };
}

// Maps a raster line bounding box to an axis-aligned PDF bounding box. Because
// the inverse transform may include rotation, the four corners are mapped and
// their min/max taken so the box stays axis-aligned in PDF space.
function lineBoundsToPdf(inverse: { a: number; b: number; c: number; d: number; e: number; f: number }, bounds: { x: number; y: number; width: number; height: number }): { x: number; y: number; width: number; height: number } {
  const corners = [
    rasterToPdfPoint(inverse, bounds.x, bounds.y),
    rasterToPdfPoint(inverse, bounds.x + bounds.width, bounds.y),
    rasterToPdfPoint(inverse, bounds.x, bounds.y + bounds.height),
    rasterToPdfPoint(inverse, bounds.x + bounds.width, bounds.y + bounds.height),
  ];
  const xs = corners.map((corner) => corner.x);
  const ys = corners.map((corner) => corner.y);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  return { x: minX, y: minY, width: maxX - minX, height: maxY - minY };
}

function scopedLinesFor(documentResult: ExportDocument, scope: ExportScope): ExportLine[] {
  if (scope.kind === "selected") return documentResult.lines.filter((line) => line.selected);
  if (scope.kind === "page") return documentResult.lines.filter((line) => line.pageIndex === scope.pageIndex);
  return documentResult.lines;
}

// Builds the searchable PDF. Returns the serialized bytes. Throws a user-facing
// message when no PDF-sourced document with geometry is present.
export async function buildSearchablePdf(documents: readonly ExportDocument[], scope: ExportScope): Promise<Uint8Array> {
  const pdfDocuments = documents.filter((documentResult) => documentResult.pdfSource);
  if (pdfDocuments.length === 0) {
    throw new Error("Searchable PDF export needs a recognized PDF. Run OCR on a PDF page first.");
  }
  // All recognized PDF pages in one review run share a single source document;
  // use the first source's bytes and name.
  const source = pdfDocuments[0].pdfSource!.source;
  const sourceDoc = await PDFDocument.load(source.bytes);
  const font = await sourceDoc.embedFont(StandardFonts.Helvetica);
  const output = await PDFDocument.create();

  for (const documentResult of pdfDocuments) {
    const pdfSource = documentResult.pdfSource!;
    const lines = scopedLinesFor(documentResult, scope);
    const pageCount = sourceDoc.getPageCount();
    for (const pageGeometry of pdfSource.pages) {
      if (pageGeometry.index >= pageCount) continue;
      const [copiedPage] = await output.copyPages(sourceDoc, [pageGeometry.index]);
      output.addPage(copiedPage);

      // A page that already carries an embedded text layer is copied as-is: its
      // text is already searchable, and overlaying an OCR layer would duplicate
      // it (APP-023 "mixed embedded-text/OCR pages without duplication").
      if (pageGeometry.hadEmbeddedText) continue;

      // Each rendered PDF page is its own single-page review document, so all
      // of this document's scoped lines belong to this one pageGeometry. The
      // document-internal line pageIndex is always 0 here and must not be
      // compared against the real PDF page index.
      if (lines.length === 0) continue;

      const inverse = invertViewportTransform(pageGeometry.viewportTransform);
      if (!inverse) continue;

      const fontKey = copiedPage.node.newFontDictionary(font.name, font.ref);
      const operators = [
        pushGraphicsState(),
        beginText(),
        setTextRenderingMode(TextRenderingMode.Invisible),
      ];
      for (const line of lines) {
        const text = toWinAnsiText(line.currentText);
        if (!text.trim()) continue;
        const pdfBox = lineBoundsToPdf(inverse, line.bounds);
        // Place the baseline at the bottom of the mapped box; size the font to
        // the mapped line height, clamped to a sane range for an invisible layer.
        const fontSize = Math.max(4, Math.min(72, pdfBox.height));
        operators.push(
          setFontAndSize(fontKey, fontSize),
          setTextMatrix(1, 0, 0, 1, pdfBox.x, pdfBox.y),
          showText(font.encodeText(text)),
        );
      }
      operators.push(endText(), popGraphicsState());
      copiedPage.pushOperators(...operators);
    }
  }

  return output.save();
}