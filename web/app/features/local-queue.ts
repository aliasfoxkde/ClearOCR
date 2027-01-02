import { element } from "../shell";
import {
  applyTransforms,
  defaultTransform,
  mapBoundsToSource,
  type ImageTransform,
  type RotationDegrees,
  type TransformMapping,
} from "./image-preparation";
import {
  createNeuralEngine,
  imageDimensions,
  mapNeuralDocument,
  type NeuralEngine,
} from "./neural-engine";
import { buildSearchablePdf } from "./searchable-pdf";
import {
  DEFAULT_PROFILE,
  parseExportProfile,
  renderFilenameTemplate,
  serializeExportProfile,
  type ExportProfile,
} from "./export-profile";
import {
  parseWorkflowProfile,
  runWorkflow,
  type WorkflowProfile,
  type WorkflowInput,
} from "./workflow-runner";
import {
  loadDictionary,
  normalizeText,
  parseDictionary,
  saveDictionary,
  NORMALIZATION_RULES,
  NORMALIZATION_RULESET_VERSION,
  type DictionaryEntry,
  type NormalizationRecord,
  type NormalizationRuleId,
} from "./text-normalization";
import {
  analyzePageImage,
  computePerceptualHash,
  findDuplicateCandidates,
  type PageDiagnostics,
} from "./page-diagnostics";

type QueuedFile = { file: File; url: string; type: string };
type OcrGlyph = { character: string; score: number; acceptance: string; bounds: { x: number; y: number; width: number; height: number } };
type LineBounds = { x: number; y: number; width: number; height: number };
type OcrLine = { id: string; order: number; text: string; bounds: LineBounds; glyphs: OcrGlyph[] };
type OcrPage = { width: number; height: number; lines: OcrLine[] };
type OcrDocument = { pages: OcrPage[]; provenance: { engine: { id: string; version: string } } };
type OcrWorkerResponse = { id: number; document?: OcrDocument; error?: string };
type ReviewState = "Accepted" | "Needs review" | "Edited" | "Needs correction";
// Issue categories distinguish why a line needs attention (P12-002). A low
// similarity score is not automatically an error: it is an advisory signal.
type IssueKind = "low-score" | "abstention" | "warning" | "user-flag";
type ReviewIssue = { kind: IssueKind; label: string };
type ReviewedLine = { pageIndex: number; lineId: string; rawText: string; currentText: string; state: ReviewState; initialState: ReviewState; bounds: LineBounds; selected: boolean; flagged: boolean; issues: ReviewIssue[]; normalization?: NormalizationRecord };
type ReviewedDocument = { docId: number; fileName: string; document: OcrDocument; lines: ReviewedLine[]; pdfSource?: PdfSourceGeometry; undoStack: ReviewedLine[][]; redoStack: ReviewedLine[][]; sourceUrl?: string; diagnostics?: PageDiagnostics; perceptualHash?: string };
// Status filters for the review list (P12-002). "needs-review" is the union of
// the engine-driven attention states; "user-flag" is an explicit user action.
type ReviewFilter = "all" | "needs-review" | "accepted" | "edited" | "needs-correction" | "user-flag";
const reviewFilters: { value: ReviewFilter; label: string }[] = [
  { value: "all", label: "All" },
  { value: "needs-review", label: "Needs review" },
  { value: "accepted", label: "Accepted" },
  { value: "edited", label: "Edited" },
  { value: "needs-correction", label: "Needs correction" },
  { value: "user-flag", label: "User flags" },
];

// Geometry captured when a PDF page is rasterized for OCR. The original PDF
// bytes plus the per-page viewport transform let a searchable-PDF export place
// an invisible text layer over the original page (APP-023). All pages of one
// PDF share the same source bytes; `source` is that shared reference.
export type PdfSourceGeometry = {
  source: { bytes: ArrayBuffer; name: string };
  pages: { index: number; rasterWidth: number; rasterHeight: number; viewportTransform: number[]; hadEmbeddedText: boolean }[];
};
type ExportScope = { kind: "all" } | { kind: "selected" } | { kind: "page"; docId: number; pageIndex: number };
type RecognitionMode = "replace-all" | "replace-matching";
type RecognitionOutcome = "completed" | "cancelled" | "busy";

const maxBytes = 12 * 1024 * 1024;
const maxQueueBytes = 48 * 1024 * 1024;
const maxFiles = 20;
const supportedExtensions = new Set(["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"]);
const queue: QueuedFile[] = [];
let toastTimer = 0;
let activeWorker: Worker | undefined;
let cancelPendingRecognition: (() => void) | undefined;
let cancelled = false;
let requestId = 0;
const resultUrls: string[] = [];
const reviewedDocuments: ReviewedDocument[] = [];
let documentCounter = 0;
// Review navigation state (P12-002). `activeFilter` scopes the issue list and
// next/previous navigation; `activeLine` is the focused line index within the
// active document. Both are reset when results are cleared.
let activeFilter: ReviewFilter = "all";
let activeDocument: ReviewedDocument | undefined;
let activeLine = 0;
// Review context for keyboard shortcuts and undo/redo (P12-004). Each review
// article gets a context (its DOM handles plus the reviewed-line model). The
// global keydown handler acts on `activeReviewContext`, which is set when a
// document renders and refreshed when a line is selected.
type ReviewContext = {
  article: HTMLElement;
  reviewed: ReviewedDocument;
  reviewList: HTMLElement;
  pageSvgs: readonly SVGSVGElement[];
  toolbar: HTMLElement;
};
const articleContexts = new WeakMap<HTMLElement, ReviewContext>();
let activeReviewContext: ReviewContext | undefined;
// Undo/redo history depth cap; older snapshots are dropped to bound memory.
const MAX_UNDO_STEPS = 50;

const fileInput = element<HTMLInputElement>("file-input");
const cameraInput = element<HTMLInputElement>("camera-input");
const dropzone = element<HTMLElement>("dropzone");
const fileList = element<HTMLUListElement>("file-list");
const emptyState = element<HTMLLIElement>("empty-file-state");
const queueCount = element<HTMLElement>("queue-count");
const queueSize = element<HTMLElement>("queue-size");
const clearButton = element<HTMLButtonElement>("clear-files");
const statusQueue = element<HTMLElement>("status-queue");
const runButton = element<HTMLButtonElement>("recognize-button");
const toast = element<HTMLDivElement>("toast");
const cancelButton = element<HTMLButtonElement>("cancel-recognition-button");
const resultEmpty = element<HTMLDivElement>("result-empty");
const resultContent = element<HTMLDivElement>("result-content");
const recognitionStatus = element<HTMLElement>("recognition-status");
const thresholdInput = element<HTMLInputElement>("threshold");
const engineSelect = element<HTMLSelectElement>("engine-select");
const statusEngine = element<HTMLElement>("status-engine");
// Keep the status-bar engine label in sync with the selected engine.
engineSelect.addEventListener("change", () => {
  statusEngine.textContent = engineSelect.value === "neural" ? "PP-OCRv6 Small neural" : "Deterministic baseline";
});
const exportControls = element<HTMLDivElement>("recognition-export");
const exportScopeSelect = element<HTMLSelectElement>("export-scope");
// Page manager (P12-006): thumbnails, reorder, delete, duplicate over the working set.
const pageManager = element<HTMLDivElement>("page-manager");
const pageManagerCount = element<HTMLElement>("page-manager-count");
const pageManagerStrip = element<HTMLDivElement>("page-manager-strip");
const pageManagerDuplicate = element<HTMLButtonElement>("page-manager-duplicate");
const pageManagerDelete = element<HTMLButtonElement>("page-manager-delete");
const pageManagerSuggestions = element<HTMLDivElement>("page-manager-suggestions");
const pageManagerSuggestionsText = element<HTMLElement>("page-manager-suggestions-text");
const pageManagerSelectSuggestions = element<HTMLButtonElement>("page-manager-select-suggestions");
// Active export profile (P12-008). Starts as the default so exports behave
// exactly as before until the user loads or saves a profile.
let activeExportProfile: ExportProfile = DEFAULT_PROFILE;

// Image preparation controls (APP-006)
const prepRotation = element<HTMLSelectElement>("prep-rotation");
const prepBrightness = element<HTMLInputElement>("prep-brightness");
const prepBrightnessValue = element<HTMLOutputElement>("prep-brightness-value");
const prepContrast = element<HTMLInputElement>("prep-contrast");
const prepContrastValue = element<HTMLOutputElement>("prep-contrast-value");
const prepThresholdEnabled = element<HTMLInputElement>("prep-threshold-enabled");
const prepThreshold = element<HTMLInputElement>("prep-threshold");
const prepThresholdValue = element<HTMLOutputElement>("prep-threshold-value");
const prepReset = element<HTMLButtonElement>("prep-reset");

let currentTransform: ImageTransform = { ...defaultTransform };

function updateTransformFromControls(): void {
  const rotation = Number(prepRotation.value) as RotationDegrees;
  const brightness = Number(prepBrightness.value);
  const contrast = Number(prepContrast.value);
  const thresholdEnabled = prepThresholdEnabled.checked;
  const threshold = thresholdEnabled ? Number(prepThreshold.value) : null;

  currentTransform = {
    ...currentTransform,
    rotation,
    tonal: { brightness, contrast, threshold },
  };

  // Update output displays
  prepBrightnessValue.textContent = String(brightness);
  prepContrastValue.textContent = String(contrast);
  prepThresholdValue.textContent = threshold !== null ? String(threshold) : "—";
}

function resetPreparation(): void {
  prepRotation.value = "0";
  prepBrightness.value = "0";
  prepContrast.value = "0";
  prepThresholdEnabled.checked = false;
  prepThreshold.value = "128";
  prepThreshold.disabled = true;
  currentTransform = { ...defaultTransform };
  updateTransformFromControls();
}

// Wire up preparation control events
prepRotation.addEventListener("change", updateTransformFromControls);
prepBrightness.addEventListener("input", updateTransformFromControls);
prepContrast.addEventListener("input", updateTransformFromControls);
prepThresholdEnabled.addEventListener("change", () => {
  prepThreshold.disabled = !prepThresholdEnabled.checked;
  updateTransformFromControls();
});
prepThreshold.addEventListener("input", updateTransformFromControls);
prepReset.addEventListener("click", resetPreparation);

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function notify(message: string): void {
  toast.textContent = message;
  toast.hidden = false;
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => { toast.hidden = true; }, 4200);
}

function fileError(file: File): string | undefined {
  const extension = file.name.toLowerCase().split(".").pop() ?? "";
  if (!supportedExtensions.has(extension)) return "This file format is not in the supported raster list.";
  if (!file.size) return "This file is empty.";
  if (file.size > maxBytes) return "This file exceeds the 12 MiB preview limit.";
  return undefined;
}

function releaseFile(item: QueuedFile): void {
  URL.revokeObjectURL(item.url);
}

function makeRow(item: QueuedFile, index: number): HTMLLIElement {
  const row = document.createElement("li");
  row.className = "file-row";
  const thumbnail = document.createElement("span");
  thumbnail.className = "file-thumb";
  thumbnail.setAttribute("aria-hidden", "true");
  const image = document.createElement("img");
  image.src = item.url;
  image.alt = "";
  image.loading = "lazy";
  image.onerror = () => { image.remove(); thumbnail.textContent = "▧"; };
  thumbnail.append(image);

  const info = document.createElement("span");
  info.className = "file-info";
  const name = document.createElement("strong");
  name.textContent = item.file.name;
  const metadata = document.createElement("small");
  metadata.textContent = formatBytes(item.file.size);
  info.append(name, metadata);

  const status = document.createElement("span");
  status.className = "file-status";
  status.textContent = item.type;
  const moveUp = document.createElement("button");
  moveUp.type = "button";
  moveUp.className = "remove-file queue-order-button";
  moveUp.textContent = "↑";
  moveUp.disabled = index === 0;
  moveUp.setAttribute("aria-label", `Move ${item.file.name} up`);
  moveUp.addEventListener("click", () => {
    if (index < 1) return;
    [queue[index - 1], queue[index]] = [queue[index], queue[index - 1]];
    renderQueue();
  });
  const moveDown = document.createElement("button");
  moveDown.type = "button";
  moveDown.className = "remove-file queue-order-button";
  moveDown.textContent = "↓";
  moveDown.disabled = index >= queue.length - 1;
  moveDown.setAttribute("aria-label", `Move ${item.file.name} down`);
  moveDown.addEventListener("click", () => {
    if (index >= queue.length - 1) return;
    [queue[index], queue[index + 1]] = [queue[index + 1], queue[index]];
    renderQueue();
  });
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "remove-file";
  remove.textContent = "×";
  remove.setAttribute("aria-label", `Remove ${item.file.name}`);
  remove.addEventListener("click", () => {
    releaseFile(item);
    queue.splice(index, 1);
    renderQueue();
    notify(`Removed ${item.file.name} from this local preview.`);
  });
  row.append(thumbnail, info, status, moveUp, moveDown, remove);
  return row;
}

