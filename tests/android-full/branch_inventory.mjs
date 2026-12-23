// Inventory the fixed source, independently of the application or the replay.
import ts from "typescript";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const original =
  "docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html";
const out = process.argv[2],
  html = readFileSync(original, "utf8");
assert.equal(
  createHash("sha256").update(html).digest("hex"),
  "91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96",
);
const src = "src/android-v15-full/v15/";
const styles = [...html.matchAll(/<style>([\s\S]*?)<\/style>/g)];
assert.equal(styles.length, 3);
const sheet = readFileSync(src + "phone.css", "utf8");
assert.equal(
  sheet.slice(sheet.indexOf("\n") + 1).trim(),
  styles
    .map((m) => m[1])
    .join("\n")
    .trim(),
);
const phone = readFileSync(src + "phone.mjs", "utf8");
const section = html.match(
  /  <section class="phone"[\s\S]+?\n  <\/section>/,
)[0];
assert.ok(phone.includes(section));
const manifest = JSON.parse(readFileSync(src + "fonts/sources.json", "utf8"));
let faces = 0;
for (const entry of Object.values(manifest)) {
  for (const [filename, digest] of Object.entries(entry.assets)) {
    assert.equal(
      createHash("sha256")
        .update(readFileSync(src + "fonts/" + filename))
        .digest("hex"),
      digest,
    );
    faces++;
  }
}
assert.equal(faces, 12);
console.log("Phone shell, three CSS blocks and 12 local font digests match.");
const start = html.indexOf("<script>") + 8;
const code =
  html.slice(0, start).replace(/[^\n]/g, " ") +
  html.slice(start, html.indexOf("</script>", start));
const file = ts.createSourceFile(
  "v15.js",
  code,
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.JS,
);
assert.equal(file.parseDiagnostics.length, 0);
const rows = [],
  counts = {},
  actions = [],
  pages = [];
function record(n, kind, location, condition, yes = "", no = "") {
  const { line, character } = file.getLineAndCharacterOfPosition(n.getStart());
  rows.push({
    line: line + 1,
    column: character + 1,
    kind,
    location,
    condition,
    yes,
    no,
  });
  counts[kind] = (counts[kind] || 0) + 1;
}
function visit(n, loc) {
  if (ts.isFunctionDeclaration(n)) loc = n.name.getText();
  if (
    ts.isCallExpression(n) &&
    n.expression.getText().endsWith("addEventListener")
  )
    loc = n.arguments[0].getText();
  if (ts.isCaseClause(n) || ts.isDefaultClause(n)) {
    const field = n.parent.parent.expression.getText();
    const tag = n.expression?.text || "default";
    loc = field + " = " + tag;
    if (field === "st.page" && n.expression) pages.push(tag);
    if (field === "act" && n.expression) actions.push(tag);
    record(
      n,
      "分派",
      loc,
      n.expression?.getText() || "default",
      n.statements.map((x) => x.getText()).join(" "),
      "進下一個分支",
    );
  }
  if (ts.isIfStatement(n))
    record(
      n,
      "判斷",
      loc,
      n.expression.getText(),
      n.thenStatement.getText(),
      n.elseStatement?.getText() || "繼續",
    );
  if (ts.isConditionalExpression(n))
    record(
      n,
      "二選一",
      loc,
      n.condition.getText(),
      n.whenTrue.getText(),
      n.whenFalse.getText(),
    );
  if (ts.isBinaryExpression(n)) {
    const op = n.operatorToken.getText();
    if (["&&", "||", "??", "??=", "&&=", "||="].includes(op))
      record(n, "短路 " + op, loc, n.left.getText(), n.right.getText());
  }
  if (ts.isOptionalChain(n) && n.questionDotToken)
    record(
      n,
      "可選存取",
      loc,
      n.expression.getText(),
      n.getText(),
      "undefined",
    );
  if (
    ts.isCallExpression(n) &&
    ts.isPropertyAccessExpression(n.expression) &&
    ["filter", "find", "findIndex", "some", "every", "sort"].includes(
      n.expression.name.text,
    )
  )
    record(
      n,
      "集合 " + n.expression.name.text,
      loc,
      n.arguments[0]?.getText() || "預設",
    );
  ts.forEachChild(n, (c) => visit(c, loc));
}
visit(file, "初始化");
assert.equal(pages.length, 21);
const text = (v) =>
  v
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll("|", "&#124;")
    .replaceAll("`", "&#96;")
    .replace(/\s+/g, " ");
mkdirSync(out, { recursive: true });
const branch = [
  "# v15 HTML 條件逐筆索引",
  "",
  "以原件行、欄連回完整語句。短路運算的右式只在左側滿足運算子條件時執行。集合列列出每筆資料的判準。這是靜態清查，不能推算動態覆蓋率。完整條件與兩側原文見 [JSON](branches.json)。",
  "",
  "|原件|位置|類別|判斷式|",
  "|---|---|---|---|",
];
for (const r of rows)
  branch.push(
    `|[${r.line} · ${r.column}](../../../${original}#L${r.line})|${text(r.location)}|${text(r.kind)}|${text(r.condition)}|`,
  );
writeFileSync(out + "/BRANCHES.md", branch.join("\n") + "\n");
writeFileSync(
  out + "/branches.json",
  JSON.stringify({ original, counts, pages, actions, rows }, null, 2) + "\n",
);
console.log(pages.length, actions.length, rows.length, counts);
