import { GlobalWorkerOptions, getDocument, type PDFDocumentLoadingTask, type PDFDocumentProxy, type PDFPageProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import pdfRendererUrl from "pdfjs-dist/build/pdf.renderer.min.mjs?url";
import { type ExtractedPdfTextItem } from "./pdf-reading-order";

export { type ExtractedPdfTextItem, reconstructReadingOrder } from "./pdf-reading-order";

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

// Geometry captured when a page is rasterized for OCR. The viewport transform
// is the PDF.js matrix that maps unrotated PDF user-space points to raster
// pixels; inverting it maps recognized line bounds (raster pixels) back to PDF
// points so a searchable-PDF export can place an invisible text layer (APP-023).
export type PdfOcrGeometry = {
  rasterWidth: number;
  rasterHeight: number;
  viewportTransform: number[];
};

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

  private constructor(readonly name: string, private readonly loadingTask: PDFDocumentLoadingTask, private readonly proxy: PDFDocumentProxy, private readonly sourceBytesPromise: Promise<ArrayBuffer>) {}

  static async open(file: File): Promise<LocalPdfDocument> {
    if (file.size === 0) throw new Error("The PDF is empty.");
    if (file.size > maxFileBytes) throw new Error("The PDF exceeds the 64 MiB browser limit.");
    if (file.type !== "application/pdf" && !file.name.toLowerCase().endsWith(".pdf")) {
      throw new Error("Choose a PDF file.");
    }

    const data = new Uint8Array(await file.arrayBuffer());
    // PDF.js transfers (detaches) the supplied buffer during getDocument, so keep
    // an independent copy of the original bytes first for searchable-PDF export.
    const sourceCopy = new Uint8Array(data.length);
    sourceCopy.set(data);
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
      // PDF.js signals a required user password with a PasswordException whose
      // raw message is technical. Surface a stable, user-facing message instead;
      // the app has no password prompt, so an encrypted PDF cannot be opened.
      if (error instanceof Error && error.name === "PasswordException") {
        throw new Error("This PDF is password-protected and cannot be opened.", { cause: error });
      }
      throw error;
    }
    if (proxy.numPages < 1 || proxy.numPages > maxPages) {
      await loadingTask.destroy();
      throw new Error(`PDF page count must be between 1 and ${maxPages}.`);
    }
    return new LocalPdfDocument(file.name, loadingTask, proxy, Promise.resolve(sourceCopy.buffer));
  }

  // Returns the original PDF bytes (a copy) so a searchable-PDF export can
  // rebuild the document with pdf-lib while preserving the original artwork.
  sourceBytes(): Promise<ArrayBuffer> {
    return this.sourceBytesPromise;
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
    const { canvas } = await this.renderPage(index, signal, maxPreviewPixels, 1, "PDF preview");
    return canvas;
  }

  // Renders a page at OCR resolution and returns the canvas together with the
  // viewport transform needed to map raster pixel bounds back to PDF points
  // (APP-023 searchable-PDF export).
  async renderForOcr(index: number, signal?: AbortSignal): Promise<{ canvas: HTMLCanvasElement; geometry: PdfOcrGeometry }> {
    const { canvas, transform } = await this.renderPage(index, signal, maxPreviewPixels, maxOcrScale, "PDF OCR raster");
    return { canvas, geometry: { rasterWidth: canvas.width, rasterHeight: canvas.height, viewportTransform: transform } };
  }

  private async renderPage(index: number, signal: AbortSignal | undefined, maxPixels: number, maxScale: number, label: string): Promise<{ canvas: HTMLCanvasElement; transform: number[] }> {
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
      return { canvas, transform: viewport.transform.slice() };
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