function renderQueue(): void {
  fileList.replaceChildren();
  if (queue.length === 0) fileList.append(emptyState);
  else queue.forEach((item, index) => fileList.append(makeRow(item, index)));
  queueCount.textContent = String(queue.length);
  const totalBytes = queue.reduce((sum, item) => sum + item.file.size, 0);
  queueSize.textContent = queue.length ? `${formatBytes(totalBytes)} total` : "No files selected";
  statusQueue.textContent = queue.length ? `Queue ${queue.length} file${queue.length === 1 ? "" : "s"} · ${formatBytes(totalBytes)}` : "Queue empty";
  clearButton.disabled = queue.length === 0;
  runButton.disabled = queue.length === 0;
}

function inspectImageHeader(extension: string, bytes: Uint8Array): { width: number; height: number } | undefined {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const matches = (offset: number, expected: string): boolean =>
    String.fromCharCode(...bytes.slice(offset, offset + expected.length)) === expected;
  if (extension === "png" && bytes.length >= 24 && [137, 80, 78, 71, 13, 10, 26, 10].every((value, index) => bytes[index] === value)) {
    return { width: view.getUint32(16), height: view.getUint32(20) };
  }
  if (extension === "bmp" && bytes.length >= 22 && matches(0, "BM")) {
    const dibSize = view.getUint32(14, true);
    if (dibSize !== 12 && bytes.length < 26) return undefined;
    const width = dibSize === 12 ? view.getUint16(18, true) : view.getInt32(18, true);
    const height = dibSize === 12 ? view.getUint16(20, true) : Math.abs(view.getInt32(22, true));
    return { width, height };
  }
  if (extension === "webp" && bytes.length >= 30 && matches(0, "RIFF") && matches(8, "WEBP")) {
    if (matches(12, "VP8X")) {
      const width = 1 + bytes[24] + (bytes[25] << 8) + (bytes[26] << 16);
      const height = 1 + bytes[27] + (bytes[28] << 8) + (bytes[29] << 16);
      return { width, height };
    }
    if (matches(12, "VP8L") && bytes[20] === 0x2f) {
      return {
        width: 1 + ((bytes[22] & 0x3f) << 8) + bytes[21],
        height: 1 + ((bytes[24] & 0x0f) << 10) + (bytes[23] << 2) + ((bytes[22] & 0xc0) >> 6),
      };
    }
    if (matches(12, "VP8 ") && bytes[23] === 0x9d && bytes[24] === 0x01 && bytes[25] === 0x2a) {
      return { width: (bytes[27] & 0x3f) << 8 | bytes[26], height: (bytes[29] & 0x3f) << 8 | bytes[28] };
    }
    return undefined;
  }
  if ((extension === "jpg" || extension === "jpeg") && bytes.length >= 4 && bytes[0] === 0xff && bytes[1] === 0xd8) {
    let offset = 2;
    while (offset + 4 < bytes.length) {
      if (bytes[offset] !== 0xff) return undefined;
      while (bytes[offset] === 0xff) offset += 1;
      const marker = bytes[offset++];
      if (marker === 0xd9 || marker === 0xda) return undefined;
      if (marker === 0x01 || marker >= 0xd0 && marker <= 0xd7) continue;
      const length = view.getUint16(offset);
      if (length < 2 || offset + length > bytes.length) return undefined;
      if ([0xc0, 0xc1, 0xc2, 0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf].includes(marker)) {
        return { height: view.getUint16(offset + 3), width: view.getUint16(offset + 5) };
      }
      offset += length;
    }
    return undefined;
  }
  if ((extension === "tif" || extension === "tiff") && bytes.length >= 8) {
    const littleEndian = bytes[0] === 0x49 && bytes[1] === 0x49 && view.getUint16(2, true) === 42;
    const bigEndian = bytes[0] === 0x4d && bytes[1] === 0x4d && view.getUint16(2) === 42;
    if (!littleEndian && !bigEndian) return undefined;
    const read16 = (offset: number): number => view.getUint16(offset, littleEndian);
    const read32 = (offset: number): number => view.getUint32(offset, littleEndian);
    const directory = read32(4);
    if (directory + 2 > bytes.length) return undefined;
    const count = Math.min(read16(directory), 4096);
    let width: number | undefined;
    let height: number | undefined;
    for (let index = 0; index < count; index += 1) {
      const entry = directory + 2 + index * 12;
      if (entry + 12 > bytes.length) return undefined;
      const tag = read16(entry);
      if (tag !== 256 && tag !== 257) continue;
      const type = read16(entry + 2);
      const valueCount = read32(entry + 4);
      if ((type !== 3 && type !== 4) || valueCount !== 1) return undefined;
      const value = type === 3 ? read16(entry + 8) : read32(entry + 8);
      if (tag === 256) width = value;
      else height = value;
    }
    return width !== undefined && height !== undefined ? { width, height } : undefined;
  }
  return undefined;
}

async function addFiles(files: FileList | readonly File[] | null): Promise<void> {
  if (!files?.length) return;
  let added = 0;
  for (const file of Array.from(files)) {
    if (queue.length >= maxFiles) {
      notify(`The preview queue is limited to ${maxFiles} files.`);
      break;
    }
    const error = fileError(file);
    if (error) {
      notify(`${file.name}: ${error}`);
      continue;
    }
    const extension = file.name.toLowerCase().split(".").pop() ?? "";
    const header = new Uint8Array(await file.slice(0, Math.min(file.size, 1024 * 1024)).arrayBuffer());
    let dimensions: { width: number; height: number } | undefined;
    try {
      dimensions = inspectImageHeader(extension, header);
    } catch {
      dimensions = undefined;
    }
    if (!dimensions) {
      notify(`${file.name}: file contents do not match the selected image format.`);
      continue;
    }
    if (dimensions.width <= 0 || dimensions.height <= 0 || dimensions.width > 20_000 || dimensions.height > 20_000 || dimensions.width * dimensions.height > 20_000_000) {
      notify(`${file.name}: image dimensions exceed the 20 megapixel browser limit.`);
      continue;
    }
    if (queue.some(({ file: existing }) => existing.name === file.name && existing.size === file.size && existing.lastModified === file.lastModified)) continue;
    const queuedBytes = queue.reduce((sum, item) => sum + item.file.size, 0);
    if (queuedBytes + file.size > maxQueueBytes) {
      notify(`The preview queue is limited to ${formatBytes(maxQueueBytes)} total.`);
      continue;
    }
    queue.push({ file, url: URL.createObjectURL(file), type: extension === "jpg" || extension === "jpeg" ? "JPG" : extension.toUpperCase() });
    added += 1;
  }
  renderQueue();
  if (added) notify(`${added} file${added === 1 ? "" : "s"} added. Contents remain in this browser preview.`);
  fileInput.value = "";
}

function waitForRecognition(worker: Worker, bytes: ArrayBuffer, minScore: number): Promise<OcrDocument> {
  const id = ++requestId;
  return new Promise((resolve, reject) => {
    const cleanup = (): void => {
      worker.removeEventListener("message", onMessage);
      worker.removeEventListener("error", onError);
      cancelPendingRecognition = undefined;
    };
    const onMessage = (event: MessageEvent<OcrWorkerResponse>): void => {
      if (event.data.id !== id) return;
      cleanup();
      if (event.data.document) resolve(event.data.document);
      else reject(new Error(event.data.error ?? "OCR failed."));
    };
    const onError = (event: ErrorEvent): void => {
      cleanup();
      reject(new Error(event.message || "The OCR worker stopped unexpectedly."));
    };
    cancelPendingRecognition = (): void => {
      cleanup();
      reject(new DOMException("Recognition was cancelled.", "AbortError"));
    };
    worker.addEventListener("message", onMessage);
    worker.addEventListener("error", onError);
    worker.postMessage({ id, bytes, minScore }, [bytes]);
  });
}

function clearResults(): void {
  resultUrls.splice(0).forEach((url) => URL.revokeObjectURL(url));
  resultContent.replaceChildren();
  reviewedDocuments.length = 0;
  activeFilter = "all";
  activeDocument = undefined;
  activeLine = 0;
  exportControls.hidden = true;
  refreshExportScope();
  selectedPageIndices.clear();
  delete pageManager.dataset.diagnosticsComplete;
  renderPageManager();
}

let syntheticLineCounter = 0;

function unionBounds(a: LineBounds, b: LineBounds): LineBounds {
  const x = Math.min(a.x, b.x);
  const y = Math.min(a.y, b.y);
  const right = Math.max(a.x + a.width, b.x + b.width);
  const bottom = Math.max(a.y + a.height, b.y + b.height);
  return { x, y, width: right - x, height: bottom - y };
}

// Derives the review issues for a line from its glyphs (P12-002). A low
// similarity score is advisory, not an error; an abstention (replacement
// character) is a stronger signal. User-created flags are added separately.
function deriveIssues(line: OcrLine): ReviewIssue[] {
  const issues: ReviewIssue[] = [];
  const uncertain = line.glyphs.filter((glyph) => glyph.acceptance !== "accepted");
  if (uncertain.length > 0) {
    const lowest = Math.min(...uncertain.map((glyph) => glyph.score));
    issues.push({ kind: "low-score", label: `Low similarity (${Math.round(lowest * 100)}%)` });
  }
  if (line.glyphs.some((glyph) => glyph.character === "\u{fffd}")) {
    issues.push({ kind: "abstention", label: "Engine abstained on a glyph" });
  }
  return issues;
}

// Whether a line matches the active status filter. "needs-review" is the union
// of the engine-driven attention states; the others are exact state matches.
function lineMatchesFilter(line: ReviewedLine, filter: ReviewFilter): boolean {
  if (filter === "all") return true;
  if (filter === "needs-review") return line.state === "Needs review" || line.state === "Needs correction";
  if (filter === "user-flag") return line.flagged;
  // The remaining filters map one-to-one onto review states.
  const stateByFilter: Record<Exclude<ReviewFilter, "all" | "needs-review" | "user-flag">, ReviewState> = {
    accepted: "Accepted",
    edited: "Edited",
    "needs-correction": "Needs correction",
  };
  return line.state === stateByFilter[filter as keyof typeof stateByFilter];
}

// The line indices of a document that match the active filter, in source order.
// This is the deterministic issue list the navigator walks.
function filteredLineIndices(documentResult: ReviewedDocument, filter: ReviewFilter): number[] {
  const indices: number[] = [];
  documentResult.lines.forEach((line, index) => {
    if (lineMatchesFilter(line, filter)) indices.push(index);
  });
  return indices;
}

// Per-page review completion (P12-002): how many lines on a page still need
// attention. Reported as counts, never as a misleading accuracy percentage.
function pageReviewSummary(documentResult: ReviewedDocument, pageIndex: number): { total: number; remaining: number } {
  const lines = documentResult.lines.filter((line) => line.pageIndex === pageIndex);
  const remaining = lines.filter((line) => line.state === "Needs review" || line.state === "Needs correction").length;
  return { total: lines.length, remaining };
}

