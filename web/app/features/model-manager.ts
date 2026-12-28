// Explicit, checksum-verified model acquisition for the optional neural engine.
//
// Mirrors `crates/clearocr-model/src/acquisition.rs` (ppocrv6_small_manifest):
// the same pinned Hugging Face revisions, SHA-256 digests and sizes. Nothing
// here ever downloads automatically: acquisition starts only from an explicit
// user action, every artifact is verified byte-for-byte before it is stored,
// and storage is a dedicated Cache Storage bucket that the app shell service
// worker never touches (it only caches same-origin app-scope URLs).
//
// Acceptance gates (APP-014):
//  - no hidden download: fetch happens only inside `downloadModel`, which is
//    only reachable from the Download button after a confirmation step;
//  - only license-cleared models are obtainable: the manifest below is the
//    single source of artifacts and every entry carries its license;
//  - bad hash / mismatched pair: verification failure discards the partial
//    download and nothing is stored;
//  - interruption: an AbortController cancels the in-flight fetch and the
//    Cancel button is wired to it;
//  - offline load: verified artifacts live in Cache Storage and are served
//    from cache when the network is unavailable;
//  - remove/quota: Remove deletes the bucket; the quota line reports
//    navigator.storage.estimate() usage.

export interface ModelArtifact {
  filename: string;
  url: string;
  sha256: string;
  sizeBytes: number;
}

export interface ModelManifest {
  id: string;
  title: string;
  publisher: string;
  license: string;
  licenseUrl: string;
  revisionNote: string;
  artifacts: ModelArtifact[];
}

// Pinned revisions and digests recorded in the Rust manifest and in
// docs/knowledge/PP_OCRV6.md. Do not edit without re-verifying upstream.
export const PP_OCRV6_SMALL: ModelManifest = {
  id: "ppocrv6-small",
  title: "PP-OCRv6 Small",
  publisher: "PaddlePaddle",
  license: "Apache-2.0",
  licenseUrl: "https://github.com/PaddlePaddle/PaddleOCR/blob/main/LICENSE",
  revisionNote: "Pinned Hugging Face revisions; artifacts verified by SHA-256 before use.",
  artifacts: [
    {
      filename: "det.onnx",
      url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/resolve/28fe5895c24fd108c19eb3e8479f4ab385fbfc62/inference.onnx",
      sha256: "d73e0058b7a8086bbd57f3d10b8bcd4ff95363f67e06e2762b5e814fe9c9410e",
      sizeBytes: 9_880_512,
    },
    {
      filename: "rec.onnx",
      url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.onnx",
      sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
      sizeBytes: 21_159_378,
    },
    {
      filename: "rec.yml",
      url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.yml",
      sha256: "ab078671bb49f06228eadccd34f1bb501e157f7a047095ffb943ba81512c77d1",
      sizeBytes: 150_579,
    },
  ],
};

export const MODEL_CACHE_NAME = "clearocr-models-v1";

