// Favicon PNG fallbacks + review renders. Set CHROME_PATH to use an installed Chrome instead of Playwright's.
import { chromium } from 'playwright';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = (...p) => join(root, ...p);

const browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH || undefined,
  args: ['--font-render-hinting=none'],
});

async function withPage(options, fn) {
  const context = await browser.newContext({ reducedMotion: 'reduce', ...options });
  const page = await context.newPage();
  try {
    await fn(page);
  } finally {
    await context.close();
  }
}

const favicon = 'data:image/svg+xml;base64,' + readFileSync(out('logo', 'pont-favicon.svg')).toString('base64');
for (const scheme of ['light', 'dark']) {
  for (const size of [16, 32, 48]) {
    await withPage({ viewport: { width: size, height: size }, colorScheme: scheme }, async (page) => {
      await page.setContent(
        `<html style="color-scheme:${scheme}"><body style="margin:0">` +
          `<img src="${favicon}" width="${size}" height="${size}" style="display:block"></body></html>`,
      );
      await page.waitForFunction(() => document.images[0].complete);
      const suffix = scheme === 'dark' ? '-dark' : '';
      await page.screenshot({ path: out('logo', `pont-favicon-${size}${suffix}.png`), omitBackground: true });
    });
  }
}

const shots = [
  ['landing.html', 'hero-1440x900.png', { width: 1440, height: 900 }, 1, false],
  ['landing.html', 'desktop-1440.png', { width: 1440, height: 900 }, 1, true],
  ['landing.html', 'mobile-390.png', { width: 390, height: 844 }, 1, true],
  ['landing.html', 'mobile-390@2x.png', { width: 390, height: 844 }, 2, true],
  ['logo-sheet.html', 'logo-sheet.png', { width: 1600, height: 1000 }, 1, true],
];
for (const [src, name, viewport, deviceScaleFactor, fullPage] of shots) {
  await withPage({ viewport, deviceScaleFactor }, async (page) => {
    await page.goto(pathToFileURL(out(src)).href, { waitUntil: 'networkidle' });
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: out('renders', name), fullPage });
  });
}

await browser.close();
console.log('ok: logo/pont-favicon-*.png, renders/*.png');
