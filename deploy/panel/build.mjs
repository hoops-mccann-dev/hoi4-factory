// Copies the web/ client build into deploy/panel/dist and adds the preview line.
// Run after `npm run build` in web/. Usage: node deploy/panel/build.mjs
import { cpSync, rmSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const source = join(here, '..', '..', 'web', 'dist');
const out = join(here, 'dist');
if (!existsSync(join(source, 'index.html'))) {
  console.error(`No client build at ${source}. Run npm run build in web/ first.`);
  process.exit(1);
}
rmSync(out, { recursive: true, force: true });
cpSync(source, out, { recursive: true });
cpSync(join(here, 'preview.js'), join(out, 'preview.js'));
const index = join(out, 'index.html');
const html = readFileSync(index, 'utf8');
const tag = '<script src="/preview.js" defer></script>';
if (!html.includes('</head>')) {
  console.error('index.html has no </head>.');
  process.exit(1);
}
writeFileSync(index, html.replace('</head>', `    ${tag}\n  </head>`));
console.log(`Panel build ready in ${out}`);
