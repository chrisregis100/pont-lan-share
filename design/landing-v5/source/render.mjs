// Review renders of landing.html. Set CHROME_PATH to use an installed Chrome instead of Playwright's.
import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const page = pathToFileURL(join(root, 'landing.html')).href;
mkdirSync(join(root, 'renders'), { recursive: true });

const shots = [
  ['hero-1440x900.png', { width: 1440, height: 900 }, false],
  ['desktop-1440.png', { width: 1440, height: 900 }, true],
  ['mobile-390.png', { width: 390, height: 844 }, true],
];

const browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH || undefined,
  args: ['--font-render-hinting=none'],
});
for (const [name, viewport, fullPage] of shots) {
  const context = await browser.newContext({ viewport, reducedMotion: 'reduce' });
  const tab = await context.newPage();
  await tab.goto(page, { waitUntil: 'networkidle' });
  await tab.evaluate(() => document.fonts.ready);
  await tab.screenshot({ path: join(root, 'renders', name), fullPage });
  await context.close();
}
await browser.close();
console.log('ok: renders/' + shots.map(([name]) => name).join(', renders/'));
