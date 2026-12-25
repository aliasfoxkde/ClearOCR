import { resolve, sep } from "node:path";
import { createHash } from "node:crypto";
import { cpSync, copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { defineConfig } from "vite";

const pdfjsAssets = ["cmaps", "standard_fonts", "wasm"];

function copyPdfjsAssets() {
  return {
    name: "clearocr-copy-pdfjs-assets",
    writeBundle() {
      const packageRoot = resolve(import.meta.dirname, "node_modules/pdfjs-dist");
      const outputRoot = resolve(import.meta.dirname, "site/app/assets/pdfjs");
      const siteAssets = resolve(import.meta.dirname, "site/assets");
      mkdirSync(outputRoot, { recursive: true });
      mkdirSync(siteAssets, { recursive: true });
      copyFileSync(resolve(import.meta.dirname, "web/shared/site-chrome.js"), resolve(siteAssets, "site-chrome.js"));
      copyFileSync(resolve(import.meta.dirname, "web/app/manifest.webmanifest"), resolve(import.meta.dirname, "site/app/manifest.webmanifest"));
      copyFileSync(resolve(import.meta.dirname, "web/app/favicon.svg"), resolve(import.meta.dirname, "site/app/icon.svg"));
      copyFileSync(resolve(packageRoot, "LICENSE"), resolve(outputRoot, "LICENSE"));
      for (const asset of pdfjsAssets) {
        cpSync(resolve(packageRoot, asset), resolve(outputRoot, asset), { recursive: true });
      }
      normalizeLicenseWhitespace(outputRoot);
      writeServiceWorker(resolve(import.meta.dirname, "site/app"));
    },
  };
}

function writeServiceWorker(outputRoot: string): void {
  const assetRoot = resolve(outputRoot, "assets");
  const paths: string[] = [];
  const visit = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = resolve(directory, entry.name);
      if (entry.isDirectory()) visit(path);
      else if (entry.isFile() && !entry.name.endsWith(".map") && entry.name !== "LICENSE") paths.push(path);
    }
  };
  visit(assetRoot);
  paths.sort();
  const offlineAssets = [resolve(outputRoot, "manifest.webmanifest"), resolve(outputRoot, "icon.svg")];
  const digest = createHash("sha256");
  for (const path of [...paths, ...offlineAssets]) {
    digest.update(path.slice(assetRoot.length));
    digest.update(readFileSync(path));
  }
  const version = digest.digest("hex").slice(0, 16);
  const urls = ["/ClearOCR/app/", "/ClearOCR/app/manifest.webmanifest", "/ClearOCR/app/icon.svg", ...paths.map((path) => `/ClearOCR/app/assets/${path.slice(assetRoot.length + 1).split(sep).join("/")}`)];
  const source = `const CACHE_NAME = "clearocr-app-${version}";\nconst APP_ROOT = "/ClearOCR/app/";\nconst PRECACHE = ${JSON.stringify(urls)};\nself.addEventListener("install", (event) => { event.waitUntil(caches.open(CACHE_NAME).then((cache) => cache.addAll(PRECACHE))); });\nself.addEventListener("activate", (event) => { event.waitUntil(caches.keys().then((keys) => Promise.all(keys.filter((key) => key.startsWith("clearocr-app-") && key !== CACHE_NAME).map((key) => caches.delete(key)))).then(() => self.clients.claim())); });\nself.addEventListener("message", (event) => { if (event.data?.type === "SKIP_WAITING") self.skipWaiting(); });\nself.addEventListener("fetch", (event) => { const request = event.request; if (request.method !== "GET") return; const url = new URL(request.url); if (url.origin !== self.location.origin || !url.pathname.startsWith(APP_ROOT)) return; if (request.mode === "navigate") { event.respondWith(caches.open(CACHE_NAME).then((cache) => cache.match(APP_ROOT).then((cached) => cached || fetch(request)))); return; } if (!url.pathname.startsWith(APP_ROOT + "assets/")) return; event.respondWith(caches.open(CACHE_NAME).then(async (cache) => { const cached = await cache.match(request); if (cached) return cached; return fetch(request); })); });\n`;
  writeFileSync(resolve(outputRoot, "service-worker.js"), source);
}

function normalizeLicenseWhitespace(directory: string): void {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = resolve(directory, entry.name);
    if (entry.isDirectory()) normalizeLicenseWhitespace(path);
    else if (entry.isFile() && entry.name.startsWith("LICENSE")) {
      const text = readFileSync(path, "utf8");
      writeFileSync(path, text.replace(/[ \t]+$/gm, ""));
    }
  }
}

export default defineConfig({
  root: resolve(import.meta.dirname, "web/app"),
  base: "/ClearOCR/app/",
  build: {
    outDir: resolve(import.meta.dirname, "site/app"),
    emptyOutDir: true,
    sourcemap: true,
    target: "es2022",
  },
  plugins: [copyPdfjsAssets()],
});
