import { expect, test } from "@playwright/test";

// The acquisition primitives are exercised through the documented debug seam
// (`window.__clearocrModelManager`) with a synthetic manifest whose digests are
// computed in-test, so no real model bytes are downloaded. The UI-level tests
// drive the real Models view.

interface Artifact {
  filename: string;
  url: string;
  sha256: string;
  sizeBytes: number;
}

interface ModelManagerSeam {
  PP_OCRV6_SMALL: { artifacts: Artifact[] };
  downloadModel: (manifest: { artifacts: Artifact[] }, onProgress: (progress: unknown) => void) => Promise<{ state: string; message?: string }>;
  ensureModelsCached: (manifest: { artifacts: Artifact[] }, onProgress: (progress: unknown) => void) => Promise<{ state: string; message?: string }>;
  installedArtifacts: (manifest: { artifacts: Artifact[] }) => Promise<Set<string>>;
  removeModels: () => Promise<void>;
  cancelDownload: () => void;
}

async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", bytes as unknown as ArrayBuffer);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, "0")).join("");
}

interface SyntheticManifest {
  manifest: { artifacts: Artifact[] };
  artifact: Artifact;
}

async function syntheticManifest(content: string, url: string): Promise<SyntheticManifest> {
  const bytes = new TextEncoder().encode(content);
  const sha256 = await sha256Hex(bytes);
  const artifact: Artifact = { filename: "test.onnx", url, sha256, sizeBytes: bytes.byteLength };
  const manifest = {
    id: "synthetic-test",
    title: "Synthetic test model",
    publisher: "ClearOCR tests",
    license: "Apache-2.0",
    licenseUrl: "https://example.invalid/license",
    revisionNote: "Synthetic manifest for automated tests.",
    artifacts: [artifact],
  };
  return { manifest, artifact };
}

async function gotoModels(page: import("@playwright/test").Page): Promise<void> {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Models" }).first().click();
}

test("shows the pinned manifest and fetches on first use without confirmation", async ({ page }) => {
  let downloadRequests = 0;
  await page.route("https://huggingface.co/**", (route) => {
    downloadRequests += 1;
    return route.abort();
  });
  await gotoModels(page);
  await expect(page.locator("#model-card-ppocrv6")).toBeVisible();
  await expect(page.locator("#model-license")).toHaveText("Apache-2.0 · PaddlePaddle");
  await expect(page.locator("#model-size")).toHaveText("29.7 MB");
  await expect(page.locator("#model-state-badge")).toHaveText("Not installed");
  await expect(page.locator("#model-artifact-list li")).toHaveCount(4);
  await expect(page.locator("#model-artifact-list")).toContainText("det.onnx");
  await expect(page.locator("#model-artifact-list")).toContainText("det.yml");
  await expect(page.locator("#model-artifact-list")).toContainText("rec.onnx");
  await expect(page.locator("#model-artifact-list")).toContainText("rec.yml");
  // First use fetches automatically: no confirmation dialog, a request is made.
  let dialogSeen = false;
  page.on("dialog", (dialog) => {
    dialogSeen = true;
    return dialog.dismiss();
  });
  await page.locator("#model-download").click();
  await expect(page.locator("#model-status")).toContainText("Fetch failed", { timeout: 15_000 });
  expect(dialogSeen).toBe(false);
  expect(downloadRequests).toBeGreaterThan(0);
});

test("rejects a checksum mismatch and stores nothing", async ({ page }) => {
  await gotoModels(page);
  const content = "synthetic model bytes";
  const { manifest } = await syntheticManifest(content, "https://models.invalid/test.onnx");
  // Same length, different bytes: the size check passes and the digest check fails.
  const wrongContent = "x".repeat(content.length);
  await page.route("https://models.invalid/**", (route) =>
    route.fulfill({ status: 200, contentType: "application/octet-stream", body: wrongContent }),
  );
  const result = await page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.downloadModel(manifest, () => {});
  }, { manifest });
  expect(result.state).toBe("error");
  expect(result.message).toContain("checksum mismatch");
  const installed = await page.evaluate(async () => {
    const cache = await caches.open("clearocr-models-v1");
    const keys = await cache.keys();
    return keys.map((request) => request.url);
  });
  expect(installed).toEqual([]);
});

test("rejects a size mismatch before hashing", async ({ page }) => {
  await gotoModels(page);
  const { manifest } = await syntheticManifest("exact-size-content", "https://models.invalid/test.onnx");
  // Correct digest would require matching bytes; serve fewer bytes with the
  // right digest recorded for a different payload.
  const wrongSizeManifest = {
    ...manifest,
    artifacts: [{ ...manifest.artifacts[0], sizeBytes: 999 }],
  };
  await page.route("https://models.invalid/**", (route) =>
    route.fulfill({ status: 200, contentType: "application/octet-stream", body: "exact-size-content" }),
  );
  const result = await page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.downloadModel(manifest, () => {});
  }, { manifest: wrongSizeManifest });
  expect(result.state).toBe("error");
  expect(result.message).toContain("size mismatch");
});

