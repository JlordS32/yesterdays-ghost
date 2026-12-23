const path = require('path')
const { chromium } = require('playwright')

const [page, width, height, out] = process.argv.slice(2)

;(async () => {
  const browser = await chromium.launch()
  const tab = await browser.newPage({ viewport: { width: +width, height: +height } })
  await tab.goto('file://' + path.resolve(__dirname, page))
  await tab.evaluate(() => document.fonts.ready)
  await tab.waitForLoadState('load')
  await tab.screenshot({ path: out, omitBackground: true })
  await browser.close()
})()
