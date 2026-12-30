/**
 * Page diagnostics for blank-page and duplicate-page suggestions (P12-007).
 *
 * Deterministic image analysis only: ink/content coverage, luminance contrast
 * and a 64-bit dHash perceptual fingerprint. Suggestions are advisory — the
 * UI never removes a page without explicit user confirmation.
 *
 * All functions are pure over ImageData so they can be unit-reasoned about
 * and reused by any adapter (web today, native later).
 */

export type PageDiagnostics = {
  /** Fraction of pixels that deviate meaningfully from the page background. */
  contentCoverage: number;
  /** Standard deviation of luminance across the page (0–255 scale). */
  contrast: number;
  /** True when the page carries essentially no content (e.g. a blank back). */
  isNearBlank: boolean;
  /** True when content exists but the tonal range is very flat (faint scan). */
  isLowContrast: boolean;
};

/** Content below this fraction of the page is treated as near-blank. */
export const NEAR_BLANK_CONTENT_THRESHOLD = 0.005;
/** Luminance stddev below this (with content present) is treated as low contrast. */
export const LOW_CONTRAST_STDDEV = 12;
/** A pixel bin further than this from the background bin counts as content. */
export const CONTENT_DEVIATION = 20;
/** dHash Hamming distance at or below this flags a duplicate candidate. */
export const DUPLICATE_HASH_THRESHOLD = 10;

/**
 * Analyze a page image for blank/low-contrast characteristics.
 *
 * Background is the modal luminance bin (mode), so a mostly-dark page is not
 * misread as "all content". Content pixels are those whose luminance deviates
 * from the background by more than CONTENT_DEVIATION.
 */
export function analyzePageImage(imageData: ImageData): PageDiagnostics {
  const { data } = imageData;
  const pixelCount = imageData.width * imageData.height;
  if (pixelCount === 0) {
    return { contentCoverage: 0, contrast: 0, isNearBlank: true, isLowContrast: false };
  }
  const histogram = new Uint32Array(256);
  let luminanceSum = 0;
  let luminanceSumSq = 0;
  for (let i = 0; i < data.length; i += 4) {
    const luminance = Math.round(0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2]);
    histogram[luminance] += 1;
    luminanceSum += luminance;
    luminanceSumSq += luminance * luminance;
  }
  let background = 0;
  let backgroundCount = 0;
  for (let bin = 0; bin < 256; bin += 1) {
    if (histogram[bin] > backgroundCount) {
      backgroundCount = histogram[bin];
      background = bin;
    }
  }
  const mean = luminanceSum / pixelCount;
  const stddev = Math.sqrt(Math.max(0, luminanceSumSq / pixelCount - mean * mean));
  let contentPixels = 0;
  for (let bin = 0; bin < 256; bin += 1) {
    if (Math.abs(bin - background) > CONTENT_DEVIATION) contentPixels += histogram[bin];
  }
  const contentCoverage = contentPixels / pixelCount;
  return {
    contentCoverage,
    contrast: stddev,
    isNearBlank: contentCoverage < NEAR_BLANK_CONTENT_THRESHOLD,
    isLowContrast: contentCoverage >= NEAR_BLANK_CONTENT_THRESHOLD && stddev < LOW_CONTRAST_STDDEV,
  };
}

/**
 * Compute a 64-bit dHash (difference hash) perceptual fingerprint.
 *
 * The image is reduced to a 9×8 grayscale grid (box average per cell); each
 * bit compares a cell with its right neighbour. Returns 16 hex characters.
 * Small rotations/scaling shift few bits; different content shifts many.
 */
export function computePerceptualHash(imageData: ImageData): string {
  const { width, height, data } = imageData;
  const gridWidth = 9;
  const gridHeight = 8;
  const grayscale = new Float64Array(gridWidth * gridHeight);
  const boxWidth = width / gridWidth;
  const boxHeight = height / gridHeight;
  for (let gy = 0; gy < gridHeight; gy += 1) {
    for (let gx = 0; gx < gridWidth; gx += 1) {
      let sum = 0;
      let count = 0;
      const x0 = Math.floor(gx * boxWidth);
      const x1 = Math.min(width, Math.floor((gx + 1) * boxWidth));
      const y0 = Math.floor(gy * boxHeight);
      const y1 = Math.min(height, Math.floor((gy + 1) * boxHeight));
      for (let y = y0; y < y1; y += 1) {
        for (let x = x0; x < x1; x += 1) {
          const idx = (y * width + x) * 4;
          sum += 0.299 * data[idx] + 0.587 * data[idx + 1] + 0.114 * data[idx + 2];
          count += 1;
        }
      }
      grayscale[gy * gridWidth + gx] = count > 0 ? sum / count : 255;
    }
  }
  let bits = "";
  for (let gy = 0; gy < gridHeight; gy += 1) {
    for (let gx = 0; gx < gridWidth - 1; gx += 1) {
      bits += grayscale[gy * gridWidth + gx] < grayscale[gy * gridWidth + gx + 1] ? "1" : "0";
    }
  }
  let hex = "";
  for (let i = 0; i < 64; i += 4) {
    hex += parseInt(bits.slice(i, i + 4), 2).toString(16);
  }
  return hex;
}

const HEX_BITS = Array.from({ length: 16 }, (_, nibble) =>
  nibble.toString(2).padStart(4, "0").split("").map((c) => (c === "1" ? 1 : 0)),
);

/** True Hamming distance between two hex-encoded dHash values (0–64 bits). */
export function hammingDistance(a: string, b: string): number {
  if (a.length !== b.length || a.length === 0) return Infinity;
  let distance = 0;
  for (let i = 0; i < a.length; i += 1) {
    const bitsA = HEX_BITS[parseInt(a[i], 16)];
    const bitsB = HEX_BITS[parseInt(b[i], 16)];
    for (let j = 0; j < 4; j += 1) {
      if (bitsA[j] !== bitsB[j]) distance += 1;
    }
  }
  return distance;
}

/**
 * Pairwise duplicate candidates: index pairs whose dHash Hamming distance is
 * at or below DUPLICATE_HASH_THRESHOLD. Indices refer to the input array.
 */
export function findDuplicateCandidates(hashes: readonly string[]): Array<[number, number]> {
  const pairs: Array<[number, number]> = [];
  for (let i = 0; i < hashes.length; i += 1) {
    for (let j = i + 1; j < hashes.length; j += 1) {
      if (hammingDistance(hashes[i], hashes[j]) <= DUPLICATE_HASH_THRESHOLD) {
        pairs.push([i, j]);
      }
    }
  }
  return pairs;
}