test("stores verified artifacts, serves them offline, and removes them", async ({ page, context }) => {
  await gotoModels(page);
  const content = "verified synthetic model payload";
  const { manifest } = await syntheticManifest(content, "https://models.invalid/test.onnx");
  await page.route("https://models.invalid/**", (route) =>
    route.fulfill({ status: 200, contentType: "application/octet-stream", body: content }),
  );
  const result = await page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.downloadModel(manifest, () => {});
  }, { manifest });
  expect(result.state).toBe("done");

  // Offline load: the stored artifact is served from Cache Storage without network.
  await context.setOffline(true);
  const offline = await page.evaluate(async () => {
    const cache = await caches.open("clearocr-models-v1");
    const response = await cache.match("test.onnx");
    if (!response) return { found: false };
    const text = await response.text();
    const manifestRecord = await (await cache.match("manifest.json"))?.json();
    return { found: true, text, manifestRecord };
  });
  expect(offline.found).toBe(true);
  expect(offline.text).toBe(content);
  expect(offline.manifestRecord.id).toBe("synthetic-test");
  await context.setOffline(false);

  // Remove deletes the whole bucket.
  const removed = await page.evaluate(async () => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    await manager.removeModels();
    const cache = await caches.open("clearocr-models-v1");
    const keys = await cache.keys();
    return keys.length;
  });
  expect(removed).toBe(0);
});

test("ensureModelsCached fetches once and reuses the cache without network", async ({ page, context }) => {
  await gotoModels(page);
  const content = "cached synthetic payload";
  const { manifest } = await syntheticManifest(content, "https://models.invalid/test.onnx");
  let requests = 0;
  await page.route("https://models.invalid/**", (route) => {
    requests += 1;
    return route.fulfill({ status: 200, contentType: "application/octet-stream", body: content });
  });
  const first = await page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.ensureModelsCached(manifest, () => {});
  }, { manifest });
  expect(first.state).toBe("done");
  expect(requests).toBe(1);
  // Later session: offline, the cached copy is reused without re-downloading.
  await context.setOffline(true);
  const second = await page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.ensureModelsCached(manifest, () => {});
  }, { manifest });
  expect(second.state).toBe("done");
  expect(requests).toBe(1);
  await context.setOffline(false);
});

test("cancels an in-flight download and stores nothing", async ({ page }) => {
  await gotoModels(page);
  const { manifest } = await syntheticManifest("cancel-me", "https://models.invalid/test.onnx");
  // The response is held until the test releases it, so the download stays
  // in flight until cancelled.
  let releaseRoute: () => void = () => {};
  const gate = new Promise<void>((resolve) => { releaseRoute = resolve; });
  await page.route("https://models.invalid/**", async (route) => {
    await gate;
    try {
      await route.fulfill({ status: 200, body: "cancel-me" });
    } catch {
      // The request was already aborted by the cancel.
    }
  });
  const resultPromise = page.evaluate(async ({ manifest }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    return manager.downloadModel(manifest, () => {});
  }, { manifest });
  await page.waitForTimeout(200);
  await page.evaluate(() => {
    (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager.cancelDownload();
  });
  const result = await resultPromise;
  expect(result.state).toBe("cancelled");
  releaseRoute();
  const stored = await page.evaluate(async () => {
    const cache = await caches.open("clearocr-models-v1");
    return (await cache.keys()).length;
  });
  expect(stored).toBe(0);
});

test("UI first-use flow installs, reports Installed, and Remove clears it", async ({ page }) => {
  await gotoModels(page);
  // Replace the pinned manifest with a synthetic one so the UI flow can be
  // exercised without real network traffic.
  const content = "ui-flow synthetic payload";
  const bytes = new TextEncoder().encode(content);
  const sha256 = await sha256Hex(bytes);
  await page.route("https://models.invalid/**", (route) =>
    route.fulfill({ status: 200, contentType: "application/octet-stream", body: content }),
  );
  await page.evaluate(async ({ sha256, size }) => {
    const manager = (window as unknown as Record<string, ModelManagerSeam>).__clearocrModelManager;
    manager.PP_OCRV6_SMALL.artifacts = [{ filename: "test.onnx", url: "https://models.invalid/test.onnx", sha256, sizeBytes: size }];
    // Re-render the view with the synthetic manifest.
    document.getElementById("model-artifact-list")!.replaceChildren();
    const li = document.createElement("li");
    const strong = document.createElement("strong");
    strong.textContent = "test.onnx";
    li.append(strong);
    document.getElementById("model-artifact-list")!.append(li);
  }, { sha256, size: bytes.byteLength });
  // No confirmation dialog: the first use fetches automatically.
  await page.locator("#model-download").click();
  await expect(page.locator("#model-state-badge")).toHaveText("Installed", { timeout: 15_000 });
  await expect(page.locator("#model-download")).toBeDisabled();
  await expect(page.locator("#model-remove")).toBeVisible();
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#model-remove").click();
  await expect(page.locator("#model-state-badge")).toHaveText("Not installed");
  await expect(page.locator("#model-remove")).toBeHidden();
});