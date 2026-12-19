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
const browser = await chromium.launch();
try {
  for (const vp of viewports) {
    const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
    const page = await context.newPage();
    for (const url of config.pages) {
      await page.goto(url, { waitUntil: 'load' });
      await page.evaluate(() => document.fonts.ready);
      const findings = await page.evaluate(auditLayout, config.audit);
      total += findings.length;
      console.log(`${vp.name} ${url}: ${findings.length} finding(s)`);
      for (const f of findings) console.log(`  [${f.rule}] ${f.detail}${f.sample ? ` :: ${f.sample}` : ''}`);
    }
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(`total findings: ${total}`);
process.exit(total ? 1 : 0);
