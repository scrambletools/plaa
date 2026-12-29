// Draws Google Play's icon and banner: node graphics.js, with Playwright.
const { chromium } = require('playwright');
const path = require('path');

const root = path.resolve(__dirname, '../../..');
const out = path.join(__dirname, 'en-US/graphics');
const icon = `file://${root}/data/icons/hicolor/scalable/apps/run.plaa.svg`;
const font = `file://${root}/site/RobotoFlex.ttf`;

const banner = `<style>
  @font-face { font-family: Flex; src: url('${font}'); font-weight: 100 1000; font-stretch: 25% 151%; }
  body { margin: 0; width: 1024px; height: 500px; overflow: hidden; background: #18120b;
    font-family: Flex; color: #ede0d4; position: relative; }
  img { position: absolute; right: 62px; top: 50px; width: 400px; }
  div { position: absolute; left: 80px; top: 50%; transform: translateY(-50%); }
  h1 { font-size: 150px; line-height: 1; margin: 0 0 20px; font-weight: 700; font-stretch: 110%; }
  p { font-size: 38px; line-height: 1.3; margin: 0; color: #f5bc6f; }
</style><div><h1>plaa</h1><p>Play, trim, export<br>and record</p></div><img src="${icon}">`;
const square = `<style>body { margin: 0; background: #fff; }
  img { display: block; width: 432px; margin: 40px; }</style><img src="${icon}">`;

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  for (const [name, html, width, height] of [['banner', banner, 1024, 500], ['icon', square, 512, 512]]) {
    await page.setViewportSize({ width, height });
    // From a file, which may show the others.
    const file = path.join(out, `${name}.html`);
    require('fs').writeFileSync(file, html);
    await page.goto(`file://${file}`);
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: path.join(out, `${name}.png`) });
    require('fs').unlinkSync(file);
  }
  await browser.close();
})();