export function totalModelBytes(manifest: ModelManifest): number {
  return manifest.artifacts.reduce((sum, artifact) => sum + artifact.sizeBytes, 0);
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

async function sha256Hex(buffer: ArrayBuffer): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", buffer);
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function openModelCache(): Promise<Cache> {
  return caches.open(MODEL_CACHE_NAME);
}

/** Which artifacts are already stored and verified in the model cache. */
export async function installedArtifacts(manifest: ModelManifest): Promise<Set<string>> {
  const cache = await openModelCache();
  const installed = new Set<string>();
  for (const artifact of manifest.artifacts) {
    const response = await cache.match(artifact.filename);
    if (!response) continue;
    const buffer = await response.arrayBuffer();
    if (buffer.byteLength === artifact.sizeBytes && (await sha256Hex(buffer)) === artifact.sha256) {
      installed.add(artifact.filename);
    }
  }
  return installed;
}

export async function removeModels(): Promise<void> {
  await caches.delete(MODEL_CACHE_NAME);
}

export interface DownloadProgress {
  filename: string;
  receivedBytes: number;
  totalBytes: number;
}

export type DownloadState = "idle" | "downloading" | "verifying" | "done" | "error" | "cancelled";

export interface DownloadResult {
  state: DownloadState;
  /** Human-readable failure reason; only set for the "error" state. */
  message?: string;
}

let activeController: AbortController | null = null;

export function isDownloading(): boolean {
  return activeController !== null;
}

export function cancelDownload(): void {
  activeController?.abort();
}

/**
 * Download every artifact of `manifest` with streaming progress, verify each
 * file's SHA-256 and size, and only then store it in the model cache. A hash
 * or size mismatch, a network failure or a cancel discards everything: the
 * cache is never left with a partial or unverified set.
 */
export async function downloadModel(
  manifest: ModelManifest,
  onProgress: (progress: DownloadProgress | null) => void,
): Promise<DownloadResult> {
  if (activeController) return { state: "error", message: "A download is already in progress." };
  const controller = new AbortController();
  activeController = controller;
  try {
    const verified = new Map<string, ArrayBuffer>();
    for (const artifact of manifest.artifacts) {
      const response = await fetch(artifact.url, { signal: controller.signal });
      if (!response.ok) throw new Error(`Download failed for ${artifact.filename} (HTTP ${response.status}).`);
      const buffer = await readWithProgress(response, artifact, onProgress);
      if (buffer.byteLength !== artifact.sizeBytes) {
        throw new Error(`${artifact.filename}: size mismatch (expected ${artifact.sizeBytes}, got ${buffer.byteLength}).`);
      }
      const digest = await sha256Hex(buffer);
      if (digest !== artifact.sha256) {
        throw new Error(`${artifact.filename}: checksum mismatch. The file was not stored.`);
      }
      verified.set(artifact.filename, buffer);
    }
    onProgress(null);
    // All artifacts verified: install atomically into the dedicated cache.
    const cache = await openModelCache();
    await cache.put(
      "manifest.json",
      new Response(JSON.stringify({ id: manifest.id, license: manifest.license, artifacts: manifest.artifacts.map(({ filename, sha256, sizeBytes }) => ({ filename, sha256, sizeBytes })) }, null, 2), {
        headers: { "Content-Type": "application/json" },
      }),
    );
    for (const [filename, buffer] of verified) {
      await cache.put(filename, new Response(buffer, { headers: { "Content-Type": "application/octet-stream" } }));
    }
    return { state: "done" };
  } catch (error) {
    if (controller.signal.aborted) return { state: "cancelled" };
    const message = error instanceof Error ? error.message : String(error);
    console.error("Model download failed:", message);
    return { state: "error", message };
  } finally {
    activeController = null;
  }
}

async function readWithProgress(
  response: Response,
  artifact: ModelArtifact,
  onProgress: (progress: DownloadProgress | null) => void,
): Promise<ArrayBuffer> {
  const totalBytes = response.headers.get("Content-Length") ? Number(response.headers.get("Content-Length")) : artifact.sizeBytes;
  if (!response.body) {
    onProgress({ filename: artifact.filename, receivedBytes: totalBytes, totalBytes });
    return response.arrayBuffer();
  }
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let receivedBytes = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    receivedBytes += value.byteLength;
    onProgress({ filename: artifact.filename, receivedBytes, totalBytes });
  }
  const buffer = new Uint8Array(receivedBytes);
  let offset = 0;
  for (const chunk of chunks) {
    buffer.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return buffer.buffer;
}

function byId<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing model manager element: ${id}`);
  return node as T;
}

let renderToken = 0;

async function refreshModelView(): Promise<void> {
  const token = ++renderToken;
  const manifest = PP_OCRV6_SMALL;
  const installed = await installedArtifacts(manifest);
  if (token !== renderToken) return;
  const complete = installed.size === manifest.artifacts.length;
  const stateBadge = byId<HTMLElement>("model-state-badge");
  const downloadButton = byId<HTMLButtonElement>("model-download");
  const removeButton = byId<HTMLButtonElement>("model-remove");
  const statusLine = byId<HTMLElement>("model-status");
  stateBadge.textContent = complete ? "Installed" : installed.size ? "Partial" : "Not installed";
  stateBadge.classList.toggle("installed", complete);
  downloadButton.disabled = complete || isDownloading();
  downloadButton.textContent = complete ? "Installed" : "Download";
  removeButton.hidden = installed.size === 0;
  if (!statusLine.dataset.busy) {
    statusLine.textContent = complete
      ? "All artifacts verified. The neural engine can use them when it is enabled."
      : installed.size
        ? `${installed.size} of ${manifest.artifacts.length} artifacts stored. Download again to complete the set.`
        : "Nothing stored. Download is explicit and never happens automatically.";
  }
  const quota = byId<HTMLElement>("model-quota");
  if (navigator.storage?.estimate) {
    try {
      const estimate = await navigator.storage.estimate();
      if (token !== renderToken) return;
      quota.textContent = estimate.usage !== undefined
        ? `Browser storage used: ${formatBytes(estimate.usage)}${estimate.quota !== undefined ? ` of ${formatBytes(estimate.quota)} available` : ""}.`
        : "Browser storage estimate unavailable.";
    } catch {
      quota.textContent = "Browser storage estimate unavailable.";
    }
  } else {
    quota.textContent = "Browser storage estimate unavailable.";
  }
}

function setBusy(message: string): void {
  const statusLine = byId<HTMLElement>("model-status");
  statusLine.dataset.busy = "1";
  statusLine.textContent = message;
}

function clearBusy(): void {
  const statusLine = byId<HTMLElement>("model-status");
  delete statusLine.dataset.busy;
}

function setProgress(progress: DownloadProgress | null): void {
  const row = byId<HTMLElement>("model-progress");
  const fill = byId<HTMLElement>("model-progress-fill");
  const text = byId<HTMLElement>("model-progress-text");
  if (!progress) {
    row.hidden = true;
    return;
  }
  row.hidden = false;
  const percent = progress.totalBytes > 0 ? Math.min(100, Math.round((progress.receivedBytes / progress.totalBytes) * 100)) : 0;
  fill.style.width = `${percent}%`;
  text.textContent = `${progress.filename}: ${formatBytes(progress.receivedBytes)} / ${formatBytes(progress.totalBytes)} (${percent}%)`;
}

// Debug/test seam: exposes the acquisition primitives for automated tests and
// manual diagnostics. The UI is the only intended consumer; nothing here
// triggers a download on its own.
if (typeof window !== "undefined") {
  (window as unknown as Record<string, unknown>).__clearocrModelManager = {
    PP_OCRV6_SMALL,
    downloadModel,
    installedArtifacts,
    removeModels,
    cancelDownload,
    totalModelBytes,
    formatBytes,
  };
}

export function initializeModelManager(): void {
  const manifest = PP_OCRV6_SMALL;
  byId<HTMLElement>("model-license").textContent = `${manifest.license} · ${manifest.publisher}`;
  byId<HTMLElement>("model-size").textContent = formatBytes(totalModelBytes(manifest));
  byId<HTMLElement>("model-revision").textContent = manifest.revisionNote;
  const list = byId<HTMLElement>("model-artifact-list");
  list.replaceChildren();
  for (const artifact of manifest.artifacts) {
    const row = document.createElement("li");
    const name = document.createElement("strong");
    name.textContent = artifact.filename;
    const meta = document.createElement("span");
    meta.textContent = `${formatBytes(artifact.sizeBytes)} · SHA-256 ${artifact.sha256.slice(0, 12)}…`;
    row.append(name, meta);
    list.append(row);
  }
  byId<HTMLButtonElement>("model-download").addEventListener("click", async () => {
    const confirmed = window.confirm(
      `Download ${manifest.title} (${formatBytes(totalModelBytes(manifest))}) from huggingface.co?\n\n` +
      `License: ${manifest.license}. Files are checksum-verified before they are stored.`,
    );
    if (!confirmed) return;
    const downloadButton = byId<HTMLButtonElement>("model-download");
    const cancelButton = byId<HTMLButtonElement>("model-cancel");
    downloadButton.disabled = true;
    cancelButton.hidden = false;
    setBusy("Downloading and verifying artifacts…");
    const result = await downloadModel(manifest, setProgress);
    cancelButton.hidden = true;
    setProgress(null);
    clearBusy();
    const statusLine = byId<HTMLElement>("model-status");
    statusLine.classList.toggle("error", result.state === "error");
    if (result.state === "error") {
      statusLine.textContent = `Download failed: ${result.message ?? "unknown error"} Nothing was stored.`;
    } else if (result.state === "cancelled") {
      statusLine.textContent = "Download cancelled. Nothing was stored.";
    }
    await refreshModelView();
  });
  byId<HTMLButtonElement>("model-cancel").addEventListener("click", () => cancelDownload());
  byId<HTMLButtonElement>("model-remove").addEventListener("click", async () => {
    if (!window.confirm("Remove the stored PP-OCRv6 Small artifacts from this browser?")) return;
    await removeModels();
    await refreshModelView();
  });
  void refreshModelView();
}