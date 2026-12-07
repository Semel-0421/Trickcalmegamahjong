/**
 * The first-visit opening (client/src/opening.ts) holds the lobby back until two clicks:
 * one starts the video, the next skips it. Browser checks call this after page.goto().
 */
export async function passOpening(page, timeout = 20000) {
  await page.waitForSelector(".lobby, .opening", { timeout });
  const overlay = page.locator(".opening");
  for (let i = 0; i < 3 && (await overlay.count()); i++) {
    await overlay.click({ timeout: 3000 }).catch(() => {});
    await page.waitForTimeout(300);
  }
  await page.waitForSelector(".lobby", { timeout });
}
