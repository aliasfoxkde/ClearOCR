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
