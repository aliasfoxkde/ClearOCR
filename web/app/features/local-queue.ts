import { element } from "../shell";

type QueuedFile = { file: File; url: string };

const maxBytes = 12 * 1024 * 1024;
const maxFiles = 20;
const supportedExtensions = new Set(["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"]);
const queue: QueuedFile[] = [];
let toastTimer = 0;

const fileInput = element<HTMLInputElement>("file-input");
const dropzone = element<HTMLElement>("dropzone");
const fileList = element<HTMLUListElement>("file-list");
const emptyState = element<HTMLLIElement>("empty-file-state");
const queueCount = element<HTMLElement>("queue-count");
const queueSize = element<HTMLElement>("queue-size");
const clearButton = element<HTMLButtonElement>("clear-files");
const runButton = element<HTMLButtonElement>("recognize-button");
const toast = element<HTMLDivElement>("toast");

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
  status.textContent = "LOCAL";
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
  row.append(thumbnail, info, status, remove);
  return row;
}

function renderQueue(): void {
  fileList.replaceChildren();
  if (queue.length === 0) fileList.append(emptyState);
  else queue.forEach((item, index) => fileList.append(makeRow(item, index)));
  queueCount.textContent = String(queue.length);
  const totalBytes = queue.reduce((sum, item) => sum + item.file.size, 0);
  queueSize.textContent = queue.length ? `${formatBytes(totalBytes)} total` : "No files selected";
  clearButton.disabled = queue.length === 0;
  runButton.disabled = queue.length === 0;
}

function addFiles(files: FileList | readonly File[] | null): void {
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
    if (queue.some(({ file: existing }) => existing.name === file.name && existing.size === file.size && existing.lastModified === file.lastModified)) continue;
    queue.push({ file, url: URL.createObjectURL(file) });
    added += 1;
  }
  renderQueue();
  if (added) notify(`${added} file${added === 1 ? "" : "s"} added. Contents remain in this browser preview.`);
  fileInput.value = "";
}

export function initializeLocalQueue(): void {
  element<HTMLButtonElement>("browse-files").addEventListener("click", () => fileInput.click());
  dropzone.addEventListener("click", (event) => {
    if (event.target instanceof Element && !event.target.closest("button")) fileInput.click();
  });
  dropzone.addEventListener("keydown", (event) => {
    if (event instanceof KeyboardEvent && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      fileInput.click();
    }
  });
  fileInput.addEventListener("change", () => addFiles(fileInput.files));
  for (const name of ["dragenter", "dragover"]) dropzone.addEventListener(name, (event) => {
    event.preventDefault();
    dropzone.classList.add("dragging");
  });
  for (const name of ["dragleave", "drop"]) dropzone.addEventListener(name, (event) => {
    event.preventDefault();
    dropzone.classList.remove("dragging");
  });
  dropzone.addEventListener("drop", (event) => {
    if (event instanceof DragEvent) addFiles(event.dataTransfer?.files ?? null);
  });
  clearButton.addEventListener("click", () => {
    queue.forEach(releaseFile);
    queue.length = 0;
    renderQueue();
    notify("The preview queue has been cleared.");
  });
  runButton.addEventListener("click", () => notify("OCR is not connected in this interface preview. No recognition was run and no files were uploaded."));
  window.addEventListener("pagehide", () => queue.forEach(releaseFile));
  renderQueue();
}
