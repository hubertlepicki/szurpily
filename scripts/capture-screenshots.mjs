import assert from "node:assert/strict"
import { mkdir, writeFile } from "node:fs/promises"
import { fileURLToPath } from "node:url"
import { chromium } from "playwright"
import { preview } from "vite"

const root = fileURLToPath(new URL("../", import.meta.url))
const output = new URL("../artifacts/screenshots/", import.meta.url)
const suite = [
  ["modern", "01-modern-birdseye.png"],
  ["morph", "02-mid-morph.png"],
  ["market", "03-targowisko-market.png"],
  ["dialogue", "04-npc-dialogue.png"],
  ["podgrodzie", "05-podgrodzie-homesteads.png"],
  ["bridge", "06-bridge-and-approach.png"],
  ["hillfort", "07-hillfort-ramparts-soldiers.png"],
]
const jobs = process.argv.length > 2
  ? process.argv.slice(2).map((scene) => ({ scene, file: `${scene}.png` }))
  : suite.map(([scene, file]) => ({ scene, file }))

async function capture(browser, origin, scene, file) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } })
  try {
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    page.on("console", message => {
      if (message.type() === "error" || /(?:WebGL|GL_).*?(?:error|invalid|context lost|failed)/i.test(message.text())) {
        errors.push(message.text())
      }
    })
    await page.addInitScript(() => {
      for (const event of ["webglcontextcreationerror", "webglcontextlost"]) {
        document.addEventListener(event, e => console.error(event, e.statusMessage), true)
      }
    })
    await page.goto(new URL(`?scene=${encodeURIComponent(scene)}`, origin).href)
    await page.waitForFunction(() => window.__SZURPILY_READY__ || document.querySelector('[role="alert"]'))
    assert.deepEqual(errors, [], `Startup errors for ${scene}: ${errors.join("\n")}`)
    assert.equal(await page.evaluate(() => window.__SZURPILY_DEBUG__?.scene), scene, "Unknown or unready preset")
    await page.evaluate(async () => {
      for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame)
    })
    const png = await page.screenshot()
    const glStatus = await page.evaluate(() => {
      const canvas = document.getElementById("renderCanvas")
      const gl = canvas.getContext("webgl2") ?? canvas.getContext("webgl")
      return gl && !gl.isContextLost() ? gl.getError() : "Missing or lost WebGL context"
    })
    assert.equal(glStatus, 0, `WebGL error for ${scene}`)
    assert.deepEqual(errors, [], `Render errors for ${scene}: ${errors.join("\n")}`)
    await writeFile(new URL(file, output), png)
    console.log(`${scene}: artifacts/screenshots/${file} (1280×720, zero errors)`)
  } finally {
    await page.close()
  }
}

await mkdir(output, { recursive: true })
const server = await preview({ root, preview: { host: "127.0.0.1", port: 0 } })
let browser
try {
  browser = await chromium.launch({
    args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
  })
  for (const job of jobs) await capture(browser, server.resolvedUrls.local[0], job.scene, job.file)
} finally {
  try {
    await browser?.close()
  } finally {
    await server.close()
  }
}
