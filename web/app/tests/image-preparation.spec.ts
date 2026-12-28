import { expect, test } from "@playwright/test";

test.describe("image preparation controls", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/ClearOCR/app/");
  });

  test("displays preparation controls in workspace", async ({ page }) => {
    await expect(page.locator(".preparation-controls")).toBeVisible();
    await expect(page.locator("#prep-rotation")).toBeVisible();
    await expect(page.locator("#prep-brightness")).toBeVisible();
    await expect(page.locator("#prep-contrast")).toBeVisible();
    await expect(page.locator("#prep-threshold-enabled")).toBeVisible();
    await expect(page.locator("#prep-threshold")).toBeVisible();
    await expect(page.locator("#prep-reset")).toBeVisible();
  });

  test("threshold slider is disabled by default", async ({ page }) => {
    await expect(page.locator("#prep-threshold")).toBeDisabled();
  });

  test("enabling threshold checkbox enables slider", async ({ page }) => {
    await page.locator("#prep-threshold-enabled").check();
    await expect(page.locator("#prep-threshold")).toBeEnabled();
  });

  test("brightness slider updates output display", async ({ page }) => {
    await page.locator("#prep-brightness").fill("50");
    await expect(page.locator("#prep-brightness-value")).toHaveText("50");
  });

  test("contrast slider updates output display", async ({ page }) => {
    await page.locator("#prep-contrast").fill("-30");
    await expect(page.locator("#prep-contrast-value")).toHaveText("-30");
  });

  test("reset button restores default values", async ({ page }) => {
    // Change some values
    await page.locator("#prep-rotation").selectOption("90");
    await page.locator("#prep-brightness").fill("50");
    await page.locator("#prep-contrast").fill("30");
    await page.locator("#prep-threshold-enabled").check();
    await page.locator("#prep-threshold").fill("200");

    // Reset
    await page.locator("#prep-reset").click();

    // Verify defaults
    await expect(page.locator("#prep-rotation")).toHaveValue("0");
    await expect(page.locator("#prep-brightness")).toHaveValue("0");
    await expect(page.locator("#prep-contrast")).toHaveValue("0");
    await expect(page.locator("#prep-threshold-enabled")).not.toBeChecked();
    await expect(page.locator("#prep-threshold")).toBeDisabled();
  });

  test("applies rotation to image and runs OCR", async ({ page }) => {
    // Create a simple test image with text
    const dataUrl = await page.evaluate(() => {
      const canvas = document.createElement("canvas");
      canvas.width = 40;
      canvas.height = 20;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("Canvas unavailable");
      context.fillStyle = "white";
      context.fillRect(0, 0, canvas.width, canvas.height);
      context.fillStyle = "black";
      context.font = "16px monospace";
      context.fillText("A", 10, 15);
      return canvas.toDataURL("image/png");
    });

    const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
    await page.locator("#file-input").setInputFiles({ name: "test.png", mimeType: "image/png", buffer });

    // Set rotation to 90 degrees
    await page.locator("#prep-rotation").selectOption("90");

    // Run OCR
    await page.getByRole("button", { name: /Run OCR/ }).click();

    // Wait for completion
    await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1", { timeout: 10000 });
  });

  test("applies tonal adjustments and runs OCR", async ({ page }) => {
    // Create a simple test image
    const dataUrl = await page.evaluate(() => {
      const canvas = document.createElement("canvas");
      canvas.width = 40;
      canvas.height = 20;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("Canvas unavailable");
      context.fillStyle = "white";
      context.fillRect(0, 0, canvas.width, canvas.height);
      context.fillStyle = "black";
      context.font = "16px monospace";
      context.fillText("A", 10, 15);
      return canvas.toDataURL("image/png");
    });

    const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
    await page.locator("#file-input").setInputFiles({ name: "test.png", mimeType: "image/png", buffer });

    // Apply brightness and contrast
    await page.locator("#prep-brightness").fill("20");
    await page.locator("#prep-contrast").fill("10");

    // Run OCR
    await page.getByRole("button", { name: /Run OCR/ }).click();

    // Wait for completion
    await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1", { timeout: 10000 });
  });

  test("applies threshold and runs OCR", async ({ page }) => {
    // Create a simple test image
    const dataUrl = await page.evaluate(() => {
      const canvas = document.createElement("canvas");
      canvas.width = 40;
      canvas.height = 20;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("Canvas unavailable");
      context.fillStyle = "white";
      context.fillRect(0, 0, canvas.width, canvas.height);
      context.fillStyle = "black";
      context.font = "16px monospace";
      context.fillText("A", 10, 15);
      return canvas.toDataURL("image/png");
    });

    const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
    await page.locator("#file-input").setInputFiles({ name: "test.png", mimeType: "image/png", buffer });

    // Enable and set threshold
    await page.locator("#prep-threshold-enabled").check();
    await page.locator("#prep-threshold").fill("128");

    // Run OCR
    await page.getByRole("button", { name: /Run OCR/ }).click();

    // Wait for completion
    await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1", { timeout: 10000 });
  });
});
