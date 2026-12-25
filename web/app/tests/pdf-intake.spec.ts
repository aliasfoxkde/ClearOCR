import { expect, test } from "@playwright/test";
import { fileURLToPath } from "node:url";

const fixture = fileURLToPath(new URL("./fixtures/synthetic-two-page.pdf", import.meta.url));

test("opens a bounded local PDF, renders pages, extracts embedded Unicode text, and stays same-origin", async ({ page, baseURL }) => {
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  await page.goto("/ClearOCR/app/");
  await expect(page.locator("#pdf-workbench")).toBeHidden();
  await expect(page.locator("#pdf-cancel-render")).toBeHidden();
  await page.locator("#pdf-input").setInputFiles(fixture);

  await expect(page.locator("#pdf-status")).toContainText("2 pages");
  await page.getByRole("button", { name: "Render preview" }).click();
  await expect(page.locator("#pdf-preview canvas")).toHaveJSProperty("width", 500);
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toHaveText("ClearOCR synthetic PDF first page");

  await page.getByRole("button", { name: "Next" }).click();
  await expect(page.locator("#pdf-page")).toHaveValue("2");
  await page.getByRole("button", { name: "Render preview" }).click();
  await expect(page.locator("#pdf-preview canvas")).toBeVisible();
  await page.getByRole("button", { name: "Extract embedded text" }).click();
  await expect(page.locator("#pdf-text")).toHaveText("Unicode: café Ω");

  const appOrigin = new URL(baseURL ?? "http://127.0.0.1:4173").origin;
  expect(requests.every((url) => new URL(url).origin === appOrigin)).toBe(true);
  expect(requests.some((url) => url.includes("pdf.worker"))).toBe(true);
  expect(requests.some((url) => url.includes("pdf.renderer"))).toBe(true);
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

test("queues only the selected bounded PDF raster for the shared OCR worker", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.locator("#pdf-input").setInputFiles(fixture);
  await page.getByRole("button", { name: "Next" }).click();
  await page.getByRole("button", { name: "Queue page for OCR" }).click();

  await expect(page.locator("#pdf-status")).toContainText("Page 2 queued as a bounded raster");
  await expect(page.locator("#file-list")).toContainText("synthetic-two-page-page-2.png");
  await expect(page.locator(".pdf-ocr-note")).toContainText("PDF-point mapping is not available yet");

  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator(".recognition-result h3")).toHaveText("synthetic-two-page-page-2.png");
});
