import { element } from "../shell";
import { LocalPdfDocument } from "./pdf-document";
import { reconstructReadingOrder } from "./pdf-reading-order";
import { recognizePdfPage, recognizePdfPages, type PdfSourceGeometry } from "./local-queue";
let activeDocument: LocalPdfDocument | undefined;
let renderController: AbortController | undefined;
let ocrController: AbortController | undefined;

// A single range OCR run is bounded so one click cannot queue hundreds of
// rendered pages; the queue itself caps at 20 files.
const maxRangePages = 20;

// Parses a user page range such as "1-3, 5" or "all" into sorted 0-based page
// indices. Throws a user-facing message for invalid or out-of-bounds input.
function parsePageRange(spec: string, pageCount: number): number[] {
  const trimmed = spec.trim();
  if (!trimmed || trimmed.toLowerCase() === "all") {
    return Array.from({ length: pageCount }, (_, index) => index);
  }
  const pages = new Set<number>();
  for (const part of trimmed.split(",")) {
    const token = part.trim();
    if (!token) continue;
    const match = /^(\d+)(?:\s*-\s*(\d+))?$/.exec(token);
    if (!match) throw new Error(`"${token}" is not a valid page or range.`);
    const start = Number(match[1]);
    const end = match[2] === undefined ? start : Number(match[2]);
    if (start < 1 || end < start) throw new Error(`"${token}" is not a valid page range.`);
    for (let page = start; page <= end; page += 1) {
      if (page > pageCount) throw new Error(`Page ${page} is beyond the last page (${pageCount}).`);
      pages.add(page - 1);
    }
  }
  if (pages.size === 0) throw new Error("No pages selected.");
  return [...pages].sort((a, b) => a - b);
}