function renderDocument(file: File, documentResult: OcrDocument, pdfSource?: PdfSourceGeometry): void {
  const article = document.createElement("article");
  article.className = "recognition-result";
  article.dataset.sourceName = file.name;
  article.dataset.docId = String(++documentCounter);
  const heading = document.createElement("h3");
  heading.textContent = file.name;
  article.append(heading);
  const imageUrl = URL.createObjectURL(file);
  const reviewed: ReviewedDocument = { docId: ++documentCounter, fileName: file.name, document: documentResult, lines: [], pdfSource, undoStack: [], redoStack: [], sourceUrl: imageUrl };
  reviewedDocuments.push(reviewed);
  article.dataset.sourceUrl = imageUrl;
  resultUrls.push(imageUrl);

  // Build the reviewed-line model (the single source of truth for the review
  // list and the source-region overlay) and one SVG overlay per page.
  const pageSvgs: SVGSVGElement[] = [];
  documentResult.pages.forEach((page, pageIndex) => {
    const figure = document.createElement("figure");
    figure.className = "review-page";
    const imageFrame = document.createElement("div");
    imageFrame.className = "source-image-frame";
    const sourceImage = document.createElement("img");
    sourceImage.src = imageUrl;
    sourceImage.alt = `Source image for ${file.name}`;
    const overlay = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    overlay.setAttribute("viewBox", `0 0 ${page.width} ${page.height}`);
    overlay.setAttribute("role", "img");
    overlay.setAttribute("aria-label", "Recognized source regions");
    imageFrame.append(sourceImage, overlay);
    figure.append(imageFrame);
    article.append(figure);
    sourceImage.addEventListener("load", () => updateMagnifier(article, reviewed));
    pageSvgs.push(overlay);
    for (const line of page.lines) {
      const initialState: ReviewState = line.glyphs.every((glyph) => glyph.acceptance === "accepted") ? "Accepted" : "Needs review";
      reviewed.lines.push({
        pageIndex,
        lineId: line.id,
        rawText: line.text,
        currentText: line.text,
        state: initialState,
        initialState,
        bounds: line.bounds,
        selected: false,
        flagged: false,
        issues: deriveIssues(line),
      });
    }
  });

  // Review toolbar (P12-002): status filter, issue navigation and the
  // per-page completion summary. The toolbar is rebuilt by renderReview so the
  // counts always reflect the current review state.
  const toolbar = document.createElement("div");
  toolbar.className = "review-toolbar";
  article.append(toolbar);

  const reviewList = document.createElement("div");
  reviewList.className = "review-lines";
  article.append(reviewList);

  // Magnified crop of the active line's source region (P12-003). The crop is
  // computed in source pixel coordinates; line bounds are already mapped back
  // through any preparation transform, so the magnifier always shows the
  // original source geometry the edit is tied to.
  const magnifier = createMagnifier();
  article.append(magnifier);

  const details = document.createElement("details");
  const summary = document.createElement("summary");
  summary.textContent = `Recognition details · ${documentResult.provenance.engine.id}`;
  const glyphs = document.createElement("p");
  const allGlyphs = documentResult.pages.flatMap((page) => page.lines).flatMap((line) => line.glyphs);
  const uncertain = allGlyphs.filter((glyph) => glyph.acceptance !== "accepted").length;
  glyphs.textContent = `${allGlyphs.length} glyph regions · ${uncertain} uncertain · scores are uncalibrated similarity values.`;
  details.append(summary, glyphs);
  article.append(details);

  // Register the review context so keyboard shortcuts and undo/redo can resolve
  // this article's handles, and make it the active context by default (P12-004).
  const reviewContext: ReviewContext = { article, reviewed, reviewList, pageSvgs, toolbar };
  articleContexts.set(article, reviewContext);
  activeReviewContext = reviewContext;

  renderReview(article, reviewed, reviewList, pageSvgs, toolbar);

  resultContent.append(article);
  exportControls.hidden = false;
  refreshExportScope();
  renderPageManager();
}

