import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";

const outputDirectory = resolve("site/app");
const html = await readFile(resolve(outputDirectory, "index.html"), "utf8");
const entries = await readdir(outputDirectory, { withFileTypes: true });
const assets = entries.find((entry) => entry.isDirectory() && entry.name === "assets");
assert.ok(assets, "Vite should emit an asset directory");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.js/, "HTML must point to an app-subpath JavaScript bundle");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.css/, "HTML must point to an app-subpath stylesheet");
assert.doesNotMatch(html, /https?:\/\/(?:cdn\.|unpkg\.com|jsdelivr\.net)/i, "The app shell must not depend on a CDN");
console.log("Web build paths verified for /ClearOCR/app/.");
