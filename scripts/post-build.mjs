import fs from 'node:fs';
import path from 'node:path';

const distDir = path.resolve(process.env.TRUNK_STAGING_DIR || 'dist');
const basePrefix = (process.env.BASE_PATH || '').replace(/\/+$/, '');
const startUrl = `${basePrefix}/`;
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

const manifestPath = path.join(distDir, 'manifest.webmanifest');
const manifest = {
  name: 'Habit',
  short_name: 'Habit',
  description: 'Personal habit tracker — Sport, Coding, Reading, Journal',
  theme_color: '#22c55e',
  background_color: '#0f172a',
  id: startUrl,
  display: 'standalone',
  display_override: ['standalone'],
  orientation: 'portrait',
  start_url: startUrl,
  scope: startUrl,
  icons: [
    { src: `${basePrefix}/icons/192.png`, sizes: '192x192', type: 'image/png' },
    { src: `${basePrefix}/icons/512.png`, sizes: '512x512', type: 'image/png' },
    {
      src: `${basePrefix}/icons/maskable.png`,
      sizes: '512x512',
      type: 'image/png',
      purpose: 'maskable'
    }
  ]
};
fs.writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`, 'utf8');

const indexHtml = path.join(distDir, 'index.html');
if (fs.existsSync(indexHtml)) {
  let html = fs.readFileSync(indexHtml, 'utf8');
  html = html
    .replaceAll('href="favicon.svg"', `href="${basePrefix}/favicon.svg"`)
    .replaceAll('href="manifest.webmanifest"', `href="${basePrefix}/manifest.webmanifest"`)
    .replaceAll('href="apple-touch-icon.png"', `href="${basePrefix}/apple-touch-icon.png"`)
    .replaceAll('href="icons/192.png"', `href="${basePrefix}/icons/192.png"`)
    .replaceAll('href="icons/512.png"', `href="${basePrefix}/icons/512.png"`);
  fs.writeFileSync(indexHtml, html, 'utf8');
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
  const assets = [
    `${basePrefix}/`,
    `${basePrefix}/index.html`,
    `${basePrefix}/manifest.webmanifest`,
    `${basePrefix}/favicon.svg`,
    `${basePrefix}/push-sw.js`
  ];
  for (const entry of fs.readdirSync(distDir)) {
    if (entry.endsWith('.wasm') || entry.endsWith('.js') || entry.endsWith('.css')) {
      if (entry !== 'sw.js' && entry !== 'push-sw.js') assets.push(`${basePrefix}/${entry}`);
    }
  }
  const sw = fs
    .readFileSync(swPath, 'utf8')
    .replaceAll('__BUILD_ID__', buildId)
    .replaceAll('__BASE_PREFIX__', basePrefix)
    .replace('__PRECACHE_URLS__', JSON.stringify(assets));
  fs.writeFileSync(swPath, sw, 'utf8');
}