// Rebuilds the source-region overlays, the review toolbar and the review rows
// from the reviewed-line model. Split/merge/delete/reorder mutate
// reviewed.lines and call this again so the text list, the source geometry and
// the review counts stay synchronized.
function renderReview(article: HTMLElement, reviewed: ReviewedDocument, reviewList: HTMLElement, pageSvgs: readonly SVGSVGElement[], toolbar: HTMLElement): void {
  pageSvgs.forEach((overlay, pageIndex) => {
    overlay.replaceChildren();
    reviewed.lines.forEach((line, index) => {
      if (line.pageIndex !== pageIndex) return;
      const region = document.createElementNS("http://www.w3.org/2000/svg", "rect");
      region.setAttribute("x", String(line.bounds.x));
      region.setAttribute("y", String(line.bounds.y));
      region.setAttribute("width", String(line.bounds.width));
      region.setAttribute("height", String(line.bounds.height));
      region.setAttribute("class", `source-region ${line.state === "Accepted" ? "accepted" : "uncertain"}`);
      region.dataset.lineIndex = String(index);
      region.setAttribute("tabindex", "0");
      region.setAttribute("role", "button");
      region.setAttribute("aria-label", `Select recognized line ${index + 1}: ${line.currentText || "empty"}`);
      region.addEventListener("click", () => selectReviewLine(article, index));
      region.addEventListener("keydown", (event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          selectReviewLine(article, index);
        }
      });
      overlay.append(region);
    });
  });

  renderReviewToolbar(article, reviewed, toolbar, reviewList, pageSvgs);

  reviewList.replaceChildren();
  if (reviewed.lines.length === 0) {
    const empty = document.createElement("p");
    empty.className = "review-empty";
    empty.textContent = "No text regions were recognized.";
    reviewList.append(empty);
    return;
  }

  const visible = new Set(filteredLineIndices(reviewed, activeFilter));
  reviewed.lines.forEach((line, index) => {
    const row = document.createElement("section");
    row.className = "review-line";
    row.dataset.lineIndex = String(index);
    row.hidden = !visible.has(index);
    const header = document.createElement("div");
    header.className = "review-line-header";
    const select = document.createElement("input");
    select.type = "checkbox";
    select.className = "review-select";
    select.checked = line.selected;
    select.setAttribute("aria-label", `Include line ${index + 1} in export`);
    select.addEventListener("change", () => {
      line.selected = select.checked;
      refreshExportScope();
      // Keep the bulk-action button counts and enabled state in sync with the
      // current selection (P12-004). The toolbar render is idempotent.
      renderReviewToolbar(article, reviewed, toolbar, reviewList, pageSvgs);
    });
    const label = document.createElement("label");
    label.textContent = `Line ${index + 1}`;
    const editor = document.createElement("textarea");
    editor.value = line.currentText;
    editor.setAttribute("aria-label", `Edit line ${index + 1}`);
    const state = document.createElement("span");
    state.className = "review-state";
    const setState = (value: string): void => {
      state.textContent = value;
      state.dataset.state = value;
      line.state = value as ReviewState;
      const region = article.querySelector<SVGRectElement>(`.source-region[data-line-index="${index}"]`);
      region?.classList.toggle("uncertain", value !== "Accepted");
      region?.classList.toggle("accepted", value === "Accepted");
    };
    setState(line.state);
    editor.addEventListener("input", () => {
      line.currentText = editor.value;
      setState("Edited");
    });

    // Issue badges (P12-002): why this line may need attention. Rendered as
    // text, never as executable HTML, because OCR output is untrusted.
    const issues = document.createElement("div");
    issues.className = "review-issues";
    for (const issue of line.issues) {
      const badge = document.createElement("span");
      badge.className = `review-issue issue-${issue.kind}`;
      badge.textContent = issue.label;
      issues.append(badge);
    }
    if (line.flagged) {
      const badge = document.createElement("span");
      badge.className = "review-issue issue-user-flag";
      badge.textContent = "Flagged for review";
      issues.append(badge);
    }

    const raw = document.createElement("details");
    const rawSummary = document.createElement("summary");
    rawSummary.textContent = "Original OCR text";
    const rawText = document.createElement("p");
    rawText.textContent = line.rawText;
    const restore = document.createElement("button");
    restore.type = "button";
    restore.textContent = "Restore original OCR text";
    restore.addEventListener("click", () => {
      pushUndo(reviewed);
      editor.value = line.rawText;
      line.currentText = line.rawText;
      setState(line.initialState);
    });
    raw.append(rawSummary, rawText, restore);

    const decisions = document.createElement("div");
    decisions.className = "review-decisions";
    const accept = document.createElement("button");
    accept.type = "button";
    accept.dataset.action = "accept";
    accept.textContent = "Accept";
    accept.addEventListener("click", () => {
      if (line.state === "Accepted") return;
      pushUndo(reviewed);
      setState("Accepted");
    });
    const reject = document.createElement("button");
    reject.type = "button";
    reject.dataset.action = "reject";
    reject.textContent = "Needs correction";
    reject.addEventListener("click", () => {
      if (line.state === "Needs correction") return;
      pushUndo(reviewed);
      setState("Needs correction");
    });
    const flag = document.createElement("button");
    flag.type = "button";
    flag.dataset.action = "flag";
    flag.textContent = line.flagged ? "Unflag" : "Flag for review";
    flag.addEventListener("click", () => {
      pushUndo(reviewed);
      line.flagged = !line.flagged;
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    decisions.append(accept, reject, flag);

    const operations = document.createElement("div");
    operations.className = "review-operations";
    const split = document.createElement("button");
    split.type = "button";
    split.textContent = "Split";
    split.addEventListener("click", () => {
      const length = line.currentText.length;
      let cursor = editor.selectionStart ?? length;
      if (cursor <= 0 || cursor >= length) cursor = Math.floor(length / 2);
      const left = line.currentText.slice(0, cursor);
      const right = line.currentText.slice(cursor);
      if (!left.trim() || !right.trim()) {
        notify("The line is too short to split.");
        return;
      }
      const fraction = cursor / (length || 1);
      const first: ReviewedLine = {
        ...line,
        currentText: left,
        state: "Edited",
        bounds: { x: line.bounds.x, y: line.bounds.y, width: line.bounds.width * fraction, height: line.bounds.height },
      };
      const second: ReviewedLine = {
        pageIndex: line.pageIndex,
        lineId: `synthetic-${++syntheticLineCounter}`,
        rawText: "",
        currentText: right,
        state: "Edited",
        initialState: "Edited",
        bounds: { x: line.bounds.x + line.bounds.width * fraction, y: line.bounds.y, width: line.bounds.width * (1 - fraction), height: line.bounds.height },
        selected: false,
        flagged: false,
        issues: [],
      };
      pushUndo(reviewed);
      reviewed.lines.splice(index, 1, first, second);
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    const merge = document.createElement("button");
    merge.type = "button";
    merge.textContent = "Merge down";
    merge.disabled = index + 1 >= reviewed.lines.length;
    merge.addEventListener("click", () => {
      const next = reviewed.lines[index + 1];
      if (!next) return;
      const merged: ReviewedLine = {
        pageIndex: line.pageIndex,
        lineId: line.lineId,
        rawText: line.rawText,
        currentText: `${line.currentText} ${next.currentText}`.trim(),
        state: "Edited",
        initialState: line.initialState,
        bounds: line.pageIndex === next.pageIndex ? unionBounds(line.bounds, next.bounds) : line.bounds,
        selected: line.selected || next.selected,
        flagged: line.flagged || next.flagged,
        issues: [...line.issues, ...next.issues],
      };
      pushUndo(reviewed);
      reviewed.lines.splice(index, 2, merged);
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    const remove = document.createElement("button");
    remove.type = "button";
    remove.textContent = "Delete";
    remove.addEventListener("click", () => {
      pushUndo(reviewed);
      reviewed.lines.splice(index, 1);
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    const moveUp = document.createElement("button");
    moveUp.type = "button";
    moveUp.textContent = "Move up";
    moveUp.disabled = index === 0;
    moveUp.addEventListener("click", () => {
      if (index === 0) return;
      pushUndo(reviewed);
      const previous = reviewed.lines[index - 1];
      reviewed.lines[index - 1] = line;
      reviewed.lines[index] = previous;
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    const moveDown = document.createElement("button");
    moveDown.type = "button";
    moveDown.textContent = "Move down";
    moveDown.disabled = index === reviewed.lines.length - 1;
    moveDown.addEventListener("click", () => {
      if (index === reviewed.lines.length - 1) return;
      pushUndo(reviewed);
      const next = reviewed.lines[index + 1];
      reviewed.lines[index + 1] = line;
      reviewed.lines[index] = next;
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    const normalize = document.createElement("button");
    normalize.type = "button";
    normalize.textContent = "Normalize\u2026";
    normalize.addEventListener("click", () => {
      toggleNormalizationPanel(row, line, editor, setState, reviewed, article, reviewList, pageSvgs, toolbar, normalize);
    });
    operations.append(split, merge, remove, moveUp, moveDown, normalize);

    // Badge showing a previously applied normalization (P12-005). Rendered as
    // text; the record is metadata, not executable content.
    if (line.normalization) {
      const badge = document.createElement("span");
      badge.className = "review-issue issue-normalized";
      const ruleLabels = line.normalization.rules
        .map((id) => NORMALIZATION_RULES.find((rule) => rule.id === id)?.label ?? id)
        .join(", ");
      badge.textContent = `Normalized: ${ruleLabels}${line.normalization.dictionaryApplied ? " + dictionary" : ""}`;
      issues.append(badge);
    }

    label.append(state);
    header.append(select, label);
    row.append(header, editor, issues, decisions, operations, raw);
    row.addEventListener("click", (event) => {
      if (event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLInputElement || event.target instanceof HTMLDetailsElement || event.target instanceof HTMLButtonElement || event.target instanceof HTMLElement && (event.target.closest("summary") || event.target.closest(".normalization-panel"))) return;
      selectReviewLine(article, index);
    });
    reviewList.append(row);
  });

  // Apply the active-line highlight after the rows exist. The active index is
  // clamped to the current line count so a delete or filter change never leaves
  // the highlight pointing at a removed row (P12-004).
  activeLine = Math.min(Math.max(activeLine, 0), Math.max(0, reviewed.lines.length - 1));
  article.querySelectorAll<SVGRectElement>(".source-region").forEach((region) => {
    region.classList.toggle("active", Number(region.dataset.lineIndex) === activeLine);
  });
  reviewList.querySelectorAll<HTMLElement>(".review-line").forEach((row) => {
    row.classList.toggle("active", Number(row.dataset.lineIndex) === activeLine);
  });
  updateMagnifier(article, reviewed);
}

// Builds the review toolbar: status filter buttons, issue navigation and the
// per-page completion summary (P12-002). Counts are recomputed from the current
// review state on every render so they never drift.
function renderReviewToolbar(article: HTMLElement, reviewed: ReviewedDocument, toolbar: HTMLElement, reviewList: HTMLElement, pageSvgs: readonly SVGSVGElement[]): void {
  toolbar.replaceChildren();

  const filterGroup = document.createElement("div");
  filterGroup.className = "review-filter-group";
  filterGroup.setAttribute("role", "group");
  filterGroup.setAttribute("aria-label", "Review status filter");
  for (const filter of reviewFilters) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "review-filter";
    button.textContent = filter.label;
    button.dataset.filter = filter.value;
    button.setAttribute("aria-pressed", String(activeFilter === filter.value));
    button.addEventListener("click", () => {
      activeFilter = filter.value;
      activeDocument = reviewed;
      activeLine = 0;
      renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
    });
    filterGroup.append(button);
  }
  toolbar.append(filterGroup);

  // Bulk selection actions (P12-004): accept/reject all selected lines in the
  // active document. These operate on the existing per-line checkboxes, so the
  // user can select lines individually and then apply a bulk action. Disabled
  // when no lines are selected. Each action is undoable via the shared stack.
  const bulkGroup = document.createElement("div");
  bulkGroup.className = "review-bulk-group";
  const selectedCount = selectedLineCount();
  const bulkAccept = document.createElement("button");
  bulkAccept.type = "button";
  bulkAccept.className = "review-bulk-button";
  bulkAccept.textContent = `Accept selected (${selectedCount})`;
  bulkAccept.disabled = selectedCount === 0;
  bulkAccept.addEventListener("click", () => {
    const context = activeReviewContext;
    if (!context) return;
    const targets = context.reviewed.lines.filter((line) => line.selected);
    if (targets.length === 0) return;
    pushUndo(context.reviewed);
    targets.forEach((line) => {
      line.state = "Accepted";
      line.initialState = "Accepted";
    });
    rerenderReview(context);
  });
  const bulkReject = document.createElement("button");
  bulkReject.type = "button";
  bulkReject.className = "review-bulk-button";
  bulkReject.textContent = `Reject selected (${selectedCount})`;
  bulkReject.disabled = selectedCount === 0;
  bulkReject.addEventListener("click", () => {
    const context = activeReviewContext;
    if (!context) return;
    const targets = context.reviewed.lines.filter((line) => line.selected);
    if (targets.length === 0) return;
    pushUndo(context.reviewed);
    targets.forEach((line) => {
      line.state = "Needs correction";
      line.initialState = "Needs correction";
    });
    rerenderReview(context);
  });
  bulkGroup.append(bulkAccept, bulkReject);
  toolbar.append(bulkGroup);

  const nav = document.createElement("div");
  nav.className = "review-nav";
  const visible = filteredLineIndices(reviewed, activeFilter);
  const position = visible.indexOf(activeLine);
  const counter = document.createElement("span");
  counter.className = "review-nav-count";
  counter.textContent = visible.length === 0 ? "No matching lines" : `Issue ${position + 1} of ${visible.length}`;
  const previous = document.createElement("button");
  previous.type = "button";
  previous.className = "review-nav-button";
  previous.textContent = "Previous";
  previous.disabled = visible.length === 0 || position <= 0;
  previous.addEventListener("click", () => {
    if (position <= 0) return;
    activeLine = visible[position - 1];
    selectReviewLine(article, activeLine);
    // Re-render the toolbar so the counter and Previous/Next disabled states
    // reflect the new position instead of the values captured at render time.
    renderReviewToolbar(article, reviewed, toolbar, reviewList, pageSvgs);
  });
  const next = document.createElement("button");
  next.type = "button";
  next.className = "review-nav-button";
  next.textContent = "Next";
  next.disabled = visible.length === 0 || position >= visible.length - 1;
  next.addEventListener("click", () => {
    if (position >= visible.length - 1) return;
    activeLine = visible[position + 1];
    selectReviewLine(article, activeLine);
    // Re-render the toolbar so the counter and Previous/Next disabled states
    // reflect the new position instead of the values captured at render time.
    renderReviewToolbar(article, reviewed, toolbar, reviewList, pageSvgs);
  });
  const help = document.createElement("button");
  help.type = "button";
  help.className = "review-help-button";
  help.textContent = "?";
  help.setAttribute("aria-label", "Keyboard shortcuts");
  help.title = "Keyboard shortcuts (?)";
  help.addEventListener("click", () => toggleHelpDialog());
  nav.append(counter, previous, next, help);
  toolbar.append(nav);

  // Per-page completion summary (P12-002): remaining attention counts per page,
  // reported as counts rather than a misleading accuracy percentage.
  const summary = document.createElement("div");
  summary.className = "review-summary";
  const pageCount = reviewed.document.pages.length;
  for (let pageIndex = 0; pageIndex < pageCount; pageIndex += 1) {
    const { total, remaining } = pageReviewSummary(reviewed, pageIndex);
    if (total === 0) continue;
    const item = document.createElement("span");
    item.className = "review-summary-item";
    item.textContent = remaining === 0
      ? `Page ${pageIndex + 1}: ${total} reviewed`
      : `Page ${pageIndex + 1}: ${remaining} of ${total} need review`;
    summary.append(item);
  }
  toolbar.append(summary);
}

function parseExportScope(value: string): ExportScope {
  if (value === "selected") return { kind: "selected" };
  const match = /^page:(\d+):(\d+)$/.exec(value);
  if (match) return { kind: "page", docId: Number(match[1]), pageIndex: Number(match[2]) };
  return { kind: "all" };
}

function selectedLineCount(): number {
  return reviewedDocuments.reduce((total, documentResult) => total + documentResult.lines.filter((line) => line.selected).length, 0);
}

// Rebuilds the export scope options from the current review state. The previous
// choice is kept when it still exists; page scopes are keyed by the document's
// stable id, so removing another document never retargets the selection.
function refreshExportScope(): void {
  const previous = exportScopeSelect.value;
  const options: { value: string; label: string }[] = [
    { value: "all", label: "All lines" },
    { value: "selected", label: `Selected lines (${selectedLineCount()})` },
  ];
  for (const documentResult of reviewedDocuments) {
    const pageCount = documentResult.document.pages.length;
    for (let pageIndex = 0; pageIndex < pageCount; pageIndex += 1) {
      if (!documentResult.lines.some((line) => line.pageIndex === pageIndex)) continue;
      options.push({ value: `page:${documentResult.docId}:${pageIndex}`, label: `${documentResult.fileName} · Page ${pageIndex + 1}` });
    }
  }
  exportScopeSelect.replaceChildren(...options.map((option) => {
    const node = document.createElement("option");
    node.value = option.value;
    node.textContent = option.label;
    return node;
  }));
  exportScopeSelect.value = options.some((option) => option.value === previous) ? previous : "all";
}

function scopedDocuments(scope: ExportScope): ReviewedDocument[] {
  if (scope.kind === "page") {
    const documentResult = reviewedDocuments.find((candidate) => candidate.docId === scope.docId);
    return documentResult ? [documentResult] : [];
  }
  return reviewedDocuments;
}

function scopedLines(documentResult: ReviewedDocument, scope: ExportScope): ReviewedLine[] {
  if (scope.kind === "all") return documentResult.lines;
  if (scope.kind === "selected") return documentResult.lines.filter((line) => line.selected);
  return documentResult.lines.filter((line) => line.pageIndex === scope.pageIndex);
}

// Non-"all" scopes omit documents that contribute no lines so an export never
// contains empty sections; the "all" scope keeps its original shape exactly.
function hasScopedContent(scope: ExportScope): boolean {
  if (scope.kind === "all") return true;
  return scopedDocuments(scope).some((documentResult) => scopedLines(documentResult, scope).length > 0);
}

function emptyScopeMessage(scope: ExportScope): string {
  return scope.kind === "selected" ? "Select at least one line to export." : "The selected page has no recognized lines.";
}

function textProjection(scope: ExportScope): string {
  return scopedDocuments(scope)
    .map((documentResult) => {
      const lines = scopedLines(documentResult, scope);
      if (scope.kind !== "all" && lines.length === 0) return null;
      const pages = documentResult.document.pages.map((_, pageIndex) => lines
        .filter((line) => line.pageIndex === pageIndex)
        .map((line) => line.currentText)
        .join("\n"));
      return `${documentResult.fileName}\n${pages.join("\n\n")}`;
    })
    .filter((section): section is string => section !== null)
    .join("\n\n");
}

// Markdown projection: one `#` heading per source file, a `## Page N` heading
// per page when the document has more than one page, and each reviewed line as
// its own paragraph so the recognized line structure survives Markdown rendering.
function markdownProjection(scope: ExportScope): string {
  return scopedDocuments(scope)
    .map((documentResult) => {
      const lines = scopedLines(documentResult, scope);
      if (scope.kind !== "all" && lines.length === 0) return null;
      const pageCount = documentResult.document.pages.length;
      const sections: string[] = [];
      for (let pageIndex = 0; pageIndex < pageCount; pageIndex += 1) {
        const body = lines
          .filter((line) => line.pageIndex === pageIndex)
          .map((line) => line.currentText.trim())
          .filter((text) => text.length > 0)
          .join("\n\n");
        if (!body) continue;
        sections.push(pageCount > 1 ? `## Page ${pageIndex + 1}\n\n${body}` : body);
      }
      const heading = `# ${documentResult.fileName}`;
      return sections.length ? `${heading}\n\n${sections.join("\n\n")}` : heading;
    })
    .filter((section): section is string => section !== null)
    .join("\n\n");
}

// --- Export profiles (P12-008) ---
// The active profile drives export filenames and the default target. It is
// deliberately small and portable so the same JSON can be consumed by the
// native CLI when profile execution lands.

const exportProfileSelect = element<HTMLSelectElement>("export-profile");
const exportProfileSave = element<HTMLButtonElement>("export-profile-save");
const exportProfileLoad = element<HTMLButtonElement>("export-profile-load");
const exportProfileFile = element<HTMLInputElement>("export-profile-file");

// Workflow profile execution (P12-010). The active profile drives the
// "Run workflow" button; when no profile is loaded, the button is disabled
// and the standard "Run OCR" path is used instead.
const workflowLoad = element<HTMLButtonElement>("workflow-load");
const workflowRun = element<HTMLButtonElement>("workflow-run");
const workflowFile = element<HTMLInputElement>("workflow-file");
let activeWorkflowProfile: WorkflowProfile | null = null;

// Builds the filename for an export from the active profile's template. The
// context is derived from the current scope so {name}/{count}/{scope} reflect
// what is actually being exported.
function exportFilename(extension: string, scope: ExportScope): string {
  const documents = scopedDocuments(scope);
  const lineCount = documents.reduce((total, documentResult) => total + scopedLines(documentResult, scope).length, 0);
  const now = new Date();
  const context = {
    name: documents.length === 1 ? documents[0].fileName.replace(/\.[^.]+$/, "") : "multiple",
    date: now.toISOString().slice(0, 10),
    time: now.toISOString().slice(11, 19).replaceAll(":", "-"),
    engine: documents[0]?.document.provenance.engine.id ?? "unknown",
    scope: scope.kind,
    count: documents.length === 1 ? lineCount : documents.length,
  };
  const base = renderFilenameTemplate(activeExportProfile.filename.template, context);
  return `${base}.${extension}`;
}

function refreshExportProfileSelect(): void {
  const options = [{ value: "default", label: `${DEFAULT_PROFILE.name} (default)` }];
  exportProfileSelect.replaceChildren(...options.map((option) => {
    const node = document.createElement("option");
    node.value = option.value;
    node.textContent = option.label;
    return node;
  }));
  exportProfileSelect.value = "default";
}

function applyExportProfile(profile: ExportProfile): void {
  activeExportProfile = profile;
  refreshExportProfileSelect();
  notify(`Export profile "${profile.name}" loaded (v${profile.profile_version}).`);
}

function saveActiveExportProfile(): void {
  downloadFile(
    `${renderFilenameTemplate(activeExportProfile.filename.template, { name: "profile", date: new Date().toISOString().slice(0, 10), time: "", engine: "", scope: "", count: 0 })}.json`,
    serializeExportProfile(activeExportProfile),
    "application/json;charset=utf-8",
  );
  notify("Export profile saved locally.");
}

async function importExportProfile(file: File): Promise<void> {
  let parsed: unknown;
  try {
    parsed = JSON.parse(await file.text());
  } catch {
    notify("The selected file is not valid JSON.");
    return;
  }
  const result = parseExportProfile(parsed);
  if (!result.ok) {
    notify(result.error);
    return;
  }
  applyExportProfile(result.profile);
}

// --- Workflow profile execution (P12-010) ---
// Loads a workflow profile from a JSON file and runs it against the queue.
// The workflow runner orchestrates the steps; recognize steps use the same
// worker-based recognition as the standard path. Normalize and export steps
// are reported as skipped (adapter capabilities not yet implemented).

async function importWorkflowProfile(file: File): Promise<void> {
  let parsed: unknown;
  try {
    parsed = JSON.parse(await file.text());
  } catch {
    notify("The selected file is not valid JSON.");
    return;
  }
  const result = parseWorkflowProfile(parsed);
  if (!result.ok) {
    notify(result.error);
    return;
  }
  activeWorkflowProfile = result.profile;
  workflowRun.disabled = false;
  exportControls.hidden = false;
  notify(`Workflow profile "${result.profile.name}" loaded (v${result.profile.profile_version}).`);
}

async function runWorkflowFromQueue(): Promise<void> {
  if (!activeWorkflowProfile || !queue.length || activeWorker) {
    notify("Workflow cannot run: profile not loaded, queue empty, or worker active.");
    return;
  }
  const files = queue.map(({ file }) => file);
  cancelled = false;
  const startedAt = performance.now();
  const worker = new Worker(new URL("./ocr-worker.ts", import.meta.url), { type: "module" });
  activeWorker = worker;
  clearResults();
  resultContent.hidden = false;
  resultEmpty.hidden = true;
  exportControls.hidden = false;
  runButton.disabled = true;
  clearButton.disabled = true;
  cancelButton.hidden = false;
  workflowRun.disabled = true;

  const minimumScore = Number(thresholdInput.value);
  const inputs: WorkflowInput[] = [];
  for (const file of files) {
    const prepared = await prepareImageFile(file);
    const bytes = prepared ? await imageDataToBytes(prepared.imageData) : await file.arrayBuffer();
    if (cancelled) break;
    inputs.push({ document_id: file.name, bytes });
  }

  try {
    const result = await runWorkflow(activeWorkflowProfile, inputs, {
      recognize: async (_engineId, input) => {
        if (cancelled) throw new DOMException("Recognition was cancelled.", "AbortError");
        recognitionStatus.textContent = `Recognizing ${input.document_id}...`;
        return waitForRecognition(worker, input.bytes, minimumScore);
      },
      isEngineAvailable: (engineId) => {
        // The Web app only has the classical engine registered in the worker.
        // Neural engines are not available in the browser worker context.
        return engineId === null || engineId === "classical-template-baseline";
      },
      isCancelled: () => cancelled,
    });

    if (!result.ok) {
      notify(`Workflow failed: ${result.error.kind}`);
      return;
    }

    let completed = 0;
    for (let i = 0; i < result.report.files.length; i += 1) {
      const outcome = result.report.files[i];
      if (outcome.status === "recognized" && outcome.document) {
        renderDocument(files[i], outcome.document as OcrDocument);
        completed += 1;
      } else if (outcome.status === "failed" && outcome.error) {
        const failure = document.createElement("p");
        failure.className = "recognition-error";
        failure.textContent = `${outcome.document_id}: ${outcome.error}`;
        resultContent.append(failure);
      }
    }

    const elapsed = ((performance.now() - startedAt) / 1000).toFixed(1);
    recognitionStatus.textContent = result.report.cancelled
      ? `Workflow cancelled after ${completed} of ${files.length} file(s) in ${elapsed}s.`
      : `Workflow finished: ${completed} of ${files.length} file(s) recognized in ${elapsed}s.`;
    if (!result.report.cancelled && completed > 0) void runPageDiagnostics();
  } finally {
    activeWorker?.terminate();
    activeWorker = undefined;
    cancelButton.hidden = true;
    clearButton.disabled = queue.length === 0;
    runButton.disabled = queue.length === 0;
    workflowRun.disabled = activeWorkflowProfile === null;
  }
}

// --- Page manager (P12-006) ---
// Thumbnails, reorder, delete, duplicate over the working set of recognized pages.
// The working set is the `reviewedDocuments` array; export iterates it in order,
// so reordering the array directly controls export order (acceptance criterion 2).
// Delete/duplicate operate on the working set only; `pdfSource.source.bytes` is
// never mutated, preserving source immutability (acceptance criterion 1).

const selectedPageIndices = new Set<number>();

function renderPageManager(): void {
  if (reviewedDocuments.length === 0) {
    pageManager.hidden = true;
    pageManagerSuggestions.hidden = true;
    return;
  }
  pageManager.hidden = false;
  pageManagerCount.textContent = `${reviewedDocuments.length} page${reviewedDocuments.length === 1 ? "" : "s"}`;
  pageManagerStrip.replaceChildren();
  const duplicates = duplicatePairsByIndex();

  reviewedDocuments.forEach((reviewed, index) => {
    const item = document.createElement("div");
    item.className = selectedPageIndices.has(index) ? "page-manager-item selected" : "page-manager-item";
    item.dataset.index = String(index);
    if (reviewed.perceptualHash) item.dataset.perceptualHash = reviewed.perceptualHash;
    item.setAttribute("role", "listitem");
    item.setAttribute("tabindex", "0");

    const thumb = document.createElement("img");
    thumb.className = "page-manager-thumb";
    thumb.src = reviewed.sourceUrl ?? "";
    thumb.alt = `Page ${index + 1}: ${reviewed.fileName}`;

    const label = document.createElement("div");
    label.className = "page-manager-label";
    label.textContent = reviewed.fileName;

    // Diagnostic badges (P12-007): advisory only, never auto-removing.
    const badges: string[] = [];
    if (reviewed.diagnostics?.isNearBlank) badges.push("blank?");
    if (reviewed.diagnostics?.isLowContrast) badges.push("low contrast");
    const duplicateOf = duplicates.get(index);
    if (duplicateOf && duplicateOf.length > 0) {
      badges.push(`duplicate of page ${duplicateOf.map((other) => other + 1).join(", ")}`);
    }
    if (badges.length > 0) {
      const badgeRow = document.createElement("div");
      badgeRow.className = "page-manager-badges";
      for (const text of badges) {
        const badge = document.createElement("span");
        badge.className = "page-manager-badge";
        badge.textContent = text;
        badgeRow.append(badge);
      }
      item.append(badgeRow);
    }

    const controls = document.createElement("div");
    controls.className = "page-manager-controls";

    const moveUp = document.createElement("button");
    moveUp.type = "button";
    moveUp.textContent = "↑";
    moveUp.title = "Move up";
    moveUp.disabled = index === 0;
    moveUp.addEventListener("click", (e) => {
      e.stopPropagation();
      if (index === 0) return;
      [reviewedDocuments[index - 1], reviewedDocuments[index]] = [reviewedDocuments[index], reviewedDocuments[index - 1]];
      renderPageManager();
      refreshExportScope();
    });

    const moveDown = document.createElement("button");
    moveDown.type = "button";
    moveDown.textContent = "↓";
    moveDown.title = "Move down";
    moveDown.disabled = index === reviewedDocuments.length - 1;
    moveDown.addEventListener("click", (e) => {
      e.stopPropagation();
      if (index === reviewedDocuments.length - 1) return;
      [reviewedDocuments[index + 1], reviewedDocuments[index]] = [reviewedDocuments[index], reviewedDocuments[index + 1]];
      renderPageManager();
      refreshExportScope();
    });

    controls.append(moveUp, moveDown);
    item.append(thumb, label, controls);

    item.addEventListener("click", () => {
      if (selectedPageIndices.has(index)) {
        selectedPageIndices.delete(index);
        item.classList.remove("selected");
      } else {
        selectedPageIndices.add(index);
        item.classList.add("selected");
      }
      updatePageManagerActions();
    });

    pageManagerStrip.append(item);
  });

  updatePageManagerActions();
  renderSuggestions();
}

function updatePageManagerActions(): void {
  const hasSelection = selectedPageIndices.size > 0;
  pageManagerDuplicate.disabled = !hasSelection;
  pageManagerDelete.disabled = !hasSelection;
}

function duplicateSelectedPages(): void {
  if (selectedPageIndices.size === 0) return;
  const indices = [...selectedPageIndices].sort((a, b) => b - a);
  for (const index of indices) {
    const source = reviewedDocuments[index];
    const duplicate: ReviewedDocument = {
      docId: ++documentCounter,
      fileName: `${source.fileName} (copy)`,
      document: source.document,
      lines: source.lines.map((line) => ({ ...line })),
      pdfSource: source.pdfSource,
      undoStack: [],
      redoStack: [],
    };
    reviewedDocuments.splice(index + 1, 0, duplicate);
  }
  selectedPageIndices.clear();
  renderPageManager();
  refreshExportScope();
  notify(`Duplicated ${indices.length} page${indices.length === 1 ? "" : "s"}.`);
}

function deleteSelectedPages(): void {
  if (selectedPageIndices.size === 0) return;
  const indices = [...selectedPageIndices].sort((a, b) => b - a);
  for (const index of indices) {
    const reviewed = reviewedDocuments[index];
    const article = document.querySelector(`[data-doc-id="${reviewed.docId}"]`);
    if (article) {
      const sourceUrl = (article as HTMLElement).dataset.sourceUrl;
      if (sourceUrl) URL.revokeObjectURL(sourceUrl);
      article.remove();
    }
    reviewedDocuments.splice(index, 1);
  }
  selectedPageIndices.clear();
  renderPageManager();
  refreshExportScope();
  exportControls.hidden = reviewedDocuments.length === 0;
  notify(`Deleted ${indices.length} page${indices.length === 1 ? "" : "s"}.`);
}

// --- Page diagnostics (P12-007) ---
// Deterministic blank/low-contrast analysis and dHash duplicate detection over
// the working set. Suggestions are advisory: pages are only removed when the
// user explicitly selects them and confirms deletion.

const DIAGNOSTICS_MAX_DIMENSION = 256;

async function loadImageData(url: string): Promise<ImageData | null> {
  try {
    const response = await fetch(url);
    const blob = await response.blob();
    const bitmap = await createImageBitmap(blob);
    const scale = Math.min(1, DIAGNOSTICS_MAX_DIMENSION / Math.max(bitmap.width, bitmap.height));
    const width = Math.max(1, Math.round(bitmap.width * scale));
    const height = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = new OffscreenCanvas(width, height);
    const ctx = canvas.getContext("2d");
    if (!ctx) { bitmap.close(); return null; }
    ctx.drawImage(bitmap, 0, 0, width, height);
    const imageData = ctx.getImageData(0, 0, width, height);
    bitmap.close();
    return imageData;
  } catch {
    return null;
  }
}

async function runPageDiagnostics(): Promise<void> {
  for (const reviewed of reviewedDocuments) {
    if (!reviewed.sourceUrl) continue;
    const imageData = await loadImageData(reviewed.sourceUrl);
    if (!imageData) continue;
    reviewed.diagnostics = analyzePageImage(imageData);
    reviewed.perceptualHash = computePerceptualHash(imageData);
  }
  // Deterministic completion signal so tests (and future UI) can wait for
  // diagnostics instead of polling or guessing at timing.
  pageManager.dataset.diagnosticsComplete = "true";
  renderPageManager();
}

function duplicatePairsByIndex(): Map<number, number[]> {
  const pairs = new Map<number, number[]>();
  const indexed = reviewedDocuments
    .map((reviewed, index) => ({ reviewed, index }))
    .filter(({ reviewed }) => reviewed.perceptualHash !== undefined);
  const candidatePairs = findDuplicateCandidates(indexed.map(({ reviewed }) => reviewed.perceptualHash!));
  for (const [a, b] of candidatePairs) {
    const indexA = indexed[a].index;
    const indexB = indexed[b].index;
    if (!pairs.has(indexA)) pairs.set(indexA, []);
    if (!pairs.has(indexB)) pairs.set(indexB, []);
    pairs.get(indexA)!.push(indexB);
    pairs.get(indexB)!.push(indexA);
  }
  return pairs;
}

function suggestedPageIndices(): number[] {
  const duplicates = duplicatePairsByIndex();
  const suggested = new Set<number>();
  reviewedDocuments.forEach((reviewed, index) => {
    if (reviewed.diagnostics?.isNearBlank || reviewed.diagnostics?.isLowContrast) suggested.add(index);
    if (duplicates.has(index)) suggested.add(index);
  });
  return [...suggested].sort((a, b) => a - b);
}

function renderSuggestions(): void {
  const suggested = suggestedPageIndices();
  if (suggested.length === 0) {
    pageManagerSuggestions.hidden = true;
    return;
  }
  pageManagerSuggestions.hidden = false;
  pageManagerSuggestionsText.textContent = `${suggested.length} page${suggested.length === 1 ? "" : "s"} look${suggested.length === 1 ? "s" : ""} blank, low-contrast or duplicated. Review before removing.`;
}

function selectSuggestedPages(): void {
  const suggested = suggestedPageIndices();
  if (suggested.length === 0) return;
  selectedPageIndices.clear();
  for (const index of suggested) selectedPageIndices.add(index);
  renderPageManager();
  notify(`Selected ${suggested.length} suggested page${suggested.length === 1 ? "" : "s"}. Confirm deletion to remove.`);
}

function safeDownloadName(name: string): string {
  return name.normalize("NFKC").replace(/[^\p{L}\p{N}._ -]+/gu, "_").replace(/^\.+/, "").trim() || "clearocr-results";
}

function downloadBlob(name: string, blob: Blob): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = safeDownloadName(name);
  anchor.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function downloadFile(name: string, contents: string, type: string): void {
  downloadBlob(name, new Blob([contents], { type }));
}

// Exports the recognized PDF pages as a searchable PDF: the original page
// artwork is preserved and an invisible text layer of the reviewed lines is
// overlaid so the result is selectable and full-text searchable (APP-023).
// Only PDF-sourced reviews carry geometry; image-only reviews are skipped.
async function exportSearchablePdf(): Promise<void> {
  const scope = parseExportScope(exportScopeSelect.value);
  const pdfDocuments = scopedDocuments(scope).filter((documentResult) => documentResult.pdfSource);
  if (pdfDocuments.length === 0) {
    notify("Searchable PDF export needs a recognized PDF. Run OCR on a PDF page first.");
    return;
  }
  if (!hasScopedContent(scope)) {
    notify(emptyScopeMessage(scope));
    return;
  }
  try {
    const pdfBytes = await buildSearchablePdf(pdfDocuments, scope);
    const baseName = pdfDocuments.length === 1
      ? pdfDocuments[0].fileName.replace(/\.pdf$/i, "")
      : "clearocr-searchable";
    downloadBlob(`${baseName}-searchable.pdf`, new Blob([pdfBytes.slice().buffer as ArrayBuffer], { type: "application/pdf" }));
    notify("Searchable PDF exported locally.");
  } catch (error) {
    notify(error instanceof Error ? error.message : "The searchable PDF could not be built.");
  }
}

// --- Undo/redo for discrete review actions (P12-004) ---
// Each discrete action (accept, reject, flag, split, merge, delete, reorder,
// restore) pushes a snapshot of the line array before mutating. Text edits
// inside the textarea use the browser's native Ctrl+Z, so keystrokes never
// flood the stack. Snapshots are capped to bound memory.

function cloneLines(lines: ReviewedLine[]): ReviewedLine[] {
  return lines.map((line) => ({ ...line, issues: [...line.issues] }));
}

function pushUndo(reviewed: ReviewedDocument): void {
  reviewed.undoStack.push(cloneLines(reviewed.lines));
  if (reviewed.undoStack.length > MAX_UNDO_STEPS) reviewed.undoStack.shift();
  reviewed.redoStack.length = 0;
}

function rerenderReview(context: ReviewContext): void {
  const { reviewed } = context;
  activeLine = Math.min(activeLine, Math.max(0, reviewed.lines.length - 1));
  renderReview(context.article, reviewed, context.reviewList, context.pageSvgs, context.toolbar);
}

function undoReview(context: ReviewContext): void {
  const { reviewed } = context;
  const snapshot = reviewed.undoStack.pop();
  if (!snapshot) return;
  reviewed.redoStack.push(cloneLines(reviewed.lines));
  reviewed.lines = snapshot;
  rerenderReview(context);
}

function redoReview(context: ReviewContext): void {
  const { reviewed } = context;
  const snapshot = reviewed.redoStack.pop();
  if (!snapshot) return;
  reviewed.undoStack.push(cloneLines(reviewed.lines));
  reviewed.lines = snapshot;
  rerenderReview(context);
}

// --- Keyboard navigation and actions (P12-004) ---

// Moves the active line by `direction` within the currently visible (filtered)
// lines, without focusing the textarea so the next shortcut still applies.
function navigateReview(context: ReviewContext, direction: 1 | -1): void {
  const visible = filteredLineIndices(context.reviewed, activeFilter);
  if (visible.length === 0) return;
  const position = visible.indexOf(activeLine);
  const nextPosition = position === -1
    ? (direction > 0 ? 0 : visible.length - 1)
    : Math.max(0, Math.min(visible.length - 1, position + direction));
  if (nextPosition === position) return;
  activeLine = visible[nextPosition];
  selectReviewLine(context.article, activeLine, false);
  renderReviewToolbar(context.article, context.reviewed, context.toolbar, context.reviewList, context.pageSvgs);
}

// Delegates a review action to the active line's button so all existing logic
// (including undo snapshots and re-render) is reused rather than duplicated.
function actOnActiveLine(context: ReviewContext, action: "accept" | "reject" | "flag"): void {
  const row = context.article.querySelector<HTMLElement>(`.review-line[data-line-index="${activeLine}"]`);
  row?.querySelector<HTMLElement>(`[data-action="${action}"]`)?.click();
}

// --- Keyboard shortcuts help dialog (P12-004) ---

let helpDialog: HTMLDialogElement | undefined;

function ensureHelpDialog(): HTMLDialogElement {
  if (helpDialog) return helpDialog;
  const dialog = document.createElement("dialog");
  dialog.className = "review-help-dialog";
  dialog.setAttribute("aria-label", "Keyboard shortcuts");
  const heading = document.createElement("h2");
  heading.textContent = "Review keyboard shortcuts";
  const list = document.createElement("dl");
  list.className = "review-help-list";
  const shortcuts: [string, string][] = [
    ["n", "Next line"],
    ["p", "Previous line"],
    ["a", "Accept active line"],
    ["r", "Mark active line as needing correction"],
    ["f", "Flag / unflag active line"],
    ["Ctrl+Z / Cmd+Z", "Undo last review action"],
    ["Ctrl+Shift+Z / Cmd+Shift+Z", "Redo"],
    ["?", "Toggle this help"],
    ["Esc", "Close help"],
  ];
  for (const [key, description] of shortcuts) {
    const term = document.createElement("dt");
    term.textContent = key;
    const detail = document.createElement("dd");
    detail.textContent = description;
    list.append(term, detail);
  }
  const note = document.createElement("p");
  note.className = "review-help-note";
  note.textContent = "Shortcuts are disabled while typing in a text field. Text edits inside a line use the browser's native undo.";
  dialog.append(heading, list, note);
  document.body.append(dialog);
  helpDialog = dialog;
  return dialog;
}

function toggleHelpDialog(): void {
  const dialog = ensureHelpDialog();
  if (dialog.open) dialog.close();
  else dialog.showModal();
}

// Focus safety: shortcuts must not fire while the user is typing in a text
// input, textarea, select, or contenteditable region. Checkboxes, radios,
// buttons and other non-text inputs are excluded so review shortcuts (and
// undo/redo) still work while a selection checkbox or button has focus.
function isTextEditingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable) return true;
  if (tag !== "INPUT") return false;
  const input = target as HTMLInputElement;
  return NON_TEXT_INPUT_TYPES[input.type] === undefined;
}

// Input types that do not accept typed text; shortcuts stay active for these.
const NON_TEXT_INPUT_TYPES: Record<string, true> = {
  checkbox: true,
  radio: true,
  button: true,
  submit: true,
  reset: true,
  file: true,
  range: true,
  color: true,
};

// Magnified crop panel (P12-003): a nearest-neighbor zoom of the source image
// around the active review line, with the exact line bounds outlined. The crop
// rect is derived from the line's source-space bounds plus padding, clamped to
// the image, so every edit stays visually tied to the original source geometry.
function createMagnifier(): HTMLElement {
  const panel = document.createElement("div");
  panel.className = "review-magnifier";
  panel.hidden = true;
  const canvas = document.createElement("canvas");
  canvas.className = "magnifier-canvas";
  canvas.width = 320;
  canvas.height = 160;
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", "Magnified crop of the active line's source region");
  const caption = document.createElement("p");
  caption.className = "magnifier-caption";
  panel.append(canvas, caption);
  return panel;
}

function updateMagnifier(article: HTMLElement, reviewed: ReviewedDocument): void {
  const panel = article.querySelector<HTMLElement>(".review-magnifier");
  if (!panel) return;
  const canvas = panel.querySelector<HTMLCanvasElement>(".magnifier-canvas");
  const caption = panel.querySelector<HTMLElement>(".magnifier-caption");
  if (!canvas || !caption) return;
  const line = reviewed.lines[activeLine];
  const image = article.querySelector<HTMLImageElement>(".source-image-frame img");
  if (!line || !image || !image.complete || !image.naturalWidth) {
    panel.hidden = true;
    return;
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) { panel.hidden = true; return; }
  const pad = Math.max(8, Math.round(line.bounds.height * 0.5));
  const sx = Math.max(0, Math.floor(line.bounds.x - pad));
  const sy = Math.max(0, Math.floor(line.bounds.y - pad));
  const sw = Math.min(image.naturalWidth - sx, Math.ceil(line.bounds.width + pad * 2));
  const sh = Math.min(image.naturalHeight - sy, Math.ceil(line.bounds.height + pad * 2));
  if (sw <= 0 || sh <= 0) { panel.hidden = true; return; }
  const scale = Math.min(canvas.width / sw, canvas.height / sh);
  const dw = sw * scale;
  const dh = sh * scale;
  const dx = (canvas.width - dw) / 2;
  const dy = (canvas.height - dh) / 2;
  ctx.imageSmoothingEnabled = false;
  ctx.fillStyle = "#f7f7f5";
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.drawImage(image, sx, sy, sw, sh, dx, dy, dw, dh);
  ctx.strokeStyle = "#a9f35a";
  ctx.lineWidth = 2;
  ctx.strokeRect(dx + (line.bounds.x - sx) * scale, dy + (line.bounds.y - sy) * scale, line.bounds.width * scale, line.bounds.height * scale);
  caption.textContent = `Line ${activeLine + 1} · source crop ${sw}×${sh}px · nearest-neighbor magnification`;
  panel.hidden = false;
}

// Normalization panel (P12-005): shows a live before/after preview of each
// selected cleanup rule plus an opt-in user dictionary. Nothing is written
// until the user explicitly clicks Apply, so raw OCR text and user edits are
// never silently changed. Toggling the button removes the panel again.
function toggleNormalizationPanel(
  row: HTMLElement,
  line: ReviewedLine,
  editor: HTMLTextAreaElement,
  setState: (value: string) => void,
  reviewed: ReviewedDocument,
  article: HTMLElement,
  reviewList: HTMLElement,
  pageSvgs: readonly SVGSVGElement[],
  toolbar: HTMLElement,
  trigger: HTMLButtonElement,
): void {
  const existing = row.querySelector<HTMLElement>(".normalization-panel");
  if (existing) {
    existing.remove();
    trigger.focus();
    return;
  }

  const panel = document.createElement("div");
  panel.className = "normalization-panel";
  // Keyboard accessibility (P12-011): Escape closes the panel from anywhere
  // inside it (including the dictionary textarea) and returns focus to the
  // trigger button, so the control is never a keyboard trap.
  const closePanel = (): void => {
    panel.remove();
    trigger.focus();
  };
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closePanel();
    }
  });

  const heading = document.createElement("p");
  heading.className = "normalization-heading";
  heading.textContent = "Normalize this line";
  panel.append(heading);

  // Rule checkboxes, all selected by default.
  const ruleChecks = new Map<NormalizationRuleId, HTMLInputElement>();
  const ruleList = document.createElement("div");
  ruleList.className = "normalization-rules";
  for (const rule of NORMALIZATION_RULES) {
    const label = document.createElement("label");
    label.className = "normalization-rule";
    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = true;
    checkbox.dataset.ruleId = rule.id;
    ruleChecks.set(rule.id, checkbox);
    const text = document.createElement("span");
    text.textContent = rule.label;
    label.append(checkbox, text);
    ruleList.append(label);
  }
  panel.append(ruleList);

  // Opt-in user dictionary, persisted locally.
  const stored = loadDictionary();
  const dictToggle = document.createElement("label");
  dictToggle.className = "normalization-dict-toggle";
  const dictCheckbox = document.createElement("input");
  dictCheckbox.type = "checkbox";
  dictCheckbox.checked = stored.enabled;
  const dictText = document.createElement("span");
  dictText.textContent = "Apply user dictionary";
  dictToggle.append(dictCheckbox, dictText);
  panel.append(dictToggle);

  const dictArea = document.createElement("textarea");
  dictArea.className = "normalization-dict";
  dictArea.value = stored.text;
  dictArea.rows = 3;
  dictArea.placeholder = "One correction per line: recieve -> receive";
  dictArea.setAttribute("aria-label", "User correction dictionary");
  panel.append(dictArea);

  // Live preview area, recomputed on every control change.
  const preview = document.createElement("div");
  preview.className = "normalization-preview";
  preview.setAttribute("aria-live", "polite");
  panel.append(preview);

  const selectedRuleIds = (): NormalizationRuleId[] =>
    [...ruleChecks.entries()].filter(([, checkbox]) => checkbox.checked).map(([id]) => id);
  const selectedDictionary = (): DictionaryEntry[] =>
    dictCheckbox.checked ? parseDictionary(dictArea.value) : [];

  const refresh = (): void => {
    const ruleIds = selectedRuleIds();
    const dictionary = selectedDictionary();
    const result = normalizeText(line.currentText, ruleIds, dictionary);
    preview.replaceChildren();
    if (result.text === line.currentText) {
      const none = document.createElement("p");
      none.className = "normalization-nochange";
      none.textContent = "No changes with the current selection.";
      preview.append(none);
      return;
    }
    for (const rulePreview of result.previews) {
      const item = document.createElement("p");
      item.className = "normalization-rule-preview";
      const name = document.createElement("strong");
      name.textContent = rulePreview.label;
      item.append(name);
      item.append(document.createTextNode(
        rulePreview.changed
          ? `: ${JSON.stringify(rulePreview.before)} \u2192 ${JSON.stringify(rulePreview.after)}`
          : ": no change",
      ));
      preview.append(item);
    }
    if (result.dictionaryApplied) {
      const ruleOnly = normalizeText(line.currentText, ruleIds, []).text;
      const item = document.createElement("p");
      item.className = "normalization-rule-preview";
      const name = document.createElement("strong");
      name.textContent = "User dictionary";
      item.append(name);
      item.append(document.createTextNode(`: ${JSON.stringify(ruleOnly)} \u2192 ${JSON.stringify(result.text)}`));
      preview.append(item);
    }
  };

  for (const checkbox of ruleChecks.values()) checkbox.addEventListener("change", refresh);
  dictCheckbox.addEventListener("change", refresh);
  dictArea.addEventListener("input", refresh);

  const actions = document.createElement("div");
  actions.className = "normalization-actions";
  const apply = document.createElement("button");
  apply.type = "button";
  apply.textContent = "Apply";
  apply.addEventListener("click", () => {
    const ruleIds = selectedRuleIds();
    const dictionary = selectedDictionary();
    const result = normalizeText(line.currentText, ruleIds, dictionary);
    if (result.text === line.currentText) {
      notify("Nothing to normalize with the current selection.");
      return;
    }
    pushUndo(reviewed);
    line.currentText = result.text;
    editor.value = result.text;
    setState("Edited");
    line.normalization = {
      rulesetVersion: NORMALIZATION_RULESET_VERSION,
      rules: result.appliedRules,
      dictionaryApplied: result.dictionaryApplied,
      appliedAt: new Date().toISOString(),
    };
    saveDictionary(dictCheckbox.checked, dictArea.value);
    renderReview(article, reviewed, reviewList, pageSvgs, toolbar);
  });
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.textContent = "Cancel";
  cancel.addEventListener("click", closePanel);
  actions.append(apply, cancel);
  panel.append(actions);

  row.append(panel);
  refresh();
  // Move focus into the panel so keyboard users land on the first control.
  ruleChecks.values().next().value?.focus();
}

function selectReviewLine(article: HTMLElement, index: number, focusEditor = true): void {
  const context = articleContexts.get(article);
  if (context) activeReviewContext = context;
  activeLine = index;
  if (context) updateMagnifier(article, context.reviewed);
  article.querySelectorAll<SVGRectElement>(".source-region").forEach((region) => {
    region.classList.toggle("active", Number(region.dataset.lineIndex) === index);
  });
  article.querySelectorAll<HTMLElement>(".review-line").forEach((line) => {
    line.classList.toggle("active", Number(line.dataset.lineIndex) === index);
  });
  const row = article.querySelector<HTMLElement>(`.review-line[data-line-index="${index}"]`);
  row?.scrollIntoView({ block: "nearest" });
  if (focusEditor) row?.querySelector<HTMLElement>("textarea")?.focus({ preventScroll: true });
}

function removeResultsNamed(names: ReadonlySet<string>): void {
  resultContent.querySelectorAll<HTMLElement>(".recognition-result").forEach((article) => {
    if (!names.has(article.dataset.sourceName ?? "")) return;
    const sourceUrl = article.dataset.sourceUrl;
    if (sourceUrl) URL.revokeObjectURL(sourceUrl);
    article.remove();
  });
  for (let index = reviewedDocuments.length - 1; index >= 0; index -= 1) {
    if (names.has(reviewedDocuments[index].fileName)) reviewedDocuments.splice(index, 1);
  }
  if (activeDocument && !reviewedDocuments.includes(activeDocument)) {
    activeDocument = undefined;
    activeLine = 0;
  }
  // Drop the keyboard/undo context if its article was removed (P12-004).
  if (activeReviewContext && !activeReviewContext.article.isConnected) {
    activeReviewContext = undefined;
  }
  exportControls.hidden = reviewedDocuments.length === 0;
  refreshExportScope();
}

/**
 * Load an image file, apply preparation transforms, and return the prepared image data.
 * Returns null if no preparation is needed or if loading fails.
 */
async function prepareImageFile(file: File): Promise<{ imageData: ImageData; mapping: TransformMapping } | null> {
  // Skip if no preparation is configured
  const hasRotation = currentTransform.rotation !== 0;
  const hasTonal = currentTransform.tonal.brightness !== 0 ||
    currentTransform.tonal.contrast !== 0 ||
    currentTransform.tonal.threshold !== null;
  const hasCrop = currentTransform.crop !== null;
  const hasScale = currentTransform.scale !== 1.0;

  if (!hasRotation && !hasTonal && !hasCrop && !hasScale) {
    return null;
  }

  try {
    // Load the image
    const bitmap = await createImageBitmap(file);
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const ctx = canvas.getContext("2d");
    if (!ctx) return null;

    ctx.drawImage(bitmap, 0, 0);
    const imageData = ctx.getImageData(0, 0, bitmap.width, bitmap.height);
    bitmap.close();

    // Apply transforms
    const { prepared, mapping } = applyTransforms(imageData, currentTransform);
    return { imageData: prepared, mapping };
  } catch (error) {
    console.error("Failed to prepare image:", error);
    return null;
  }
}

/**
 * Convert prepared ImageData to PNG bytes for the OCR worker.
 */
async function imageDataToBytes(imageData: ImageData): Promise<ArrayBuffer> {
  const canvas = new OffscreenCanvas(imageData.width, imageData.height);
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("Failed to create canvas context");

  ctx.putImageData(imageData, 0, 0);
  const blob = await canvas.convertToBlob({ type: "image/png" });
  return blob.arrayBuffer();
}

async function runRecognition(files: readonly File[], mode: RecognitionMode, pdfSources?: Map<string, PdfSourceGeometry>): Promise<RecognitionOutcome> {
  if (!files.length || activeWorker) return "busy";
  const names = new Set(files.map((file) => file.name));
  const affected = mode === "replace-all"
    ? reviewedDocuments
    : reviewedDocuments.filter((documentResult) => names.has(documentResult.fileName));
  if (affected.some((documentResult) => documentResult.lines.some((line) => line.currentText !== line.rawText))
    && !window.confirm("Rerunning OCR will replace edited text in the current results. Continue?")) {
    recognitionStatus.textContent = "Rerun cancelled. Your current edits are still available.";
    return "cancelled";
  }
  cancelled = false;
  const startedAt = performance.now();
  const useNeural = engineSelect.value === "neural";
  // The neural engine runs inside the PaddleOCR.js worker (its own thread);
  // the classical engine runs in the dedicated OCR worker. Only one is
  // active at a time, so `activeWorker` guards both paths.
  let worker: Worker | undefined;
  let neuralEngine: NeuralEngine | undefined;
  if (useNeural) {
    recognitionStatus.textContent = "Preparing the neural engine (fetching and verifying model artifacts on first use)…";
    try {
      neuralEngine = await createNeuralEngine((progress) => {
        recognitionStatus.textContent = progress
          ? `Fetching model artifact ${progress.filename} (${formatBytes(progress.receivedBytes)} of ${formatBytes(progress.totalBytes)})…`
          : "Preparing the neural engine…";
      });
    } catch (error) {
      recognitionStatus.textContent = `Neural engine unavailable: ${error instanceof Error ? error.message : "unknown error"}. The deterministic baseline is still available.`;
      return "cancelled";
    }
    if (cancelled) {
      await neuralEngine?.dispose();
      return "cancelled";
    }
  } else {
    worker = new Worker(new URL("./ocr-worker.ts", import.meta.url), { type: "module" });
    activeWorker = worker;
  }
  if (mode === "replace-all") clearResults();
  else removeResultsNamed(names);
  resultContent.hidden = false;
  resultEmpty.hidden = true;
  runButton.disabled = true;
  clearButton.disabled = true;
  cancelButton.hidden = false;
  let completed = 0;
  const minimumScore = Number(thresholdInput.value);
  try {
    for (const file of files) {
      if (cancelled) break;
      recognitionStatus.textContent = `Recognizing ${completed + 1} of ${files.length}: ${file.name}`;
      try {
        // Apply image preparation if configured
        const prepared = await prepareImageFile(file);
        let bytes: ArrayBuffer;
        let mapping: TransformMapping | null = null;

        if (prepared) {
          bytes = await imageDataToBytes(prepared.imageData);
          mapping = prepared.mapping;
        } else {
          bytes = await file.arrayBuffer();
        }

        if (cancelled) break;
        let result: OcrDocument;
        if (neuralEngine) {
          const blob = new Blob([bytes], { type: "image/png" });
          const lines = await neuralEngine.predict(blob);
          const { width, height } = await imageDimensions(bytes);
          result = mapNeuralDocument(lines, width, height, `neural-${file.name}`);
        } else {
          result = await waitForRecognition(worker!, bytes, minimumScore);
        }

        // Map results back to source coordinates if preparation was applied
        if (mapping) {
          for (const page of result.pages) {
            for (const line of page.lines) {
              const mappedBounds = mapBoundsToSource(line.bounds, mapping);
              line.bounds = mappedBounds;
              for (const glyph of line.glyphs) {
                glyph.bounds = mapBoundsToSource(glyph.bounds, mapping);
              }
            }
          }
        }

        renderDocument(file, result, pdfSources?.get(file.name));
      } catch (error) {
        if (cancelled) break;
        const failure = document.createElement("p");
        failure.className = "recognition-error";
        failure.textContent = `${file.name}: ${error instanceof Error ? error.message : "OCR failed."}`;
        resultContent.append(failure);
      }
      completed += 1;
    }
    const elapsed = ((performance.now() - startedAt) / 1000).toFixed(1);
    const engineLabel = useNeural ? "PP-OCRv6 Small neural engine" : "deterministic template engine";
    recognitionStatus.textContent = cancelled
      ? `Recognition cancelled after ${completed} of ${files.length} file(s) in ${elapsed}s.`
      : `Finished ${completed} of ${files.length} file(s) in ${elapsed}s. The ${engineLabel} is experimental.`;
    if (!cancelled) void runPageDiagnostics();
    return cancelled ? "cancelled" : "completed";
  } finally {
    worker?.terminate();
    activeWorker = undefined;
    await neuralEngine?.dispose();
    cancelButton.hidden = true;
    clearButton.disabled = queue.length === 0;
    runButton.disabled = queue.length === 0;
  }
}

async function recognizeQueue(): Promise<void> {
  await runRecognition(queue.map(({ file }) => file), "replace-all");
}

export async function recognizePdfPage(file: File, pdfSource?: PdfSourceGeometry): Promise<RecognitionOutcome> {
  return runRecognition([file], "replace-matching", pdfSource ? new Map([[file.name, pdfSource]]) : undefined);
}

// Recognizes a batch of rendered PDF pages in one run. Each page keeps its own
// file name so a per-page render failure never discards the other pages.
export async function recognizePdfPages(files: File[], pdfSources?: Map<string, PdfSourceGeometry>): Promise<RecognitionOutcome> {
  return runRecognition(files, "replace-matching", pdfSources);
}

export function initializeLocalQueue(): void {
  element<HTMLButtonElement>("browse-files").addEventListener("click", () => fileInput.click());
  element<HTMLButtonElement>("capture-image").addEventListener("click", () => cameraInput.click());
  dropzone.addEventListener("click", (event) => {
    if (event.target instanceof Element && !event.target.closest("button")) fileInput.click();
  });
  dropzone.addEventListener("keydown", (event) => {
    if (event instanceof KeyboardEvent && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      fileInput.click();
    }
  });
  fileInput.addEventListener("change", () => { void addFiles(fileInput.files); });
  cameraInput.addEventListener("change", () => { void addFiles(cameraInput.files); });
  window.addEventListener("paste", (event) => {
    const images = Array.from(event.clipboardData?.items ?? [])
      .filter((item) => item.kind === "file" && item.type.startsWith("image/"))
      .map((item, index) => {
        const file = item.getAsFile();
        return file ? new File([file], `pasted-image-${index + 1}.${file.type.split("/")[1] || "bin"}`, { type: file.type, lastModified: Date.now() }) : undefined;
      })
      .filter((file): file is File => file !== undefined);
    if (images.length) void addFiles(images);
  });
  for (const name of ["dragenter", "dragover"]) dropzone.addEventListener(name, (event) => {
    event.preventDefault();
    dropzone.classList.add("dragging");
  });
  for (const name of ["dragleave", "drop"]) dropzone.addEventListener(name, (event) => {
    event.preventDefault();
    dropzone.classList.remove("dragging");
  });
  dropzone.addEventListener("drop", (event) => {
    if (event instanceof DragEvent) void addFiles(event.dataTransfer?.files ?? null);
  });
  clearButton.addEventListener("click", () => {
    queue.forEach(releaseFile);
    queue.length = 0;
    renderQueue();
    notify("The preview queue has been cleared.");
  });
  element<HTMLButtonElement>("copy-recognized-text").addEventListener("click", () => {
    const scope = parseExportScope(exportScopeSelect.value);
    if (!hasScopedContent(scope)) {
      notify(emptyScopeMessage(scope));
      return;
    }
    void navigator.clipboard.writeText(textProjection(scope)).then(
      () => notify("Reviewed text copied."),
      () => notify("Clipboard access was denied by the browser."),
    );
  });
  element<HTMLButtonElement>("download-recognized-text").addEventListener("click", () => {
    const scope = parseExportScope(exportScopeSelect.value);
    if (!hasScopedContent(scope)) {
      notify(emptyScopeMessage(scope));
      return;
    }
    downloadFile(exportFilename("txt", scope), textProjection(scope), "text/plain;charset=utf-8");
  });
  element<HTMLButtonElement>("download-recognized-markdown").addEventListener("click", () => {
    const scope = parseExportScope(exportScopeSelect.value);
    if (!hasScopedContent(scope)) {
      notify(emptyScopeMessage(scope));
      return;
    }
    downloadFile(exportFilename("md", scope), markdownProjection(scope), "text/markdown;charset=utf-8");
  });
  element<HTMLButtonElement>("download-recognized-json").addEventListener("click", () => {
    const scope = parseExportScope(exportScopeSelect.value);
    if (!hasScopedContent(scope)) {
      notify(emptyScopeMessage(scope));
      return;
    }
    const output = {
      export_schema: "clearocr.review-export",
      export_version: 1,
      documents: scopedDocuments(scope).map((documentResult) => ({
        file_name: documentResult.fileName,
        ocr_document: documentResult.document,
        reviewed_lines: scopedLines(documentResult, scope).map((line) => ({
          page_index: line.pageIndex,
          line_id: line.lineId,
          raw_text: line.rawText,
          current_text: line.currentText,
          review_state: line.state.toLowerCase().replaceAll(" ", "_"),
        })),
      })),
    };
    downloadFile(exportFilename("json", scope), JSON.stringify(output, null, 2), "application/json;charset=utf-8");
  });
  element<HTMLButtonElement>("download-searchable-pdf").addEventListener("click", () => { void exportSearchablePdf(); });
  // Export profile controls (P12-008).
  exportProfileSave.addEventListener("click", saveActiveExportProfile);
  exportProfileLoad.addEventListener("click", () => exportProfileFile.click());
  exportProfileFile.addEventListener("change", () => {
    const file = exportProfileFile.files?.[0];
    exportProfileFile.value = "";
    if (file) void importExportProfile(file);
  });
  refreshExportProfileSelect();
  // Workflow profile controls (P12-010).
  workflowRun.disabled = true;
  workflowLoad.addEventListener("click", () => workflowFile.click());
  workflowFile.addEventListener("change", () => {
    const file = workflowFile.files?.[0];
    workflowFile.value = "";
    if (file) void importWorkflowProfile(file);
  });
  workflowRun.addEventListener("click", () => { void runWorkflowFromQueue(); });
  // Page manager controls (P12-006).
  pageManagerDuplicate.addEventListener("click", duplicateSelectedPages);
  pageManagerDelete.addEventListener("click", deleteSelectedPages);
  // Page diagnostics suggestions (P12-007): select suggested pages for review;
  // deletion still requires the user to confirm via the Delete button.
  pageManagerSelectSuggestions.addEventListener("click", selectSuggestedPages);
  runButton.addEventListener("click", () => { void recognizeQueue(); });
  cancelButton.addEventListener("click", () => {
    cancelled = true;
    cancelPendingRecognition?.();
    activeWorker?.terminate();
    activeWorker = undefined;
    cancelButton.hidden = true;
    runButton.disabled = queue.length === 0;
    clearButton.disabled = queue.length === 0;
  });
  // Global review keyboard shortcuts (P12-004). Registered once; acts on the
  // active review context. Shortcuts are suppressed while typing in a text
  // field so they never interfere with line editing.
  document.addEventListener("keydown", (event) => {
    if (isTextEditingTarget(event.target)) return;
    const context = activeReviewContext;
    if (!context) return;
    // Undo/redo: Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl+Y.
    if (event.ctrlKey || event.metaKey) {
      const key = event.key.toLowerCase();
      if (key === "z") {
        event.preventDefault();
        if (event.shiftKey) redoReview(context);
        else undoReview(context);
        return;
      }
      if (key === "y" && event.ctrlKey) {
        event.preventDefault();
        redoReview(context);
        return;
      }
      return;
    }
    if (event.altKey) return;
    switch (event.key) {
      case "n": event.preventDefault(); navigateReview(context, 1); break;
      case "p": event.preventDefault(); navigateReview(context, -1); break;
      case "a": event.preventDefault(); actOnActiveLine(context, "accept"); break;
      case "r": event.preventDefault(); actOnActiveLine(context, "reject"); break;
      case "f": event.preventDefault(); actOnActiveLine(context, "flag"); break;
      case "?": event.preventDefault(); toggleHelpDialog(); break;
      default: break;
    }
  });
  window.addEventListener("pagehide", () => {
    cancelled = true;
    cancelPendingRecognition?.();
    activeWorker?.terminate();
    activeWorker = undefined;
    queue.forEach(releaseFile);
    clearResults();
  });
  renderQueue();
}
