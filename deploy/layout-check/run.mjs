// Layout check for the static sites (hoi4factory.app and its docs).
// Usage: node run.mjs <config.json> [playwright module path]
// config.json: { "pages": ["http://127.0.0.1:8080/", ...], "audit": { scroller, card, heading, loose, looseExempt, sizes, weights, colors } }
// Runs auditLayout (layout-rules.ts, from HOI4 Agentic Setup's capture tests) on every page
// at desktop 1280x820 and phone 390x844, prints the findings and exits 1 when there are any.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { auditLayout } from './layout-rules.ts';

const [configPath, pwPath = 'playwright'] = process.argv.slice(2);
if (!configPath) { console.error('usage: node run.mjs <config.json> [playwright path]'); process.exit(2); }
const config = JSON.parse(readFileSync(configPath, 'utf8'));
const { chromium } = createRequire(import.meta.url)(pwPath);

const viewports = [
  { name: 'desktop', width: 1280, height: 820, mobile: false },
  { name: 'phone', width: 390, height: 844, mobile: true },
];
let total = 0;

// Scroll test: a page taller than the window must scroll with the mouse wheel until the footer's bottom is in view.
async function scrollTest(page, viewportHeight) {
  const out = [];
  await page.evaluate(() => window.scrollTo(0, 0));
  const tall = await page.evaluate(() => document.documentElement.scrollHeight > innerHeight + 2);
  if (!tall) return out;
  await page.mouse.move(Math.round((page.viewportSize()?.width ?? 800) / 2), Math.round(viewportHeight / 2));
  for (let i = 0; i < 80; i++) {
    await page.mouse.wheel(0, 400);
    await page.waitForTimeout(25);
    const done = await page.evaluate(() => { const f = document.querySelector('footer'); return f ? f.getBoundingClientRect().bottom <= innerHeight + 2 : true; });
    if (done) return out;
  }
  const state = await page.evaluate(() => ({ y: Math.round(scrollY), h: document.documentElement.scrollHeight, oy: getComputedStyle(document.documentElement).overflowY + '/' + getComputedStyle(document.body).overflowY }));
  out.push({ rule: 'scroll', detail: `the wheel did not reach the footer (scrollY ${state.y} of ${state.h}, overflow ${state.oy})` });
  return out;
}

// Tall screen test: the main pages must be taller than a 1440 px window, so they scroll on a large monitor, and must reach the footer.
async function tallScreenTest(browser, pages, scrollPages) {
  let count = 0;
  const context = await browser.newContext({ viewport: { width: 2560, height: 1440 } });
  const page = await context.newPage();
  for (const url of pages) {
    await page.goto(url, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    const findings = [];
    const h = await page.evaluate(() => document.documentElement.scrollHeight);
    if (h <= 1440) findings.push({ rule: 'scroll', detail: `page is ${h}px tall, not taller than a 1440 px window, so it cannot scroll on a large monitor` });
    findings.push(...await scrollTest(page, 1440));
    count += findings.length;
    console.log(`2560x1440 ${url}: ${findings.length} finding(s)`);
    for (const f of findings) console.log(`  [${f.rule}] ${f.detail}`);
  }
  await context.close();
  return count;
}
const browser = await chromium.launch();
try {
  for (const vp of viewports) {
    const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
    const page = await context.newPage();
    for (const url of config.pages) {
      await page.goto(url, { waitUntil: 'load' });
      await page.evaluate(() => document.fonts.ready);
      const findings = await page.evaluate(auditLayout, config.audit);
      findings.push(...await scrollTest(page, vp.height));
      if (vp.mobile && await page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1)) findings.push({ rule: 'overflow-x', detail: 'the page scrolls sideways at phone width' });
      total += findings.length;
      console.log(`${vp.name} ${url}: ${findings.length} finding(s)`);
      for (const f of findings) console.log(`  [${f.rule}] ${f.detail}${f.sample ? ` :: ${f.sample}` : ''}`);
    }
    await context.close();
  }
  total += await tallScreenTest(browser, config.scrollPages || [], config.scrollPages);
} finally {
  await browser.close();
}
console.log(`total findings: ${total}`);
process.exit(total ? 1 : 0);
