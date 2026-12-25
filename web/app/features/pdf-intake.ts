import { element } from "../shell";
import { enqueueRasterImageForOcr } from "./local-queue";
import { LocalPdfDocument } from "./pdf-document";

let activeDocument: LocalPdfDocument | undefined;
let renderController: AbortController | undefined;

export function initializePdfIntake(): void {
  const input = element<HTMLInputElement>("pdf-input");
  const status = element<HTMLElement>("pdf-status");
  const workbench = element<HTMLElement>("pdf-workbench");
  const pageInput = element<HTMLInputElement>("pdf-page");
  const preview = element<HTMLElement>("pdf-preview");
  const text = element<HTMLPreElement>("pdf-text");
  const renderButton = element<HTMLButtonElement>("pdf-render");
  const cancelButton = element<HTMLButtonElement>("pdf-cancel-render");
  const queueButton = element<HTMLButtonElement>("pdf-queue-ocr");
  const rangeButton = element<HTMLButtonElement>("pdf-queue-range");
  const rangeStart = element<HTMLInputElement>("pdf-range-start");
  const rangeEnd = element<HTMLInputElement>("pdf-range-end");

  const cancelRender = (): void => {
    renderController?.abort();
    renderController = undefined;
    cancelButton.hidden = true;
    renderButton.disabled = false;
  };

  const selectedPage = (): number => Math.max(0, Math.min((activeDocument?.pageCount ?? 1) - 1, Number(pageInput.value) - 1));
  const updatePageControls = (): void => {
    cancelRender();
    const current = selectedPage();
    pageInput.value = String(current + 1);
    element<HTMLElement>("pdf-page-count").textContent = `of ${activeDocument?.pageCount ?? 0}`;
    element<HTMLButtonElement>("pdf-previous").disabled = current === 0;
    element<HTMLButtonElement>("pdf-next").disabled = current >= (activeDocument?.pageCount ?? 1) - 1;
    preview.replaceChildren(document.createTextNode("Choose a page to render its bounded preview."));
    text.textContent = "Embedded PDF text is not OCR.";
  };

  const closeDocument = async (): Promise<void> => {
    cancelRender();
    const previous = activeDocument;
    activeDocument = undefined;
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
      if (previous) await previous.close();
      element<HTMLElement>("pdf-name").textContent = nextDocument.name;
      pageInput.max = String(nextDocument.pageCount);
      pageInput.value = "1";
      rangeStart.max = String(nextDocument.pageCount);
      rangeEnd.max = String(nextDocument.pageCount);
      rangeStart.value = "1";
      rangeEnd.value = String(Math.min(nextDocument.pageCount, 1));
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
  queueButton.addEventListener("click", async () => {
    await queuePdfPages([selectedPage()], "page");
  });
  rangeButton.addEventListener("click", async () => {
    const first = Number(rangeStart.value);
    const last = Number(rangeEnd.value);
    const count = last - first + 1;
    if (!Number.isInteger(first) || !Number.isInteger(last) || first < 1 || last > (activeDocument?.pageCount ?? 0) || count < 1 || count > 20) {
      status.textContent = "Choose an ordered range of 1–20 pages within this PDF.";
      return;
    }
    await queuePdfPages(Array.from({ length: count }, (_, index) => first + index - 1), "range");
  });
  element<HTMLButtonElement>("pdf-extract").addEventListener("click", async () => {
    const documentToRead = activeDocument;
    if (!documentToRead) return;
    text.textContent = "Extracting embedded text locally…";
    try {
      const items = await documentToRead.extractText(selectedPage());
      if (activeDocument === documentToRead) text.textContent = items.length ? items.map((item) => item.text).join(" ") : "No embedded text found on this page. This result is not OCR.";
    } catch (error) {
      text.textContent = errorMessage(error);
    }
  });
  window.addEventListener("pagehide", () => { cancelRender(); void activeDocument?.close(); });
  updatePageControls();

  async function queuePdfPages(pageIndices: number[], kind: "page" | "range"): Promise<void> {
    const documentToQueue = activeDocument;
    if (!documentToQueue) return;
    cancelRender();
    const controller = new AbortController();
    renderController = controller;
    renderButton.disabled = true;
    queueButton.disabled = true;
    rangeButton.disabled = true;
    cancelButton.hidden = false;
    let canvas: HTMLCanvasElement | undefined;
    const queued: number[] = [];
    const failures: string[] = [];
    try {
      for (const pageIndex of pageIndices) {
        if (controller.signal.aborted || activeDocument !== documentToQueue) break;
        status.textContent = `Rendering page ${pageIndex + 1} for the local OCR queue…`;
        try {
          canvas = await documentToQueue.renderPreview(pageIndex, controller.signal);
          const blob = await canvasToPng(canvas);
          if (controller.signal.aborted) break;
          const baseName = documentToQueue.name.replace(/\.pdf$/i, "").replace(/[^\p{L}\p{N}._-]+/gu, "_");
          const raster = new File([blob], `${baseName || "document"}-page-${pageIndex + 1}.png`, {
            type: "image/png",
            lastModified: 0,
          });
          if (await enqueueRasterImageForOcr(raster)) queued.push(pageIndex + 1);
          else {
            failures.push(`page ${pageIndex + 1}: queue rejected (capacity or raster limits)`);
            break;
          }
        } catch (error) {
          if (controller.signal.aborted) break;
          failures.push(`page ${pageIndex + 1}: ${errorMessage(error)}`);
        } finally {
          if (canvas) {
            canvas.width = 0;
            canvas.height = 0;
            canvas = undefined;
          }
        }
      }
      if (controller.signal.aborted) status.textContent = `Queueing cancelled after pages ${queued.join(", ") || "none"}.`;
      else if (kind === "page" && queued.length) status.textContent = `Page ${queued[0]} queued as a bounded raster. Review geometry is in raster pixels; PDF-point mapping is not available yet.`;
      else status.textContent = `Queued ${queued.length} of ${pageIndices.length} PDF pages${failures.length ? `. ${failures.join("; ")}` : "."} Review geometry is in raster pixels; PDF-point mapping is not available yet.`;
    } finally {
      if (canvas) { canvas.width = 0; canvas.height = 0; }
      if (renderController === controller) cancelRender();
      queueButton.disabled = !activeDocument;
      rangeButton.disabled = !activeDocument;
    }
  }
}

function canvasToPng(canvas: HTMLCanvasElement): Promise<Blob> {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => {
      if (blob) resolve(blob);
      else reject(new Error("The rendered PDF page could not be encoded as PNG."));
    }, "image/png");
  });
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The PDF could not be processed.";
}
