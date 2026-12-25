import { GlobalWorkerOptions, getDocument, type PDFDocumentLoadingTask, type PDFDocumentProxy, type PDFPageProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import pdfRendererUrl from "pdfjs-dist/build/pdf.renderer.min.mjs?url";

GlobalWorkerOptions.workerSrc = pdfWorkerUrl;
GlobalWorkerOptions.rendererSrc = pdfRendererUrl;

const maxFileBytes = 64 * 1024 * 1024;
const maxPages = 500;
const maxPageSide = 20_000;
const maxPagePixels = 40_000_000;
const maxPreviewPixels = 2_000_000;
const maxOcrScale = 4;

export type PdfPageSummary = {
  index: number;
  widthPoints: number;
  heightPoints: number;
  rotationDegrees: number;
};

export type ExtractedPdfTextItem = {
  text: string;
  transform: readonly number[];
  width: number;
  height: number;
  hasEOL: boolean;
  dir: string;
};

// Reconstructs reading-order lines from raw PDF.js text items. PDF.js emits
// items in content-stream order, which is not guaranteed to match visual
// reading order (columns, rotated pages, or out-of-order content streams).
// Items are grouped into lines by their vertical position (using the PDF.js
// hasEOL flag when present, otherwise a y-proximity threshold derived from the
// median glyph height), then sorted within each line by horizontal position.
// Lines are ordered top-to-bottom. This is a deterministic heuristic, not a
// guarantee; the result is labelled as embedded text, never as OCR.
export function reconstructReadingOrder(items: readonly ExtractedPdfTextItem[]): string {
  const visible = items.filter((item) => item.text.trim().length > 0);
  if (visible.length === 0) return "";

  // PDF.js transform is [a, b, c, d, e, f]; the y position is f (index 5).
  const yOf = (item: ExtractedPdfTextItem): number => item.transform[5] ?? 0;
  const xOf = (item: ExtractedPdfTextItem): number => item.transform[4] ?? 0;

  // Group items into lines. Prefer the explicit hasEOL flag; fall back to a
  // y-proximity threshold when the flag is absent (some generators omit it).
  const lines: ExtractedPdfTextItem[][] = [];
  let current: ExtractedPdfTextItem[] = [];
  let currentY: number | null = null;
  const heights = visible.map((item) => item.height).filter((height) => height > 0);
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
  // upward, so descending y is reading order).
  const ordered = lines
    .map((line) => line.slice().sort((a, b) => xOf(a) - xOf(b)))
    .sort((a, b) => yOf(b[0] ?? { transform: [0, 0, 0, 0, 0, 0] }) - yOf(a[0] ?? { transform: [0, 0, 0, 0, 0, 0] }));

  return ordered
    .map((line) => line.map((item) => item.text).join("").replace(/\s+$/g, ""))
    .filter((line) => line.trim().length > 0)
    .join("\n");
}

function pdfAssetUrl(path: string): string {
  return new URL(`${import.meta.env.BASE_URL}assets/pdfjs/${path}`, window.location.origin).toString();
}

function validatePage(page: PDFPageProxy): PdfPageSummary {
  const [x1, y1, x2, y2] = page.view;
  const widthPoints = Math.abs(x2 - x1);
  const heightPoints = Math.abs(y2 - y1);
  if (!Number.isFinite(widthPoints) || !Number.isFinite(heightPoints) || widthPoints <= 0 || heightPoints <= 0) {
    throw new Error("PDF page has invalid visible dimensions.");
  }
  if (widthPoints > maxPageSide || heightPoints > maxPageSide || widthPoints * heightPoints > maxPagePixels) {
    throw new Error("PDF page dimensions exceed the browser processing limit.");
  }
  return { index: page.pageNumber - 1, widthPoints, heightPoints, rotationDegrees: page.rotate };
}

export class LocalPdfDocument {
  private closed = false;

  private constructor(readonly name: string, private readonly loadingTask: PDFDocumentLoadingTask, private readonly proxy: PDFDocumentProxy) {}

  static async open(file: File): Promise<LocalPdfDocument> {
    if (file.size === 0) throw new Error("The PDF is empty.");
    if (file.size > maxFileBytes) throw new Error("The PDF exceeds the 64 MiB browser limit.");
    if (file.type !== "application/pdf" && !file.name.toLowerCase().endsWith(".pdf")) {
      throw new Error("Choose a PDF file.");
    }

    const data = new Uint8Array(await file.arrayBuffer());
    const loadingTask = getDocument({
      data,
      enableXfa: false,
      maxImageSize: maxPagePixels,
      cMapUrl: pdfAssetUrl("cmaps/"),
      cMapPacked: true,
      standardFontDataUrl: pdfAssetUrl("standard_fonts/"),
      wasmUrl: pdfAssetUrl("wasm/"),
      useWorkerFetch: true,
    });
    let proxy: PDFDocumentProxy;
    try {
      proxy = await loadingTask.promise;
    } catch (error) {
      await loadingTask.destroy();
      throw error;
    }
    if (proxy.numPages < 1 || proxy.numPages > maxPages) {
      await loadingTask.destroy();
      throw new Error(`PDF page count must be between 1 and ${maxPages}.`);
    }
    return new LocalPdfDocument(file.name, loadingTask, proxy);
  }

  get pageCount(): number {
    return this.proxy.numPages;
  }

  async getPageSummary(index: number): Promise<PdfPageSummary> {
    this.ensureOpen();
    this.assertPageIndex(index);
    return validatePage(await this.proxy.getPage(index + 1));
  }

  async renderPreview(index: number, signal?: AbortSignal): Promise<HTMLCanvasElement> {
    return this.renderPage(index, signal, maxPreviewPixels, 1, "PDF preview");
  }

  async renderForOcr(index: number, signal?: AbortSignal): Promise<HTMLCanvasElement> {
    return this.renderPage(index, signal, maxPreviewPixels, maxOcrScale, "PDF OCR raster");
  }

  private async renderPage(index: number, signal: AbortSignal | undefined, maxPixels: number, maxScale: number, label: string): Promise<HTMLCanvasElement> {
    this.ensureOpen();
    this.assertPageIndex(index);
    const page = await this.proxy.getPage(index + 1);
    let canvas: HTMLCanvasElement | undefined;
    try {
      if (signal?.aborted) throw new DOMException(`${label} rendering was cancelled.`, "AbortError");
      validatePage(page);
      const unitViewport = page.getViewport({ scale: 1 });
      if (!Number.isFinite(unitViewport.width) || !Number.isFinite(unitViewport.height)
        || unitViewport.width <= 0 || unitViewport.height <= 0
        || unitViewport.width > maxPageSide || unitViewport.height > maxPageSide
        || unitViewport.width * unitViewport.height > maxPagePixels) {
        throw new Error("PDF page render geometry exceeds the browser processing limit.");
      }
      // Rounding the scaled viewport up to whole pixels can push the raster a
      // few pixels over the budget even when the scale itself fits, so shrink
      // the scale until the rounded canvas fits, then enforce the budget.
      let scale = Math.min(maxScale, Math.sqrt(maxPixels / (unitViewport.width * unitViewport.height)));
      let viewport = page.getViewport({ scale });
      let canvasWidth = Math.max(1, Math.ceil(viewport.width));
      let canvasHeight = Math.max(1, Math.ceil(viewport.height));
      for (let attempt = 0; canvasWidth * canvasHeight > maxPixels && attempt < 8; attempt += 1) {
        scale *= 0.98;
        viewport = page.getViewport({ scale });
        canvasWidth = Math.max(1, Math.ceil(viewport.width));
        canvasHeight = Math.max(1, Math.ceil(viewport.height));
      }
      canvas = document.createElement("canvas");
      canvas.width = canvasWidth;
      canvas.height = canvasHeight;
      if (canvasWidth * canvasHeight > maxPixels) throw new Error(`${label} exceeded its pixel budget.`);
      const context = canvas.getContext("2d", { alpha: false });
      if (!context) throw new Error(`This browser could not allocate a ${label} canvas.`);
      const task = page.render({ canvas, canvasContext: context, viewport, background: "#ffffff" });
      const cancel = (): void => task.cancel();
      signal?.addEventListener("abort", cancel, { once: true });
      try {
        await task.promise;
      } catch (error) {
        canvas.width = 0;
        canvas.height = 0;
        throw error;
      } finally {
        signal?.removeEventListener("abort", cancel);
      }
      return canvas;
    } finally {
      page.cleanup();
    }
  }

  async extractText(index: number): Promise<ExtractedPdfTextItem[]> {
    this.ensureOpen();
    this.assertPageIndex(index);
    const page = await this.proxy.getPage(index + 1);
    try {
      const content = await page.getTextContent({ includeMarkedContent: false, disableNormalization: false });
      return content.items.flatMap((item) => "str" in item && item.str.trim()
        ? [{ text: item.str, transform: [...item.transform], width: item.width, height: item.height, hasEOL: item.hasEOL, dir: item.dir }]
        : []);
    } finally {
      page.cleanup();
    }
  }

  async close(): Promise<void> {
    if (this.closed) return;
    this.closed = true;
    await this.loadingTask.destroy();
  }

  private ensureOpen(): void {
    if (this.closed) throw new Error("This PDF was closed.");
  }

  private assertPageIndex(index: number): void {
    if (!Number.isInteger(index) || index < 0 || index >= this.proxy.numPages) {
      throw new RangeError("PDF page index is out of range.");
    }
  }
}