export function initializePdfIntake(): void {
  const input = element<HTMLInputElement>("pdf-input");
  const status = element<HTMLElement>("pdf-status");
  const workbench = element<HTMLElement>("pdf-workbench");
  const pageInput = element<HTMLInputElement>("pdf-page");
  const preview = element<HTMLElement>("pdf-preview");
  const text = element<HTMLPreElement>("pdf-text");
  const renderButton = element<HTMLButtonElement>("pdf-render");
  const cancelButton = element<HTMLButtonElement>("pdf-cancel-render");
  const ocrButton = element<HTMLButtonElement>("pdf-ocr");
  const ocrRangeButton = element<HTMLButtonElement>("pdf-ocr-range");
  const rangeInput = element<HTMLInputElement>("pdf-page-range");
  const ocrCancelButton = element<HTMLButtonElement>("pdf-cancel-ocr");
  const cancelRender = (): void => {
    renderController?.abort();
    renderController = undefined;
    cancelButton.hidden = true;
    renderButton.disabled = false;
  };
  const cancelOcr = (): void => {
    ocrController?.abort();
    ocrController = undefined;
    ocrCancelButton.hidden = true;
    ocrButton.disabled = false;
    ocrRangeButton.disabled = false;
  };

  const selectedPage = (): number => Math.max(0, Math.min((activeDocument?.pageCount ?? 1) - 1, Number(pageInput.value) - 1));
  const updatePageControls = (): void => {
    cancelRender();
    cancelOcr();
    const current = selectedPage();
    pageInput.value = String(current + 1);
    element<HTMLElement>("pdf-page-count").textContent = `of ${activeDocument?.pageCount ?? 0}`;
    element<HTMLButtonElement>("pdf-previous").disabled = current === 0;
    element<HTMLButtonElement>("pdf-next").disabled = current >= (activeDocument?.pageCount ?? 1) - 1;
    preview.replaceChildren(document.createTextNode("Choose a page to render its bounded preview."));
    text.textContent = "Embedded PDF text is not OCR.";
  };

  // Captures the original PDF bytes once per document so every recognized page
  // shares one source reference for searchable-PDF export (APP-023).
  let sourceBytesPromise: Promise<ArrayBuffer> | undefined;
  const getSourceBytes = (): Promise<ArrayBuffer> => {
    if (!sourceBytesPromise && activeDocument) sourceBytesPromise = activeDocument.sourceBytes();
    return sourceBytesPromise ?? Promise.resolve(new ArrayBuffer(0));
  };

  const closeDocument = async (): Promise<void> => {
    cancelRender();
    cancelOcr();
    const previous = activeDocument;
    activeDocument = undefined;
    sourceBytesPromise = undefined;
    workbench.hidden = true;
    preview.replaceChildren();
    text.textContent = "Embedded PDF text is not OCR.";
    if (previous) await previous.close();
    status.textContent = "PDF pages stay in this browser.";
  };

  element<HTMLButtonElement>("browse-pdf").addEventListener("click", () => input.click());
  element<HTMLButtonElement>("close-pdf").addEventListener("click", () => { void closeDocument(); });
  input.addEventListener("change", async () => {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    status.textContent = "Opening PDF locally…";
    try {
      const nextDocument = await LocalPdfDocument.open(file);
      const previous = activeDocument;
      activeDocument = nextDocument;
      sourceBytesPromise = undefined;
      if (previous) await previous.close();
      element<HTMLElement>("pdf-name").textContent = nextDocument.name;
      pageInput.max = String(nextDocument.pageCount);
      pageInput.value = "1";
      renderButton.disabled = false;
      element<HTMLButtonElement>("pdf-extract").disabled = false;
      workbench.hidden = false;
      status.textContent = `${nextDocument.pageCount} pages loaded locally.`;
      updatePageControls();
      void nextDocument.getPageSummary(0).then((page) => {
        if (activeDocument !== nextDocument) return;
        status.textContent = `${nextDocument.pageCount} pages · page 1 visible area ${page.widthPoints.toFixed(1)} × ${page.heightPoints.toFixed(1)} pt.`;
      }).catch((error: unknown) => { status.textContent = errorMessage(error); });
    } catch (error) {
      status.textContent = errorMessage(error);
    }
  });
  pageInput.addEventListener("change", updatePageControls);
  element<HTMLButtonElement>("pdf-previous").addEventListener("click", () => { pageInput.value = String(selectedPage()); updatePageControls(); });
  element<HTMLButtonElement>("pdf-next").addEventListener("click", () => { pageInput.value = String(selectedPage() + 2); updatePageControls(); });
  renderButton.addEventListener("click", async () => {
    const documentToRender = activeDocument;
    if (!documentToRender) return;
    cancelRender();
    const controller = new AbortController();
    renderController = controller;
    renderButton.disabled = true;
    cancelButton.hidden = false;
    preview.textContent = "Rendering locally…";
    try {
      const canvas = await documentToRender.renderPreview(selectedPage(), controller.signal);
      if (activeDocument === documentToRender) preview.replaceChildren(canvas);
      else { canvas.width = 0; canvas.height = 0; }
    } catch (error) {
      if (!controller.signal.aborted) preview.textContent = errorMessage(error);
    } finally {
      if (renderController === controller) cancelRender();
    }
  });
  cancelButton.addEventListener("click", () => {
    cancelRender();
    preview.textContent = "Preview rendering cancelled.";
  });
  ocrButton.addEventListener("click", async () => {
    const documentToOcr = activeDocument;
    if (!documentToOcr) return;
    const controller = new AbortController();
    ocrController = controller;
    ocrButton.disabled = true;
    ocrRangeButton.disabled = true;
    ocrCancelButton.hidden = false;
    status.textContent = `Rendering page ${selectedPage() + 1} for OCR locally…`;
    try {
      const { canvas, geometry } = await documentToOcr.renderForOcr(selectedPage(), controller.signal);
      if (controller.signal.aborted) return;
      const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
      canvas.width = 0;
      canvas.height = 0;
      if (!blob) throw new Error("The rendered page could not be encoded for OCR.");
      const pageFile = new File([blob], `${documentToOcr.name} · page ${selectedPage() + 1}.png`, { type: "image/png" });
      const hadEmbeddedText = (await documentToOcr.extractText(selectedPage())).length > 0;
      const pdfSource: PdfSourceGeometry = {
        source: { bytes: await getSourceBytes(), name: documentToOcr.name },
        pages: [{ index: selectedPage(), rasterWidth: geometry.rasterWidth, rasterHeight: geometry.rasterHeight, viewportTransform: geometry.viewportTransform, hadEmbeddedText }],
      };
      const outcome = await recognizePdfPage(pageFile, pdfSource);
      if (outcome === "busy") status.textContent = "Another recognition run is already active. Cancel it first.";
      else if (outcome === "cancelled") status.textContent = `Page ${selectedPage() + 1} OCR was cancelled.`;
      else status.textContent = `Page ${selectedPage() + 1} recognized locally. Review the result in the Recognition panel.`;
    } catch (error) {
      if (!controller.signal.aborted) status.textContent = errorMessage(error);
    } finally {
      if (ocrController === controller) cancelOcr();
    }
  });
  ocrRangeButton.addEventListener("click", async () => {
    const documentToOcr = activeDocument;
    if (!documentToOcr) return;
    let indices: number[];
    try {
      indices = parsePageRange(rangeInput.value, documentToOcr.pageCount);
    } catch (error) {
      status.textContent = error instanceof Error ? error.message : "The page range is not valid.";
      return;
    }
    if (indices.length > maxRangePages) {
      status.textContent = `A single OCR run is limited to ${maxRangePages} pages; the range selects ${indices.length}. Narrow the range.`;
      return;
    }
    const controller = new AbortController();
    ocrController = controller;
    ocrButton.disabled = true;
    ocrRangeButton.disabled = true;
    ocrCancelButton.hidden = false;
    const files: File[] = [];
    const renderedPages: { fileName: string; geometry: PdfSourceGeometry["pages"][number] }[] = [];
    const failures: string[] = [];
    try {
      for (let position = 0; position < indices.length; position += 1) {
        if (controller.signal.aborted) break;
        const index = indices[position];
        status.textContent = `Rendering page ${index + 1} (${position + 1} of ${indices.length}) for OCR locally…`;
        try {
          const { canvas, geometry } = await documentToOcr.renderForOcr(index, controller.signal);
          if (controller.signal.aborted) { canvas.width = 0; canvas.height = 0; break; }
          const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
          canvas.width = 0;
          canvas.height = 0;
          if (!blob) throw new Error("The rendered page could not be encoded for OCR.");
          const fileName = `${documentToOcr.name} · page ${index + 1}.png`;
          files.push(new File([blob], fileName, { type: "image/png" }));
          const hadEmbeddedText = (await documentToOcr.extractText(index)).length > 0;
          renderedPages.push({ fileName, geometry: { index, rasterWidth: geometry.rasterWidth, rasterHeight: geometry.rasterHeight, viewportTransform: geometry.viewportTransform, hadEmbeddedText } });
        } catch (error) {
          if (controller.signal.aborted) break;
          failures.push(`page ${index + 1}: ${error instanceof Error ? error.message : "rendering failed."}`);
        }
      }
      if (controller.signal.aborted) {
        status.textContent = `OCR was cancelled${failures.length ? ` after ${failures.length} page error(s).` : "."}`;
        return;
      }
      if (files.length === 0) {
        status.textContent = failures.length
          ? `No pages could be rendered for OCR. ${failures.join("; ")}`
          : "No pages selected for OCR.";
        return;
      }
      // Each rendered page becomes its own single-page review document, so each
      // file maps to a one-page geometry sharing the source bytes. This keeps a
      // per-page render failure from discarding the other pages and lets the
      // searchable-PDF export place every page's lines on the right page.
      const sharedSource = { bytes: await getSourceBytes(), name: documentToOcr.name };
      const pdfSources = new Map<string, PdfSourceGeometry>();
      for (const { fileName, geometry } of renderedPages) {
        pdfSources.set(fileName, { source: sharedSource, pages: [geometry] });
      }
      const outcome = await recognizePdfPages(files, pdfSources);
      const failureSummary = failures.length ? ` ${failures.length} page(s) failed to render: ${failures.join("; ")}.` : "";
      if (outcome === "busy") status.textContent = "Another recognition run is already active. Cancel it first.";
      else if (outcome === "cancelled") status.textContent = `OCR was cancelled.${failureSummary}`;
      else status.textContent = `Recognized ${files.length} of ${indices.length} selected page(s) locally.${failureSummary} Review the result in the Recognition panel.`;
    } finally {
      if (ocrController === controller) cancelOcr();
    }
  });
  ocrCancelButton.addEventListener("click", () => {
    cancelOcr();
    status.textContent = "OCR was cancelled.";
  });
  element<HTMLButtonElement>("pdf-extract").addEventListener("click", async () => {
    const documentToRead = activeDocument;
    if (!documentToRead) return;
    const pageIndex = selectedPage();
    text.textContent = "Extracting embedded text locally…";
    try {
      const items = await documentToRead.extractText(pageIndex);
      if (activeDocument !== documentToRead) return;
      if (items.length === 0) {
        text.textContent = "No embedded text found on this page. This result is not OCR.";
        return;
      }
      const readingOrder = reconstructReadingOrder(items);
      // Provenance: embedded text is extracted from the PDF's own text layer,
      // never produced by OCR, and carries no confidence score.
      text.textContent = `Embedded text (page ${pageIndex + 1}, not OCR):\n\n${readingOrder}`;
    } catch (error) {
      text.textContent = errorMessage(error);
    }
  });
  window.addEventListener("pagehide", () => { cancelRender(); void activeDocument?.close(); });
  updatePageControls();
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The PDF could not be processed.";
}
