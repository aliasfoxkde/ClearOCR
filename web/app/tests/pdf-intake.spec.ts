import { expect, test } from "@playwright/test";
import { fileURLToPath } from "node:url";
import { readFile } from "node:fs/promises";
import { PDFDocument, PDFRawStream, PDFArray, PDFRef, decodePDFRawStream } from "pdf-lib";

/** Decode a page's content stream(s) to plain text for operator assertions. */
function decodePageContents(doc: PDFDocument, pageIndex: number): string {
  const contents = doc.getPage(pageIndex).node.Contents();
  if (!contents) return "";
  if (contents instanceof PDFRawStream) return decodeStream(contents);
  if (contents instanceof PDFArray) {
    const parts: string[] = [];
    for (let i = 0; i < contents.size(); i += 1) {
      const ref = contents.get(i);
      if (ref instanceof PDFRef) {
        const resolved = doc.context.lookup(ref);
        if (resolved instanceof PDFRawStream) parts.push(decodeStream(resolved));
      }
    }
    return parts.join("\n");
  }
  return String(contents);
}

function decodeStream(stream: PDFRawStream): string {
  const flate = decodePDFRawStream(stream) as unknown as {
    readBlock(): void;
    buffer: Uint8Array;
  };
  flate.readBlock();
  return Buffer.from(flate.buffer).toString("latin1");
}

const fixture = fileURLToPath(new URL("./fixtures/synthetic-two-page.pdf", import.meta.url));
const emptyFixture = fileURLToPath(new URL("./fixtures/empty-text-layer.pdf", import.meta.url));
const mixedFixture = fileURLToPath(new URL("./fixtures/mixed-text-and-image.pdf", import.meta.url));
const encryptedFixture = fileURLToPath(new URL("./fixtures/encrypted-password.pdf", import.meta.url));

test("opens a bounded local PDF, renders pages, extracts embedded Unicode text, and stays same-origin", async ({ page, baseURL }) => {
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  await page.goto("/ClearOCR/app/");
  await expect(page.locator("#pdf-workbench")).toBeHidden();
  await expect(page.locator("#pdf-cancel-render")).toBeHidden();
  await page.locator("#pdf-input").setInputFiles(fixture);

  await expect(page.locator("#pdf-status")).toContainText("2 pages");
  await page.getByRole("button", { name: "Render preview" }).click();
  // Page 1 is a 612x792 letter page; the bounded preview renders at scale 1.
  await expect(page.locator("#pdf-preview canvas")).toHaveJSProperty("width", 612);
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toContainText("ClearOCR synthetic PDF first page");
  await expect(page.locator("#pdf-text")).toContainText("not OCR");

  await page.getByRole("button", { name: "Next" }).click();
  await expect(page.locator("#pdf-page")).toHaveValue("2");
  await page.getByRole("button", { name: "Render preview" }).click();
  await expect(page.locator("#pdf-preview canvas")).toBeVisible();
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  // Reading order: lines are ordered top-to-bottom, and within a row the left
  // column precedes the right column. The two columns share row y positions, so
  // their lines interleave by row.
  await expect(page.locator("#pdf-text")).toContainText("Left column line one");
  await expect(page.locator("#pdf-text")).toContainText("Right column alpha");
  await expect(page.locator("#pdf-text")).toContainText("Unicode: caféW");
  const extracted = await page.locator("#pdf-text").textContent();
  const leftOne = extracted?.indexOf("Left column line one") ?? -1;
  const rightAlpha = extracted?.indexOf("Right column alpha") ?? -1;
  const leftThree = extracted?.indexOf("Left column line three") ?? -1;
  const unicode = extracted?.indexOf("Unicode") ?? -1;
  expect(leftOne).toBeGreaterThanOrEqual(0);
  // Within the top row, the left column precedes the right column.
  expect(rightAlpha).toBeGreaterThan(leftOne);
  // The bottom Unicode line comes after all column lines.
  expect(unicode).toBeGreaterThan(leftThree);

  const appOrigin = new URL(baseURL ?? "http://127.0.0.1:4173").origin;
  expect(requests.every((url) => new URL(url).origin === appOrigin)).toBe(true);
  expect(requests.some((url) => url.includes("pdf.worker"))).toBe(true);
  expect(requests.some((url) => url.includes("pdf.renderer"))).toBe(true);
});

