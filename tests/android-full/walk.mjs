import { chromium } from "playwright-core";
import fs from "node:fs";
import readline from "node:readline";
import http from "node:http";
const html = fs.readFileSync(process.argv[2]);
import { createHash } from "node:crypto";
if (
  createHash("sha256").update(html).digest("hex") !==
  "91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96"
)
  throw Error("source");
const server = http
  .createServer((req, res) => {
    res.setHeader("content-type", "text/html;charset=utf-8");
    res.end(html);
  })
  .listen(0, "127.0.0.1");
const browser = await chromium.launch({
  executablePath: "/usr/bin/chromium",
  chromiumSandbox: true,
});
const p = await browser.newPage({ viewport: { width: 390, height: 844 } });
await p.route("**/*", (r) =>
  r.request().url().startsWith("http://127.0.0.1:") ? r.continue() : r.abort(),
);
const start = "http://127.0.0.1:" + server.address().port;
await p.addInitScript(() => {
  window.interactions = [];
  for (const event of ["click", "change"])
    document.addEventListener(
      event,
      (e) => {
        const b = e.target.closest("[data-act],input,summary,textarea,select");
        if (!b) return;
        window.interactions.push([
          event,
          b.dataset.act || b.id || b.tagName,
          (b.innerText || b.type || "").slice(0, 60),
        ]);
      },
      true,
    );
});
await p.goto(start);
let all =
  "button:visible,input:visible,textarea:visible,summary:visible,[role=button]:visible";
const out = process.argv[3] + "/";
fs.mkdirSync(out);
const log = (l) => fs.appendFileSync(out + "ops.txt", l + "\n");
log(browser.version() + " 390x844");
async function show() {
  await p.waitForTimeout(180);
  fs.appendFileSync(
    out + "pages.jsonl",
    JSON.stringify(
      await p
        .locator("[data-page]")
        .first()
        .evaluate((e) => ({
          page: e.dataset.page,
          hits: window.interactions.splice(0),
          actions: [...document.querySelectorAll("[data-act]")].map(
            (b) => b.dataset.act,
          ),
        })),
    ) + "\n",
  );
  let labels = await p
    .locator(all)
    .evaluateAll((els) =>
      els.map(
        (e, i) =>
          i +
          ":" +
          (
            e.innerText ||
            e.getAttribute("aria-label") ||
            e.placeholder ||
            e.type
          )
            .slice(0, 16)
            .replaceAll("\n", ""),
      ),
    );
  console.log(labels.join(" "));
  log(labels.join(" "));
}
await show();
for await (let line of readline.createInterface({ input: process.stdin })) {
  try {
    for (let x of line.split("|")) {
      log(x);
      let [i, ...s] = x.split(" ");
      if (i === "q") {
        await browser.close();
        server.close();
        process.exit();
      } else if (i === "s") await p.selectOption("#v15-story", s[0]);
      else if (i === "r") await p.reload();
      else if (i === "t")
        console.log((await p.locator("body").innerText()).slice(-720));
      else if (i === "c") {
        fs.writeFileSync(
          out + s[0] + ".txt",
          await p.locator("body").innerText(),
        );
        await p.screenshot({ path: out + s[0] + ".png" });
      } else if (s.length)
        await p.locator(all).nth(+i).fill(s.join(" "), { timeout: 1500 });
      else await p.locator(all).nth(+i).click({ timeout: 1500 });
      await p.waitForTimeout(90);
    }
  } catch (e) {
    console.error(e.message.slice(0, 220));
    process.exit(1);
  }
  await show();
}
