import { expect, test } from "@playwright/test";

test.describe("mobile and accessibility (APP-015)", () => {
  test("aria-current tracks the active view across all nav containers", async ({ page }) => {
    await page.goto("/ClearOCR/app/");
    // Desktop nav starts on workspace
    await expect(page.locator('.desktop-nav .nav-item[data-view="workspace"]')).toHaveAttribute("aria-current", "page");

    // Switch to Studio via desktop nav
    await page.locator('.desktop-nav .nav-item[data-view="documents"]').click();
    await expect(page.locator('.desktop-nav .nav-item[data-view="documents"]')).toHaveAttribute("aria-current", "page");
    await expect(page.locator('.desktop-nav .nav-item[data-view="workspace"]')).not.toHaveAttribute("aria-current", "page");

    // Side rail and mobile nav buttons also carry aria-current for their container
    await expect(page.locator('.side-rail .rail-item[data-view="documents"]')).toHaveAttribute("aria-current", "page");
    await expect(page.locator('.mobile-nav button[data-view="documents"]')).toHaveAttribute("aria-current", "page");
  });

  test("sidebar navigation switches views and tracks active state", async ({ page }) => {
    await page.goto("/ClearOCR/app/");
    await expect(page.locator('.side-rail .rail-item[data-view="workspace"]')).toHaveAttribute("aria-current", "page");
    await page.locator('.side-rail .rail-item[data-view="models"]').click();
    await expect(page.locator('[data-view-panel="models"]')).toBeVisible();
    await expect(page.locator('.side-rail .rail-item[data-view="models"]')).toHaveAttribute("aria-current", "page");
    await expect(page.locator('.side-rail .rail-item[data-view="workspace"]')).not.toHaveAttribute("aria-current", "page");
    await page.locator('.side-rail .rail-item[data-view="workspace"]').click();
    await expect(page.locator('[data-view-panel="workspace"]')).toBeVisible();
  });

  test("no horizontal overflow at 320px width", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 760 });
    await page.goto("/ClearOCR/app/");
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });

  test("mobile nav is visible and usable at 320px", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 760 });
    await page.goto("/ClearOCR/app/");
    await expect(page.locator(".mobile-nav")).toBeVisible();
    await page.locator('.mobile-nav button[data-view="settings"]').click();
    await expect(page.locator('[data-view-panel="settings"]')).toBeVisible();
    await expect(page.locator('.mobile-nav button[data-view="settings"]')).toHaveAttribute("aria-current", "page");
  });

  test("keyboard focus is visible on nav buttons", async ({ page }) => {
    await page.goto("/ClearOCR/app/");
    // Tab from the document start until a nav-item button receives focus (keyboard interaction triggers :focus-visible)
    let focusedIsNav = false;
    for (let i = 0; i < 15 && !focusedIsNav; i++) {
      await page.keyboard.press("Tab");
      focusedIsNav = await page.evaluate(() => document.activeElement?.matches(".nav-item") ?? false);
    }
    expect(focusedIsNav).toBe(true);
    const outline = await page.evaluate(() => {
      const el = document.activeElement;
      if (!el) return "none";
      return getComputedStyle(el).outlineStyle;
    });
    expect(outline).not.toBe("none");
  });

  test("reduced motion collapses transitions", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/ClearOCR/app/");
    await page.locator('.desktop-nav .nav-item[data-view="models"]').click();
    // .model-progress-fill has a 0.15s width transition in base CSS; reduced motion must collapse it to ~0.01ms
    const duration = await page.locator(".model-progress-fill").evaluate((el) => getComputedStyle(el).transitionDuration);
    // Chromium serializes 0.01ms as "1e-05s"; accept either form
    expect(parseFloat(duration)).toBeLessThanOrEqual(0.0001);
  });
});

test("layout holds without horizontal overflow at 200% zoom (640px effective width)", async ({ page }) => {
  // 200% browser zoom on a 1280px screen renders at 640 CSS px; the layout
  // must reflow without a horizontal scrollbar.
  await page.setViewportSize({ width: 640, height: 800 });
  await page.goto("/ClearOCR/app/");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
});
