// Pure reading-order reconstruction for embedded PDF text. This module has no
// pdfjs-dist, Vite, or browser-global dependencies so the heuristic can be
// unit-tested directly in Node (Playwright) without a rendered page.

export type ExtractedPdfTextItem = {
  text: string;
  transform: readonly number[];
  width: number;
  height: number;
  hasEOL: boolean;
  dir: string;
};

// PDF.js text-item transforms can be malformed for damaged or hand-built PDFs
// (missing entries, NaN/Infinity, or non-numeric values). Reading order must
// stay deterministic and never crash on such input, so every coordinate is
// sanitized to a finite number before it influences grouping or sorting.
function coordinate(value: unknown): number {
  return typeof value === "number" && Number.isFinite(value) ? value : 0;
}

function yOf(item: ExtractedPdfTextItem): number {
  return coordinate(item.transform?.[5]);
}

function xOf(item: ExtractedPdfTextItem): number {
  return coordinate(item.transform?.[4]);
}

// Reconstructs reading-order lines from raw PDF.js text items. PDF.js emits
// items in content-stream order, which is not guaranteed to match visual
// reading order (columns, rotated pages, or out-of-order content streams).
// Items are grouped into lines by their vertical position (using the PDF.js
// hasEOL flag when present, otherwise a y-proximity threshold derived from the
// median glyph height), then sorted within each line by horizontal position.
// Lines are ordered top-to-bottom. This is a deterministic heuristic, not a
// guarantee; the result is labelled as embedded text, never as OCR.
export function reconstructReadingOrder(items: readonly ExtractedPdfTextItem[]): string {
  const visible = items.filter((item) => typeof item.text === "string" && item.text.trim().length > 0);
  if (visible.length === 0) return "";

  // Group items into lines. Prefer the explicit hasEOL flag; fall back to a
  // y-proximity threshold when the flag is absent (some generators omit it).
  const lines: ExtractedPdfTextItem[][] = [];
  let current: ExtractedPdfTextItem[] = [];
  let currentY: number | null = null;
  const heights = visible.map((item) => coordinate(item.height)).filter((height) => height > 0);
  const medianHeight = heights.length
    ? heights.slice().sort((a, b) => a - b)[Math.floor(heights.length / 2)]
    : 12;
  const yThreshold = Math.max(medianHeight * 0.5, 1);

  for (const item of visible) {
    const y = yOf(item);
    if (current.length === 0) {
      current = [item];
      currentY = y;
      continue;
    }
    const explicitBreak = item.hasEOL || (current[current.length - 1]?.hasEOL ?? false);
    const sameLine = currentY !== null && Math.abs(y - currentY) <= yThreshold;
    if (explicitBreak || !sameLine) {
      lines.push(current);
      current = [item];
      currentY = y;
    } else {
      current.push(item);
    }
  }
  if (current.length > 0) lines.push(current);

  // Sort each line left-to-right, then order lines top-to-bottom (PDF y grows
  // upward, so descending y is reading order). Sanitized coordinates keep the
  // comparators finite, so the sort is stable even for malformed input.
  const lineY = (line: readonly ExtractedPdfTextItem[]): number => (line.length > 0 ? yOf(line[0]) : 0);
  const ordered = lines
    .map((line) => line.slice().sort((a, b) => xOf(a) - xOf(b)))
    .sort((a, b) => lineY(b) - lineY(a));

  return ordered
    .map((line) => line.map((item) => item.text).join("").replace(/\s+$/g, ""))
    .filter((line) => line.trim().length > 0)
    .join("\n");
}