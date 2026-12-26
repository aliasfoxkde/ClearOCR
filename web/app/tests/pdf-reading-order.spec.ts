import { expect, test } from "@playwright/test";
import { reconstructReadingOrder, type ExtractedPdfTextItem } from "../features/pdf-reading-order";

// PDF.js text-item transform is [a, b, c, d, e, f]; e (index 4) is x and
// f (index 5) is y in PDF user space (y grows upward).
function item(text: string, x: number, y: number, overrides: Partial<ExtractedPdfTextItem> = {}): ExtractedPdfTextItem {
  return { text, transform: [1, 0, 0, 1, x, y], width: 40, height: 12, hasEOL: false, dir: "1 0 -1 0", ...overrides };
}

test("orders lines top-to-bottom even when the content stream is reversed", () => {
  // The generator drew the bottom line first, so PDF.js emits items in
  // reverse visual order. The heuristic must still read top-to-bottom.
  const items = [
    item("Bottom line", 100, 100),
    item("Middle line", 100, 400),
    item("Top line", 100, 700),
  ];
  expect(reconstructReadingOrder(items)).toBe("Top line\nMiddle line\nBottom line");
});

test("sorts items left-to-right within a line regardless of stream order", () => {
  const items = [
    item("world", 200, 700),
    item("hello", 100, 700),
  ];
  expect(reconstructReadingOrder(items)).toBe("helloworld");
});

test("interleaves two columns by row, left column first within each row", () => {
  // Documented heuristic behaviour: columns that share row y positions are
  // grouped by row, and the left column precedes the right column in each row.
  const items = [
    item("L1", 100, 700),
    item("R1", 400, 700),
    item("L2", 100, 650),
    item("R2", 400, 650),
  ];
  expect(reconstructReadingOrder(items)).toBe("L1R1\nL2R2");
});

test("honours the hasEOL flag to force a line break between close rows", () => {
  // The two rows are within the y-proximity threshold, but the first item's
  // hasEOL flag must still split them into separate lines.
  const items = [
    item("Line A", 100, 700, { hasEOL: true }),
    item("Line B", 100, 698, { hasEOL: false }),
  ];
  expect(reconstructReadingOrder(items)).toBe("Line A\nLine B");
});

test("returns an empty string for empty and whitespace-only input", () => {
  expect(reconstructReadingOrder([])).toBe("");
  expect(reconstructReadingOrder([item("   ", 100, 700), item("\t", 100, 600)])).toBe("");
});

test("does not crash and stays deterministic on malformed transforms", () => {
  // Damaged or hand-built PDFs can yield NaN, missing, or short transforms.
  // Coordinates sanitize to 0 so grouping and sorting remain finite.
  const items: ExtractedPdfTextItem[] = [
    item("Valid", 100, 700),
    { text: "BadNaN", transform: [1, 0, 0, 1, Number.NaN, 200], width: 10, height: 10, hasEOL: false, dir: "" },
    { text: "Short", transform: [1, 0, 0, 1, 50], width: 10, height: 10, hasEOL: false, dir: "" },
    { text: "Empty", transform: [], width: 10, height: 10, hasEOL: false, dir: "" },
  ];
  // "Valid" keeps y=700. "BadNaN" has a NaN x (sanitized to 0) but y=200.
  // "Short" (x=50) and "Empty" (x=0, y missing->0) share the y=0 line and sort
  // by x. The output is stable across runs and never throws.
  const first = reconstructReadingOrder(items);
  expect(first).toBe(reconstructReadingOrder(items));
  expect(first.startsWith("Valid\n")).toBe(true);
  expect(first).toContain("BadNaN");
  expect(first).toContain("Short");
  expect(first).toContain("Empty");
});

test("falls back to a median-glyph-height threshold when hasEOL is absent", () => {
  // No hasEOL flags: items within half the median glyph height share a line,
  // items further apart start a new line.
  const items = [
    item("same row a", 100, 700),
    item("same row b", 180, 704), // within 6pt of 700
    item("next row", 100, 600), // far below
  ];
  expect(reconstructReadingOrder(items)).toBe("same row asame row b\nnext row");
});