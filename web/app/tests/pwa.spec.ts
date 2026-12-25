import { expect, test } from "@playwright/test";

test("serves the app shell and local OCR assets offline without caching document URLs", async ({ page, context }) => {
  await page.goto("/ClearOCR/app/");
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
    await new Promise<void>((resolve) => {
      if (navigator.serviceWorker.controller) resolve();
      else navigator.serviceWorker.addEventListener("controllerchange", () => resolve(), { once: true });
    });
  });
  await expect(page.locator("#pwa-network-status")).toHaveText("Online");
  const cachedUrls = await page.evaluate(async () => {
    const cacheNames = await caches.keys();
    const appCache = cacheNames.find((name) => name.startsWith("clearocr-app-"));
    if (!appCache) throw new Error("ClearOCR app cache was not installed.");
    const cache = await caches.open(appCache);
    return (await cache.keys()).map((request) => new URL(request.url).pathname);
  });
  expect(cachedUrls).toContain("/ClearOCR/app/");
  expect(cachedUrls).toContain("/ClearOCR/app/manifest.webmanifest");
  expect(cachedUrls).toContain("/ClearOCR/app/icon.svg");
  expect(cachedUrls.some((url) => url.endsWith(".wasm"))).toBe(true);
  expect(cachedUrls.every((url) => url === "/ClearOCR/app/" || url === "/ClearOCR/app/manifest.webmanifest" || url === "/ClearOCR/app/icon.svg" || url.startsWith("/ClearOCR/app/assets/"))).toBe(true);

  await context.setOffline(true);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Ready when you are." })).toBeVisible();
});
