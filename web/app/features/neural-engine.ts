// Optional neural engine for the Web app: PP-OCRv6 Small through the
// official PaddleOCR.js SDK (validated in the P10 spike,
// experiments/paddleocr/browser).
//
// Constraints preserved:
//  - local-only: model artifacts come from the checksum-verified model cache
//    (model-manager), the SDK runs in its own worker, and the ONNX Runtime
//    wasm binary is served from the same origin (assets/ort/) — no CDN;
//  - explicit acquisition: the first neural run fetches the pinned,
//    license-cleared artifacts automatically with progress, every artifact is
//    SHA-256/size verified before use, and nothing is uploaded;
//  - the SDK is loaded with a dynamic import so the classical path and the
//    initial app bundle never pay for the neural stack.
//
// The document mapping mirrors the Rust neural engine
// (crates/clearocr-app/src/neural.rs `neural_document`): line-level scores
// and bounding boxes, per-character glyphs carrying the line score, and no
// pages for an empty result.

import {
  ensureModelsCached,
  loadModelArtifacts,
  PP_OCRV6_SMALL,
  type DownloadProgress,
} from "./model-manager";
import { buildUstar } from "./ustar";

export const NEURAL_ENGINE_ID = "ppocrv6-small-neural";
export const NEURAL_ENGINE_VERSION = "0.4.2";
// Scripts the PP-OCRv6 Small dictionary covers and that the evaluation
// corpus exercised (same claim as the Rust engine; no multilingual claims
// without evidence).
const NEURAL_SCRIPTS = ["Latin", "Chinese", "Japanese"];
// Same-origin location of the ONNX Runtime wasm binary copied by the vite
// build (vite.config.ts copyOrtAssets). The SDK falls back to a CDN when
// wasmPaths is unset, which would violate the local-only constraint.
const ORT_WASM_PATH = "/ClearOCR/app/assets/ort/";

export type NeuralLine = { text: string; score: number; poly: [number, number][] };

export type NeuralEngine = {
  predict: (blob: Blob) => Promise<NeuralLine[]>;
  dispose: () => Promise<void>;
};

type OcrGlyph = { character: string; score: number; acceptance: string; bounds: { x: number; y: number; width: number; height: number } };
type LineBounds = { x: number; y: number; width: number; height: number };
type OcrLine = { id: string; order: number; text: string; bounds: LineBounds; glyphs: OcrGlyph[] };
type OcrPage = { width: number; height: number; lines: OcrLine[] };
export type OcrDocument = {
  document_id: string;
  pages: OcrPage[];
  warnings: unknown[];
  provenance: {
    engine: { id: string; version: string; scripts: string[]; abstention: boolean; calibrated: boolean };
    schema_version: number;
    transforms: string[];
  };
};

function quadBounds(poly: [number, number][], width: number, height: number): LineBounds {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const [x, y] of poly) {
    minX = Math.min(minX, x);
    minY = Math.min(minY, y);
    maxX = Math.max(maxX, x);
    maxY = Math.max(maxY, y);
  }
  if (!Number.isFinite(minX)) return { x: 0, y: 0, width: 0, height: 0 };
  // Clamp to the image so a slightly-out-of-bounds polygon cannot produce a
  // negative or oversized region.
  const x = Math.max(0, Math.min(minX, width));
  const y = Math.max(0, Math.min(minY, height));
  const right = Math.max(x, Math.min(maxX, width));
  const bottom = Math.max(y, Math.min(maxY, height));
  return { x, y, width: right - x, height: bottom - y };
}

/** Map PaddleOCR.js results to the shared OcrDocument contract. */
export function mapNeuralDocument(
  lines: NeuralLine[],
  width: number,
  height: number,
  documentId: string,
): OcrDocument {
  const mappedLines: OcrLine[] = lines.map((line, order) => {
    const bounds = quadBounds(line.poly, width, height);
    const glyphs: OcrGlyph[] = [...line.text].map((character) => ({
      character,
      // Line-level score, not a per-glyph score (same as the Rust engine).
      score: line.score,
      acceptance: "accepted",
      bounds,
    }));
    return { id: `line-${order}`, order, text: line.text, bounds, glyphs };
  });
  return {
    document_id: documentId,
    // An empty result produces no pages (same as the Rust engine).
    pages: mappedLines.length > 0 ? [{ width, height, lines: mappedLines }] : [],
    warnings: [],
    provenance: {
      engine: {
        id: NEURAL_ENGINE_ID,
        version: NEURAL_ENGINE_VERSION,
        scripts: NEURAL_SCRIPTS,
        abstention: false,
        calibrated: false,
      },
      schema_version: 2,
      transforms: [],
    },
  };
}

/** Decode image dimensions without keeping the bitmap alive. */
export async function imageDimensions(bytes: ArrayBuffer): Promise<{ width: number; height: number }> {
  const bitmap = await createImageBitmap(new Blob([bytes]));
  const { width, height } = bitmap;
  bitmap.close();
  return { width, height };
}

/**
 * Prepare the neural engine: fetch and verify the pinned artifacts on first
 * use, then start the PaddleOCR.js worker pipeline. Throws with a readable
 * message when the fetch fails, is cancelled, or verification fails.
 */
export async function createNeuralEngine(
  onProgress: (progress: DownloadProgress | null) => void,
): Promise<NeuralEngine> {
  const cached = await ensureModelsCached(PP_OCRV6_SMALL, onProgress);
  if (cached.state === "error") throw new Error(cached.message ?? "model fetch failed");
  if (cached.state === "cancelled") throw new Error("model fetch was cancelled");
  const artifacts = await loadModelArtifacts(PP_OCRV6_SMALL);
  const detTar = buildUstar([
    { name: "inference.onnx", data: new Uint8Array(artifacts["det.onnx"]) },
    { name: "inference.yml", data: new Uint8Array(artifacts["det.yml"]) },
  ]);
  const recTar = buildUstar([
    { name: "inference.onnx", data: new Uint8Array(artifacts["rec.onnx"]) },
    { name: "inference.yml", data: new Uint8Array(artifacts["rec.yml"]) },
  ]);
  const detUrl = URL.createObjectURL(new Blob([detTar as BlobPart], { type: "application/octet-stream" }));
  const recUrl = URL.createObjectURL(new Blob([recTar as BlobPart], { type: "application/octet-stream" }));
  try {
    // Dynamic import: the neural stack (SDK, OpenCV, ONNX Runtime JS) is
    // code-split away from the initial bundle and the classical path.
    const { PaddleOCR } = await import("@paddleocr/paddleocr-js");
    const ocr = await PaddleOCR.create({
      // The SDK's own worker keeps inference off the main thread and uses
      // OffscreenCanvas, which the main-thread path does not.
      worker: true,
      textDetectionModelName: "PP-OCRv6_small_det",
      textDetectionModelAsset: { url: detUrl },
      textRecognitionModelName: "PP-OCRv6_small_rec",
      textRecognitionModelAsset: { url: recUrl },
      ortOptions: { backend: "wasm", wasmPaths: ORT_WASM_PATH, numThreads: 1 },
    });
    return {
      predict: async (blob: Blob) => {
        const [result] = await ocr.predict(blob);
        return result.items.map((item) => ({
          text: item.text,
          score: item.score,
          poly: item.poly.map((point) => [point[0], point[1]] as [number, number]),
        }));
      },
      dispose: async () => {
        await ocr.dispose();
      },
    };
  } finally {
    // The SDK worker downloads both tars during create(); afterwards the
    // blob URLs are dead weight.
    URL.revokeObjectURL(detUrl);
    URL.revokeObjectURL(recUrl);
  }
}