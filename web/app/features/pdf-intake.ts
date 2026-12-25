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
    const documentToQueue = activeDocument;
    if (!documentToQueue) return;
    cancelRender();
    const controller = new AbortController();
    renderController = controller;
    renderButton.disabled = true;
    queueButton.disabled = true;
    cancelButton.hidden = false;
    status.textContent = `Rendering page ${selectedPage() + 1} for the local OCR queue…`;
    let canvas: HTMLCanvasElement | undefined;
    try {
      const pageIndex = selectedPage();
      canvas = await documentToQueue.renderPreview(pageIndex, controller.signal);
      const blob = await canvasToPng(canvas);
      if (controller.signal.aborted) return;
      const baseName = documentToQueue.name.replace(/\.pdf$/i, "").replace(/[^\p{L}\p{N}._-]+/gu, "_");
      const raster = new File([blob], `${baseName || "document"}-page-${pageIndex + 1}.png`, {
        type: "image/png",
        lastModified: 0,
      });
      const added = await enqueueRasterImageForOcr(raster);
      status.textContent = added
        ? `Page ${pageIndex + 1} queued as a bounded raster. Review geometry is in raster pixels; PDF-point mapping is not available yet.`
        : `Page ${pageIndex + 1} was not added. Check the OCR queue size and page limits.`;
    } catch (error) {
      if (!controller.signal.aborted) status.textContent = errorMessage(error);
    } finally {
      if (canvas) {
        canvas.width = 0;
        canvas.height = 0;
      }
      if (renderController === controller) cancelRender();
      queueButton.disabled = !activeDocument;
    }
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
