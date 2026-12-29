import fs from 'node:fs';
import path from 'node:path';

const distDir = path.resolve(process.env.TRUNK_STAGING_DIR || 'dist');
const fontsOut = path.join(distDir, 'files');
fs.mkdirSync(fontsOut, { recursive: true });

const compiledCss = fs.existsSync('style/tailwind.css')
  ? fs.readFileSync('style/tailwind.css', 'utf8')
  : '';
const referencedFonts = new Set(
  [...compiledCss.matchAll(/url\(\.?\/?files\/([^)"']+\.woff2)\)/g)].map((m) => m[1])
);

const fontPackages = [
  '@fontsource-variable/inter',
  '@fontsource-variable/oswald',
  '@fontsource/press-start-2p',
  '@fontsource/dotgothic16',
  '@fontsource/vt323'
];

for (const pkg of fontPackages) {
  const srcDir = path.resolve('node_modules', pkg, 'files');
  if (!fs.existsSync(srcDir)) continue;
  for (const file of fs.readdirSync(srcDir)) {
    if (file.endsWith('.woff2') && (referencedFonts.size === 0 || referencedFonts.has(file))) {
      fs.copyFileSync(path.join(srcDir, file), path.join(fontsOut, file));
    }
  }
}

const indexHtml = path.join(distDir, 'index.html');
if (fs.existsSync(indexHtml)) {
  fs.copyFileSync(indexHtml, path.join(distDir, '404.html'));
  fs.copyFileSync(indexHtml, path.join(distDir, '200.html'));
}

let buildId = 'dev';
const buildIdFile = path.join(distDir, 'build-id.json');
if (fs.existsSync(buildIdFile)) {
  try {
    buildId = JSON.parse(fs.readFileSync(buildIdFile, 'utf8')).id || 'dev';
  } catch {}
}

const swPath = path.join(distDir, 'sw.js');
if (fs.existsSync(swPath)) {
  const assets = ['./', './index.html', './manifest.webmanifest', './favicon.svg'];
  for (const entry of fs.readdirSync(distDir)) {
    if (entry.endsWith('.wasm') || entry.endsWith('.js') || entry.endsWith('.css')) {
      if (entry !== 'sw.js') assets.push(`./${entry}`);
    }
  }
  const sw = fs
    .readFileSync(swPath, 'utf8')
    .replace('__BUILD_ID__', buildId)
    .replace('__PRECACHE_URLS__', JSON.stringify(assets));
  fs.writeFileSync(swPath, sw, 'utf8');
}
