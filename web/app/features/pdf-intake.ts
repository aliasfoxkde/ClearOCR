import { element } from "../shell";
import { LocalPdfDocument } from "./pdf-document";
import { recognizePdfPage } from "./local-queue";
let activeDocument: LocalPdfDocument | undefined;
let renderController: AbortController | undefined;
let ocrController: AbortController | undefined;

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

  const closeDocument = async (): Promise<void> => {
    cancelRender();
    cancelOcr();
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
  ocrButton.addEventListener("click", async () => {
    const documentToOcr = activeDocument;
    if (!documentToOcr) return;
    const controller = new AbortController();
    ocrController = controller;
    ocrButton.disabled = true;
    ocrCancelButton.hidden = false;
    status.textContent = `Rendering page ${selectedPage() + 1} for OCR locally…`;
    try {
      const canvas = await documentToOcr.renderForOcr(selectedPage(), controller.signal);
      if (controller.signal.aborted) return;
      const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
      canvas.width = 0;
      canvas.height = 0;
      if (!blob) throw new Error("The rendered page could not be encoded for OCR.");
      const pageFile = new File([blob], `${documentToOcr.name} · page ${selectedPage() + 1}.png`, { type: "image/png" });
      const outcome = await recognizePdfPage(pageFile);
      if (outcome === "busy") status.textContent = "Another recognition run is already active. Cancel it first.";
      else if (outcome === "cancelled") status.textContent = `Page ${selectedPage() + 1} OCR was cancelled.`;
      else status.textContent = `Page ${selectedPage() + 1} recognized locally. Review the result in the Recognition panel.`;
    } catch (error) {
      if (!controller.signal.aborted) status.textContent = errorMessage(error);
    } finally {
      if (ocrController === controller) cancelOcr();
    }
  });
  ocrCancelButton.addEventListener("click", () => {
    cancelOcr();
    status.textContent = `Page ${selectedPage() + 1} OCR was cancelled.`;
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

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The PDF could not be processed.";
}
