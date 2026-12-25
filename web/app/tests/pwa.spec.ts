import { expect, test } from "@playwright/test";

// The service worker and install prompt are only wired in the production
// build (import.meta.env.PROD). The Playwright preview server serves the
// built output, so these assertions run against the production shell.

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
