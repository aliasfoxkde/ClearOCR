// Generates searchable-PDF exports from repository fixtures using the real
// export module (web/app/features/searchable-pdf.ts) and real PDF.js geometry,
// then verifies invisible-layer alignment by reading Tm operators back from
// the exported content streams.
//
// The harness mirrors the browser pipeline:
//  - OCR raster geometry reproduces LocalPdfDocument.renderPage's scale
//    selection (max 4x, 2 MPixel budget, 0.98 shrink loop).
//  - Each rendered page becomes its own single-page review document whose
//    lines carry pageIndex 0, exactly like pdf-intake.ts.
//  - hadEmbeddedText is detected with PDF.js getTextContent, like the app.
// Review lines are synthesized (horizontal text bands) because the property
// under test is artwork preservation and layer alignment, not recognition
// quality; real-OCR line placement is covered by the Playwright e2e suite.
//
// Run via run.sh (node export-searchable.mjs && python3 visual_regression.py).

import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import { PDFDocument, PDFRawStream, PDFArray, PDFRef, decodePDFRawStream } from "pdf-lib";
import { buildSearchablePdf } from "../../web/app/features/searchable-pdf.ts";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, "../..");
const fixtureDir = resolve(repoRoot, "web/app/tests/fixtures");
const outputDir = resolve(here, "output");
mkdirSync(outputDir, { recursive: true });

// Mirrors web/app/features/pdf-document.ts render limits.
const MAX_PREVIEW_PIXELS = 2_000_000;
const MAX_OCR_SCALE = 4;

// Fixtures chosen to exercise both export paths:
//  - empty-text-layer.pdf: vector artwork, no embedded text -> every page
//    receives an invisible layer (alignment + visual regression).
//  - mixed-text-and-image.pdf: page 1 carries embedded text (copied as-is,
//    never re-layered), page 2 is image-only (receives a layer).
const FIXTURES = ["empty-text-layer.pdf", "mixed-text-and-image.pdf"];

// Reproduces LocalPdfDocument.renderPage's scale selection so harness geometry
// matches the browser pipeline exactly.
function computeOcrGeometry(page) {
  const unit = page.getViewport({ scale: 1 });
  let scale = Math.min(MAX_OCR_SCALE, Math.sqrt(MAX_PREVIEW_PIXELS / (unit.width * unit.height)));
  let viewport = page.getViewport({ scale });
  let width = Math.max(1, Math.ceil(viewport.width));
  let height = Math.max(1, Math.ceil(viewport.height));
  for (let attempt = 0; width * height > MAX_PREVIEW_PIXELS && attempt < 8; attempt += 1) {
    scale *= 0.98;
    viewport = page.getViewport({ scale });
    width = Math.max(1, Math.ceil(viewport.width));
    height = Math.max(1, Math.ceil(viewport.height));
  }
  return { rasterWidth: width, rasterHeight: height, viewportTransform: viewport.transform.slice() };
}

// Synthesizes review lines shaped like real OCR output: horizontal text bands
// inside page margins. Pure ASCII so the WinAnsi encoder never substitutes.
function synthesizeLines(rasterWidth, rasterHeight) {
  const lines = [];
  const marginX = rasterWidth * 0.1;
  const lineCount = 8;
  const top = rasterHeight * 0.1;
  const band = (rasterHeight * 0.65) / lineCount;
  for (let i = 0; i < lineCount; i += 1) {
    const text = `Visual regression line ${i + 1} - the quick brown fox jumps over the lazy dog`;
    lines.push({
      pageIndex: 0,
      lineId: `line-${i + 1}`,
      rawText: text,
      currentText: text,
      state: "Accepted",
      initialState: "Accepted",
      selected: true,
      bounds: {
        x: marginX,
        y: top + i * band,
        width: rasterWidth - 2 * marginX,
        height: band * 0.6,
      },
    });
  }
  return lines;
}

// Independent re-implementation of the export module's raster->PDF mapping,
// used to cross-check the operators written into the exported streams.
function invertTransform([a, b, c, d, e, f]) {
  const det = a * d - b * c;
  if (!Number.isFinite(det) || det === 0) throw new Error("degenerate viewport transform");
  return {
    a: d / det,
    b: -b / det,
    c: -c / det,
    d: a / det,
    e: (c * f - d * e) / det,
    f: (b * e - a * f) / det,
  };
}

function expectedBaseline(inverse, bounds) {
  const corners = [
    [bounds.x, bounds.y],
    [bounds.x + bounds.width, bounds.y],
    [bounds.x, bounds.y + bounds.height],
    [bounds.x + bounds.width, bounds.y + bounds.height],
  ].map(([x, y]) => ({
    x: inverse.a * x + inverse.c * y + inverse.e,
    y: inverse.b * x + inverse.d * y + inverse.f,
  }));
  return {
    x: Math.min(...corners.map((corner) => corner.x)),
    y: Math.min(...corners.map((corner) => corner.y)),
  };
}

// Content-stream decoding mirrors web/app/tests/pdf-intake.spec.ts.
function decodeStream(stream) {
  const flate = decodePDFRawStream(stream);
  flate.readBlock();
  return Buffer.from(flate.buffer).toString("latin1");
}

