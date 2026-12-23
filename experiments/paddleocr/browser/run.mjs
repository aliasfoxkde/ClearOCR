#!/usr/bin/env node
/**
 * PAD-004: run PaddleOCR.js in headless Chromium against the corpus.
 *
 * Serves the prototype over HTTP (the SDK refuses file:// origins), loads
 * corpus images, runs the configured model setup, and writes results JSON
 * compatible with corpus/score.py.
 *
 * Usage: node run.mjs --config builtin-small|custom-small|custom-tiny|custom-medium [--out FILE]
 */
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const HERE = dirname(fileURLToPath(import.meta.url));
const CORPUS = resolve(HERE, "../corpus");
const ASSETS = join(HERE, "assets");
const ORT_DIST = join(HERE, "node_modules/onnxruntime-web/dist");

const MIME = {
  ".html": "text/html",
  ".mjs": "text/javascript",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".tar": "application/x-tar",
  ".png": "image/png",
  ".json": "application/json",
};

function serve(port) {
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, "http://localhost");
    let path;
    if (url.pathname === "/" || url.pathname === "/index.html") {
      path = join(HERE, "index.html");
    } else if (url.pathname.startsWith("/ort/")) {
      path = join(ORT_DIST, url.pathname.slice(5));
    } else if (url.pathname.startsWith("/sdk/")) {
      path = join(HERE, "node_modules/@paddleocr/paddleocr-js/dist", url.pathname.slice(5));
    } else if (url.pathname.startsWith("/deps/")) {
      const dep = url.pathname.slice(6);
      path = dep === "js-yaml.mjs"
        ? join(HERE, "node_modules/js-yaml/dist/js-yaml.mjs")
        : dep === "clipper.js"
          ? join(HERE, "node_modules/clipper-lib/clipper.js")
          : dep === "clipper-esm.js"
            ? join(HERE, "deps/clipper-esm.js")
            : dep === "opencv-esm.js"
              ? join(HERE, "deps/opencv-esm.js")
              : join(HERE, "node_modules/@techstark/opencv-js/dist/opencv.js");
    } else if (url.pathname.startsWith("/assets/")) {
      path = join(ASSETS, url.pathname.slice(8));
    } else if (url.pathname.startsWith("/corpus/")) {
      path = join(CORPUS, url.pathname.slice(8));
    } else {
      res.writeHead(404);
      res.end("not found");
      return;
    }
    try {
      const body = await readFile(path);
      res.writeHead(200, { "Content-Type": MIME[extname(path)] || "application/octet-stream" });
      res.end(body);
    } catch {
      res.writeHead(404);
      res.end("not found");
    }
  });
  return new Promise((r) => server.listen(port, "127.0.0.1", () => r(server)));
}

const CONFIGS = {
  "builtin-small": {
    label: "built-in PP-OCRv6 Small preset (SDK CDN assets)",
    config: { lang: "ch", ocrVersion: "PP-OCRv6" },
  },
  "custom-small": {
    label: "custom HF Small archives (local ustar)",
    config: {
      textDetectionModelName: "PP-OCRv6_small_det",
      textDetectionModelAsset: { url: "/assets/PP-OCRv6_small_det_onnx_infer.tar" },
      textRecognitionModelName: "PP-OCRv6_small_rec",
      textRecognitionModelAsset: { url: "/assets/PP-OCRv6_small_rec_onnx_infer.tar" },
    },
  },
  "custom-tiny": {
    label: "custom HF Tiny archives (local ustar)",
    config: {
      textDetectionModelName: "PP-OCRv6_tiny_det",
      textDetectionModelAsset: { url: "/assets/PP-OCRv6_tiny_det_onnx_infer.tar" },
      textRecognitionModelName: "PP-OCRv6_tiny_rec",
      textRecognitionModelAsset: { url: "/assets/PP-OCRv6_tiny_rec_onnx_infer.tar" },
    },
  },
  "custom-medium": {
    label: "custom HF Medium archives (local ustar)",
    config: {
      textDetectionModelName: "PP-OCRv6_medium_det",
      textDetectionModelAsset: { url: "/assets/PP-OCRv6_medium_det_onnx_infer.tar" },
      textRecognitionModelName: "PP-OCRv6_medium_rec",
      textRecognitionModelAsset: { url: "/assets/PP-OCRv6_medium_rec_onnx_infer.tar" },
    },
  },
};

async function main() {
  const args = process.argv.slice(2);
  const get = (name, def) => {
    const i = args.indexOf(`--${name}`);
    return i >= 0 ? args[i + 1] : def;
  };
  const configName = get("config", "custom-small");
  const out = get("out", join(HERE, "../results", `browser_${configName}.json`));
  const worker = get("worker", null) === "true";
  const entry = CONFIGS[configName];
  if (!entry) throw new Error(`unknown config ${configName}`);

  const server = await serve(8931);
  const browser = await chromium.launch({
    args: ["--disable-gpu", "--disable-software-rasterizer", "--no-sandbox"],
  });
  const page = await browser.newPage();
  page.on("console", (m) => console.log(`[page] ${m.text()}`));
  page.on("pageerror", (e) => console.log(`[pageerror] ${e.message}`));
  await page.goto("http://127.0.0.1:8931/", { waitUntil: "load" });

  // Load corpus images as blobs in the page.
  const gt = JSON.parse(await readFile(join(CORPUS, "ground_truth.json"), "utf8"));
  await page.evaluate(async (ids) => {
    window.__images = [];
    for (const id of ids) {
      const resp = await fetch(`/corpus/images/${id}.png`);
      const blob = await resp.blob();
      window.__images.push({ id, blob });
    }
  }, gt.map((d) => d.id));

  const config = { ...entry.config };
  if (worker) config.worker = true;
  config.ortOptions = {
    backend: "wasm",
    wasmPaths: "/ort/",
    ...(worker ? { numThreads: 4, simd: true } : {}),
  };

  const t0 = Date.now();
  const data = await page.evaluate((cfg) => window.__run(cfg), config);
  const wallMs = Date.now() - t0;

  const payload = {
    config: configName,
    label: entry.label,
    worker: !!worker,
    wallMs,
    initMs: data.initMs,
    summary: data.summary,
    docs: data.results.map((r) => ({
      id: r.id,
      det_ms: r.detMs,
      rec_ms: r.recMs,
      lines: r.lines.map((l) => ({ text: l.text, score: l.score, quad: l.poly })),
    })),
  };
  const { writeFile } = await import("node:fs/promises");
  await writeFile(out, JSON.stringify(payload, null, 2));
  console.log(`wrote ${out} (wall ${wallMs} ms, init ${data.initMs} ms)`);
  console.log(`summary: ${JSON.stringify(data.summary)}`);

  await browser.close();
  server.close();
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
