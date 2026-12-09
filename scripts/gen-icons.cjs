// Genera iconos PNG provisionales (circulo morado sobre crema) rasterizando un SVG con Playwright.
// Uso: node scripts/gen-icons.cjs
const { chromium } = require("playwright");
const path = require("path");
const OUT = path.join(__dirname, "..", "web", "public", "icons");

const svg = (r) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0 0 100 100">` +
  `<rect width="100" height="100" fill="#f8f4ea"/><circle cx="50" cy="50" r="${r}" fill="#7a4b78"/></svg>`;

(async () => {
  const browser = await chromium.launch();
  const jobs = [
    ["placeholder-192.png", 192, 38],
    ["placeholder-512.png", 512, 38],
    ["placeholder-maskable-512.png", 512, 28], // dentro de la zona segura (80 %)
  ];
  for (const [name, size, r] of jobs) {
    const page = await browser.newPage({ viewport: { width: size, height: size } });
    await page.setContent(`<body style="margin:0">${svg(r)}</body>`);
    await page.screenshot({ path: path.join(OUT, name) });
    await page.close();
  }
  await browser.close();
})();