function decodePageContents(doc, pageIndex) {
  const contents = doc.getPage(pageIndex).node.Contents();
  if (!contents) return "";
  if (contents instanceof PDFRawStream) return decodeStream(contents);
  if (contents instanceof PDFArray) {
    const parts = [];
    for (let i = 0; i < contents.size(); i += 1) {
      const ref = contents.get(i);
      if (ref instanceof PDFRef) {
        const resolved = doc.context.lookup(ref);
        if (resolved instanceof PDFRawStream) parts.push(decodeStream(resolved));
      }
    }
    return parts.join("\n");
  }
  return String(contents);
}

// The export writes one identity-rotation text matrix per line:
// setTextMatrix(1, 0, 0, 1, x, y) -> "1 0 0 1 x y Tm".
const TM_PATTERN = /1 0 0 1 (-?[\d.]+) (-?[\d.]+) Tm/g;

function extractTextPositions(streamText) {
  const positions = [];
  for (const match of streamText.matchAll(TM_PATTERN)) {
    positions.push({ x: Number(match[1]), y: Number(match[2]) });
  }
  return positions;
}

// Baseline positions must round-trip within this tolerance (PDF points).
const ALIGN_TOLERANCE_PT = 0.5;

async function processFixture(fixtureName) {
  const fixturePath = resolve(fixtureDir, fixtureName);
  const base = fixtureName.replace(/\.pdf$/i, "");
  const sourceBytes = readFileSync(fixturePath);
  // PDF.js may detach the buffer it is given; hand it a copy and keep an
  // independent ArrayBuffer for the export (mirrors LocalPdfDocument).
  const pdfjsData = new Uint8Array(sourceBytes.length);
  pdfjsData.set(sourceBytes);
  const sourceArrayBuffer = sourceBytes.buffer.slice(
    sourceBytes.byteOffset,
    sourceBytes.byteOffset + sourceBytes.byteLength,
  );

  const loadingTask = getDocument({ data: pdfjsData, enableXfa: false });
  const pdfjsDoc = await loadingTask.promise;

  const pages = [];
  const documents = [];
  const sharedSource = { bytes: sourceArrayBuffer, name: fixtureName };
  try {
    for (let i = 1; i <= pdfjsDoc.numPages; i += 1) {
      const page = await pdfjsDoc.getPage(i);
      const geometry = computeOcrGeometry(page);
      const textContent = await page.getTextContent();
      const hadEmbeddedText = textContent.items.some(
        (item) => typeof item.str === "string" && item.str.trim().length > 0,
      );
      const lines = synthesizeLines(geometry.rasterWidth, geometry.rasterHeight);
      pages.push({
        index: i - 1,
        ...geometry,
        hadEmbeddedText,
        lineCount: lines.length,
        lines,
      });
      documents.push({
        fileName: `${base} - page ${i}.png`,
        document: { pages: [{ width: geometry.rasterWidth, height: geometry.rasterHeight }] },
        lines,
        pdfSource: {
          source: sharedSource,
          pages: [{ index: i - 1, ...geometry, hadEmbeddedText }],
        },
      });
    }
  } finally {
    await loadingTask.destroy();
  }

  const exported = await buildSearchablePdf(documents, { kind: "all" });
  const exportPath = resolve(outputDir, `${base}.exported.pdf`);
  writeFileSync(exportPath, Buffer.from(exported));

  // Alignment read-back: pages without embedded text receive the invisible
  // layer; verify every synthesized line's expected baseline appears as a Tm
  // operator in the exported content stream (independent inverse transform).
  const exportedDoc = await PDFDocument.load(new Uint8Array(exported));
  const alignment = [];
  for (const pageInfo of pages) {
    if (pageInfo.hadEmbeddedText) {
      alignment.push({ page: pageInfo.index, layerAdded: false, checked: false });
      continue;
    }
    const streamText = decodePageContents(exportedDoc, pageInfo.index);
    const positions = extractTextPositions(streamText);
    const inverse = invertTransform(pageInfo.viewportTransform);
    let maxError = 0;
    let missing = 0;
    for (const line of pageInfo.lines) {
      const expected = expectedBaseline(inverse, line.bounds);
      let best = Infinity;
      for (const position of positions) {
        const error = Math.max(
          Math.abs(position.x - expected.x),
          Math.abs(position.y - expected.y),
        );
        if (error < best) best = error;
      }
      if (best > ALIGN_TOLERANCE_PT) missing += 1;
      else maxError = Math.max(maxError, best);
    }
    alignment.push({
      page: pageInfo.index,
      layerAdded: true,
      checked: true,
      lines: pageInfo.lines.length,
      missing,
      maxErrorPt: Number(maxError.toFixed(4)),
    });
  }

  return {
    fixture: fixtureName,
    source: fixturePath,
    exported: exportPath,
    pageCount: pages.length,
    pages: pages.map(({ lines, ...rest }) => rest),
    alignment,
  };
}

const commit = execSync("git rev-parse HEAD", { cwd: repoRoot, encoding: "utf8" }).trim();
const results = [];
for (const fixture of FIXTURES) {
  const result = await processFixture(fixture);
  results.push(result);
  const layered = result.alignment.filter((entry) => entry.layerAdded).length;
  console.log(
    `exported ${fixture}: ${result.pageCount} page(s), ${layered} layered, ` +
      `alignment ${result.alignment.map((entry) => (entry.checked ? `p${entry.page}:max ${entry.maxErrorPt}pt,missing ${entry.missing}` : `p${entry.page}:no-layer`)).join(", ")}`,
  );
}

const manifest = {
  generated: new Date().toISOString(),
  commit,
  node: process.version,
  fixtures: results,
};
writeFileSync(resolve(outputDir, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
console.log(`manifest written to ${resolve(outputDir, "manifest.json")}`);