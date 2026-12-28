import assert from "node:assert/strict";
import { access, readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";

const outputDirectory = resolve("site/app");
const html = await readFile(resolve(outputDirectory, "index.html"), "utf8");
const entries = await readdir(outputDirectory, { withFileTypes: true });
const assets = entries.find((entry) => entry.isDirectory() && entry.name === "assets");
assert.ok(assets, "Vite should emit an asset directory");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.js/, "HTML must point to an app-subpath JavaScript bundle");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.css/, "HTML must point to an app-subpath stylesheet");
assert.doesNotMatch(html, /https?:\/\/(?:cdn\.|unpkg\.com|jsdelivr\.net)/i, "The app shell must not depend on a CDN");
const pdfjsAssets = [
  "assets/pdfjs/LICENSE",
  "assets/pdfjs/cmaps/LICENSE",
  "assets/pdfjs/standard_fonts/LICENSE_FOXIT",
  "assets/pdfjs/standard_fonts/LICENSE_LIBERATION",
  "assets/pdfjs/wasm/LICENSE_PDFJS_OPENJPEG",
  "assets/pdfjs/wasm/openjpeg.wasm",
];
for (const asset of pdfjsAssets) await access(resolve(outputDirectory, asset));
const assetNames = new Set((await readdir(resolve(outputDirectory, "assets"))).map((entry) => entry));
assert.ok([...assetNames].some((name) => /^pdf\.worker\.min-.*\.mjs$/.test(name)), "PDF.js parser worker must be self-hosted");
assert.ok([...assetNames].some((name) => /^pdf\.renderer\.min-.*\.mjs$/.test(name)), "PDF.js renderer worker must be self-hosted");
assert.ok([...assetNames].some((name) => /^ocr-worker-.*\.js$/.test(name)), "OCR must run in a self-hosted worker");
assert.ok([...assetNames].some((name) => /^clearocr_wasm_bg-.*\.wasm$/.test(name)), "The shared Rust OCR service must be bundled as WASM");

// PWA shell: manifest, service worker and the build-time substitutions.
assert.match(html, /href="\/ClearOCR\/app\/manifest\.webmanifest"/, "HTML must link the app manifest at the app subpath");
const manifest = JSON.parse(await readFile(resolve(outputDirectory, "manifest.webmanifest"), "utf8"));
assert.equal(manifest.name, "ClearOCR Workspace");
assert.equal(manifest.display, "standalone");
assert.ok(Array.isArray(manifest.icons) && manifest.icons.length > 0, "Manifest must declare icons");
const sw = await readFile(resolve(outputDirectory, "sw.js"), "utf8");
// The /* global */ lint declaration and the header comment intentionally keep
// the placeholder names; only the code occurrence must be substituted.
assert.doesNotMatch(sw, /const PRECACHE = __CLEAROCR_PRECACHE__/, "Service worker precache placeholder must be replaced at build time");
assert.doesNotMatch(sw, /const BUILD_ID = "__CLEAROCR_BUILD_ID__"/, "Service worker build id placeholder must be replaced at build time");
const buildId = sw.match(/const BUILD_ID = "([0-9a-f]+)"/);
assert.ok(buildId, "Service worker must declare a build id");
const precache = JSON.parse(sw.match(/const PRECACHE = (\[[^\]]*\])/)[1]);
assert.ok(precache.includes("index.html"), "Precache list must include the app shell");
assert.ok(precache.includes("manifest.webmanifest"), "Precache list must include the manifest");
assert.ok(!precache.some((path) => path.startsWith("assets/pdfjs/")), "PDF.js assets must not be precached");
assert.ok(!precache.includes("sw.js"), "The service worker script must not precache itself");
for (const path of precache) await access(resolve(outputDirectory, path));
console.log("Web build paths, self-hosted PDF.js assets, WASM OCR worker and PWA shell verified for /ClearOCR/app/.");