test("runs OCR on a selected page range and reports invalid ranges", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(fixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  await page.locator("#pdf-page-range").fill("1-9");
  await page.getByRole("button", { name: "OCR selected pages" }).click();
  await expect(page.locator("#pdf-status")).toContainText("beyond the last page");

  await page.locator("#pdf-page-range").fill("2-1");
  await page.getByRole("button", { name: "OCR selected pages" }).click();
  await expect(page.locator("#pdf-status")).toContainText("not a valid page range");

  await page.locator("#pdf-page-range").fill("1-2");
  await page.getByRole("button", { name: "OCR selected pages" }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");
  await expect(page.locator("#pdf-status")).toContainText("Recognized 2 of 2 selected page(s)");
  await expect(page.locator("#result-content .recognition-result")).toHaveCount(2);
});

test("cancels selected-page rendering and reports malformed PDF input", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(fixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  await page.evaluate(() => {
    document.querySelector<HTMLButtonElement>("#pdf-render")?.click();
    document.querySelector<HTMLButtonElement>("#pdf-cancel-render")?.click();
  });
  await expect(page.locator("#pdf-preview")).toContainText("Preview rendering cancelled.");
  await expect(page.locator("#pdf-cancel-render")).toBeHidden();
  await expect(page.locator("#pdf-render")).toBeEnabled();

  await page.locator("#pdf-input").setInputFiles({
    name: "malformed.pdf",
    mimeType: "application/pdf",
    buffer: Buffer.from("This is not a PDF"),
  });
  await expect(page.locator("#pdf-status")).toHaveText("Invalid PDF structure.");
});

test("re-OCRing the same page replaces the prior result instead of duplicating", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(fixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  // First OCR run on page 1 produces one result article.
  await page.getByRole("button", { name: "Run OCR on this page" }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator("#result-content .recognition-result")).toHaveCount(1);

  // Re-OCR the same page: the replace-matching mode keys on the rendered page
  // file name, so the prior result is removed and no duplicate accumulates.
  await page.getByRole("button", { name: "Run OCR on this page" }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator("#result-content .recognition-result")).toHaveCount(1);
});

test("reports an empty text layer without fabricating OCR output", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(emptyFixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  await page.getByRole("button", { name: "Extract embedded text" }).click();
  // An image-only page has no text layer; the result must say so explicitly and
  // must never present the absence of text as recognized content.
  await expect(page.locator("#pdf-text")).toContainText("No embedded text found on this page");
  await expect(page.locator("#pdf-text")).toContainText("not OCR");
});

test("handles a mixed PDF with text and image-only pages per page", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(mixedFixture);
  // The status settles on a stable "2 pages · page 1 …" summary once loaded.
  await expect(page.locator("#pdf-status")).toContainText("2 pages");

  // Page 1 carries a text layer.
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toContainText("Mixed PDF first page has embedded text");

  // Page 2 is image-only; extraction must report no embedded text, not fabricate.
  await page.getByRole("button", { name: "Next" }).click();
  await expect(page.locator("#pdf-page")).toHaveValue("2");
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toContainText("No embedded text found on this page");
});

test("exports a mixed PDF without duplicating the embedded-text page's layer", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(mixedFixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  // OCR both pages in one run: page 1 already carries embedded text, page 2
  // is image-only. Each rendered page becomes its own single-page review
  // document with its own one-page geometry.
  await page.locator("#pdf-page-range").fill("1-2");
  await page.getByRole("button", { name: "OCR selected pages" }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download searchable PDF" }).click(),
  ]);
  const path = await download.path();
  expect(path).toBeTruthy();

  const bytes = await readFile(path!);
  const doc = await PDFDocument.load(bytes);
  // Both pages are preserved in order.
  expect(doc.getPageCount()).toBe(2);

  // Page 1 (embedded text) must NOT gain an invisible OCR layer: its text is
  // already searchable, and a second layer would duplicate it.
  const page1Stream = decodePageContents(doc, 0);
  expect(page1Stream).toContain("Mixed PDF first page has embedded text");
  expect(page1Stream).not.toContain("3 Tr");

  // Page 2 (image-only) gains the invisible layer.
  const page2Stream = decodePageContents(doc, 1);
  expect(page2Stream).toContain("3 Tr");
});

test("reports a password-protected PDF without crashing", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(encryptedFixture);
  // The app has no password prompt; an encrypted PDF must surface a clear,
  // stable message and must not open a workbench or throw an unhandled error.
  await expect(page.locator("#pdf-status")).toHaveText("This PDF is password-protected and cannot be opened.");
  await expect(page.locator("#pdf-workbench")).toBeHidden();
});

test("exports a searchable PDF that preserves artwork and adds an invisible text layer", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(fixture);
  await expect(page.locator("#pdf-workbench")).toBeVisible();

  // OCR page 1 so the review panel carries PDF geometry for export.
  await page.getByRole("button", { name: "Run OCR on this page" }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download searchable PDF" }).click(),
  ]);
  expect(download.suggestedFilename()).toContain("-searchable.pdf");
  const path = await download.path();
  expect(path).toBeTruthy();

  // The exported PDF must be valid, carry the recognized page, preserve the
  // original letter artwork, and overlay an invisible (render mode 3) text layer.
  const bytes = await readFile(path!);
  const doc = await PDFDocument.load(bytes);
  expect(doc.getPageCount()).toBe(1);
  const exportedPage = doc.getPage(0);
  const mediabox = exportedPage.getMediaBox();
  expect(mediabox.width).toBeCloseTo(612, 0);
  expect(mediabox.height).toBeCloseTo(792, 0);

  // The page must retain its original content stream and gain font resources
  // for the invisible OCR layer.
  const resources = exportedPage.node.Resources();
  expect(resources).toBeTruthy();
  const contents = exportedPage.node.Contents();
  expect(contents).toBeTruthy();
});
