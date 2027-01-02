const { chromium } = require('playwright');
const path = require('path');

const root = path.resolve(__dirname, '../../..');
const taglines = require('./taglines.json');
const icon = `file://${root}/data/icons/hicolor/scalable/apps/run.plaa.svg`;
const font = `file://${root}/site/RobotoFlex.ttf`;

const cjk = { 'zh-CN': 'Noto Sans CJK SC', 'zh-TW': 'Noto Sans CJK TC', 'ko-KR': 'Noto Sans CJK KR' };

const banner = (language, tagline) => `<style>
  @font-face { font-family: Flex; src: url('${font}'); font-weight: 100 1000; font-stretch: 25% 151%; }
  body { margin: 0; width: 1024px; height: 500px; overflow: hidden; background: #18120b;
    font-family: Flex, 'Noto Sans', ${cjk[language] || 'Noto Sans CJK JP'},
    'Noto Sans Hebrew', 'Noto Sans Arabic', 'Noto Sans Bengali', 'Noto Sans Devanagari', 'Noto Sans Tamil', 'Noto Sans Thai'; color: #ede0d4; position: relative; }
  img { position: absolute; right: 62px; top: 50px; width: 400px; }
  div { position: absolute; left: 80px; top: 50%; transform: translateY(-50%); }
  h1 { font-size: 150px; line-height: 1; margin: 0 0 20px; font-weight: 700; font-stretch: 110%; }
  p { font-size: 38px; white-space: pre; line-height: 1.3; margin: 0; color: #f5bc6f; }
</style><div lang="${language}"><h1>plaa</h1><p dir="auto">${tagline}</p></div><img src="${icon}">`;
const square = `<style>body { margin: 0; background: #fff; }
  img { display: block; width: 432px; margin: 40px; }</style><img src="${icon}">`;

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const save = async (file, html, width, height) => {
    const source = path.join(__dirname, 'page.html');
    require('fs').mkdirSync(path.dirname(file), { recursive: true });
    require('fs').writeFileSync(source, html);
    await page.setViewportSize({ width, height });
    await page.goto(`file://${source}`);
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: file });
    require('fs').unlinkSync(source);
  };
  await save(path.join(__dirname, 'en-US/images/icon.png'), square, 512, 512);
  for (const [language, tagline] of Object.entries(taglines))
    await save(path.join(__dirname, language, 'images/featureGraphic.png'), banner(language, tagline), 1024, 500);
  await browser.close();
})();
