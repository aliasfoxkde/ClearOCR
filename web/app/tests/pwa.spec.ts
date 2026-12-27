import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

// The service worker and install prompt are only wired in the production
// build (import.meta.env.PROD). The Playwright preview server serves the
// built output, so these assertions run against the production shell.

const fixture = fileURLToPath(new URL("./fixtures/synthetic-two-page.pdf", import.meta.url));

test("shows the network status pill and reflects online/offline state", async ({ page, context }) => {
  await page.goto("/ClearOCR/app/");
  await expect(page.locator("#network-status-text")).toHaveText("Online");
  await expect(page.locator("#network-status")).not.toHaveClass(/offline/);

  // Simulate going offline; the pill must update without a reload.
  await context.setOffline(true);
  await page.evaluate(() => window.dispatchEvent(new Event("offline")));
  await expect(page.locator("#network-status-text")).toHaveText("Offline");
  await expect(page.locator("#network-status")).toHaveClass(/offline/);

  await context.setOffline(false);
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await expect(page.locator("#network-status-text")).toHaveText("Online");
  await expect(page.locator("#network-status")).not.toHaveClass(/offline/);
});

test("registers the app-shell service worker in the production build", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // The worker script must be served from the app subpath. Resolve relative
  // to the page URL, not the baseURL root.
  const swUrl = new URL("sw.js", page.url());
  const swResponse = await page.request.get(swUrl.toString());
  expect(swResponse.ok()).toBe(true);
  const swBody = await swResponse.text();
  expect(swBody).toContain("clearocr-app-");
  // The registration is asynchronous; wait for it to settle. A first visit
  // has no controller until the worker activates and claims clients, so we
  // assert on the registration object rather than the controller.
  await page.waitForFunction(
    async () => Boolean(await navigator.serviceWorker?.getRegistration?.()),
    undefined,
    { timeout: 15_000 },
  );
});

test("serves a valid web app manifest from the app subpath", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const manifestHref = await page.locator("link[rel='manifest']").getAttribute("href");
  // Resolve the relative manifest href against the page URL (/ClearOCR/app/).
  const manifestUrl = new URL(manifestHref ?? "", page.url());
  const response = await page.request.get(manifestUrl.toString());
  expect(response.ok()).toBe(true);
  const manifest = await response.json();
  expect(manifest.name).toContain("ClearOCR");
  expect(manifest.display).toBe("standalone");
  expect(Array.isArray(manifest.icons)).toBe(true);
  expect(manifest.icons.length).toBeGreaterThan(0);
});

test("keeps the update notice and install row hidden until triggered", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // No update is pending on a fresh load, so the notice stays hidden.
  await expect(page.locator("#update-notice")).toBeHidden();
  // The install row is only revealed after beforeinstallprompt fires.
  await expect(page.locator("#install-app-row")).toBeHidden();
});

// The service worker precaches the app shell at install so a reload works
// without a network connection. This test verifies that precache mechanism:
// the worker must cache index.html and the JS/CSS/WASM bundles under the app
// scope. (A literal offline-reload assertion is not reliable under Playwright:
// context.setOffline()/route.abort() intercept at the browser network layer
// below the service worker, so the worker never gets to serve the cached
// navigation. The precache contents are the testable mechanism.)
test("precaches the app shell so a reload can be served offline", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Wait for the worker to activate and claim the client, then poll the cache
  // until the install-time precache has settled. Polling with retries avoids
  // racing the asynchronous addAll() during install.
  await page.waitForFunction(
    () => Boolean(navigator.serviceWorker?.controller),
    undefined,
    { timeout: 20_000 },
  );
  const cachedUrls = await page.evaluate(async () => {
    for (let attempt = 0; attempt < 50; attempt += 1) {
      const names = await caches.keys();
      const appCache = names.find((name) => name.startsWith("clearocr-app-"));
      if (appCache) {
        const cache = await caches.open(appCache);
        const keys = await cache.keys();
        if (keys.length > 0) return keys.map((request) => request.url);
      }
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    return [];
  });
  expect(cachedUrls.length).toBeGreaterThan(0);
  // The navigation shell and the core bundles must be precached.
  expect(cachedUrls.some((url) => url.endsWith("/index.html"))).toBe(true);
  expect(cachedUrls.some((url) => url.endsWith(".js"))).toBe(true);
  expect(cachedUrls.some((url) => url.endsWith(".css"))).toBe(true);
  // Everything cached must live under the app scope, never a document URL.
  const appBase = new URL("/ClearOCR/app/", page.url()).href;
  for (const url of cachedUrls) {
    expect(url.startsWith(appBase)).toBe(true);
  }
});

// Acceptance gate: user documents are processed locally and must never enter a
// cache. This runs the real local document pipeline (load a PDF, extract its
// text) and then inspects every app cache for document-derived URLs or bytes.
test("never caches user document content during a local workflow", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Wait for the worker to activate; install (and the precache addAll) completes
  // before activation, so the app caches are populated by this point.
  await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller), undefined, { timeout: 20_000 });

  // Exercise the local document pipeline. The PDF is read from disk and rendered
  // in-page; it is never sent through the network.
  await page.locator("#pdf-input").setInputFiles(fixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toContainText("synthetic PDF first page");

  // Inspect every app cache: collect URLs and search response bodies for the
  // document's distinctive text.
  const result = await page.evaluate(async (needle) => {
    const names = await caches.keys();
    const appCaches = names.filter((name) => name.startsWith("clearocr-app-"));
    const urls: string[] = [];
    let bodyContainsNeedle = false;
    for (const name of appCaches) {
      const cache = await caches.open(name);
      for (const request of await cache.keys()) {
        urls.push(request.url);
        const response = await cache.match(request);
        if (!response) continue;
        const body = await response.text();
        if (body.includes(needle)) bodyContainsNeedle = true;
      }
    }
    return { urls, bodyContainsNeedle };
  }, "synthetic PDF first page");

  // No document-derived URL may be cached: blob:/data: URLs and the document
  // filename must never appear, and every entry must stay under the app scope.
  const appBase = new URL("/ClearOCR/app/", page.url()).href;
  for (const url of result.urls) {
    expect(url.startsWith("blob:") || url.startsWith("data:")).toBe(false);
    expect(url).not.toContain("synthetic-two-page");
    expect(url.startsWith(appBase)).toBe(true);
  }
  // The document's text must not appear in any cached response body.
  expect(result.bodyContainsNeedle).toBe(false);
});

// Acceptance gate: when the app shell updates, the previous build's cache (and
// any stale WASM/bundle it held) must be removed on activation so the page never
// serves a mixed old/new shell. This forces a fresh install+activate cycle by
// unregistering and reloading, then asserts the stale cache is gone.
test("removes stale app caches on worker activation", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller), undefined, { timeout: 20_000 });

  // Simulate a cache left behind by a previous build.
  await page.evaluate(async () => {
    const stale = await caches.open("clearocr-app-stalebuild000");
    await stale.put(new URL("assets/stale-asset.js", location.href).href, new Response("// stale"));
  });
  const before = await page.evaluate(async () => caches.keys());
  expect(before).toContain("clearocr-app-stalebuild000");

  // Force a fresh worker install+activate cycle.
  await page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    if (registration) await registration.unregister();
  });
  await page.reload();
  await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller), undefined, { timeout: 20_000 });

  // The activate handler must have deleted the stale cache; only the current
  // build's cache remains.
  const after = await page.evaluate(async () => caches.keys());
  expect(after).not.toContain("clearocr-app-stalebuild000");
  expect(after.some((name) => name.startsWith("clearocr-app-"))).toBe(true);
});
