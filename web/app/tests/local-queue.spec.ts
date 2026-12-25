import { expect, test } from "@playwright/test";

test("sniffs image contents and keeps valid queue items when a neighbor is invalid", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  const validPng = Buffer.from(pngData, "base64");
  const oversized = Buffer.from(validPng);
  oversized.writeUInt32BE(5000, 16);
  oversized.writeUInt32BE(5000, 20);
  const malformedTiff = Buffer.alloc(10);
  malformedTiff.set([0x49, 0x49, 0x2a, 0, 8, 0, 0, 0, 1, 0]);
  await page.locator("#file-input").setInputFiles([
    { name: "valid.png", mimeType: "image/png", buffer: validPng },
    { name: "second.png", mimeType: "application/octet-stream", buffer: validPng },
    { name: "fake.png", mimeType: "image/png", buffer: Buffer.from("not a png") },
    { name: "truncated.tiff", mimeType: "image/tiff", buffer: malformedTiff },
    { name: "oversized.png", mimeType: "image/png", buffer: oversized },
  ]);

  await expect(page.locator("#queue-count")).toHaveText("2");
  await expect(page.getByRole("button", { name: "Remove valid.png" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Remove second.png" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Remove fake.png" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Remove truncated.tiff" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Remove oversized.png" })).toHaveCount(0);
  await page.getByRole("button", { name: "Move second.png up" }).click();
  await expect(page.locator(".file-info strong").nth(0)).toHaveText("second.png");
  await expect(page.locator(".file-info strong").nth(1)).toHaveText("valid.png");
});

test("accepts a pasted image through the bounded local queue and exposes camera capture", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  await page.evaluate((base64) => {
    const bytes = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
    const file = new File([bytes], "clipboard.png", { type: "image/png" });
    const transfer = new DataTransfer();
    transfer.items.add(file);
    window.dispatchEvent(new ClipboardEvent("paste", { clipboardData: transfer, bubbles: true }));
  }, pngData);
  await expect(page.locator("#queue-count")).toHaveText("1");
  await expect(page.getByRole("button", { name: "Remove pasted-image-1.png" })).toBeVisible();
  await expect(page.locator("#camera-input")).toHaveAttribute("capture", "environment");
  await expect(page.getByRole("button", { name: "use camera or gallery" })).toBeVisible();
});

test("enforces the per-image byte limit and queue item limit", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  const validPng = Buffer.from(pngData, "base64");
  const oversized = Buffer.alloc(12 * 1024 * 1024 + 1);
  validPng.copy(oversized);
  const files = Array.from({ length: 21 }, (_, index) => ({
    name: `queue-${index + 1}.png`,
    mimeType: "image/png",
    buffer: validPng,
  }));
  files.push({ name: "over-limit.png", mimeType: "image/png", buffer: oversized });
  await page.locator("#file-input").setInputFiles(files);

  await expect(page.locator("#queue-count")).toHaveText("20");
  await expect(page.getByRole("button", { name: "Remove queue-20.png" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Remove queue-21.png" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Remove over-limit.png" })).toHaveCount(0);
});

test("allows the exact aggregate byte budget and rejects files beyond it", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  const prefix = Buffer.from(pngData, "base64");
  const maxBytes = 12 * 1024 * 1024;
  const files = Array.from({ length: 4 }, (_, index) => {
    const buffer = Buffer.alloc(maxBytes);
    prefix.copy(buffer);
    return { name: `budget-${index + 1}.png`, mimeType: "image/png", buffer };
  });
  files.push({ name: "over-budget.png", mimeType: "image/png", buffer: prefix });
  await page.locator("#file-input").setInputFiles(files);

  await expect(page.locator("#queue-count")).toHaveText("4");
  await expect(page.getByRole("button", { name: "Remove budget-4.png" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Remove over-budget.png" })).toHaveCount(0);
});
