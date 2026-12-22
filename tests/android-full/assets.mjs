// Inspect the actual APK library. Ignore stale intermediates only if absent in that library.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { brotliDecompressSync } from "node:zlib";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const [cache, binary, web] = process.argv.slice(2);
const lib = readFileSync(binary);
const embedded = readdirSync(cache)
  .map((name) => readFileSync(join(cache, name)))
  .filter((bytes) => lib.includes(bytes))
  .map((bytes) => brotliDecompressSync(bytes));
const files = [
  "index.html",
  ...readdirSync(join(web, "assets")).map((name) => "assets/" + name),
];
assert.equal(embedded.length, files.length);
function normalize(html) {
  return html
    .toString()
    .replace("<!DOCTYPE html><html", "<!doctype html>\n<html")
    .replace('<html lang="en"><head>', '<html lang="en">\n  <head>')
    .replaceAll('crossorigin=""', "crossorigin")
    .replaceAll(" />", ">")
    .replace(/>\s+</g, "><")
    .trim();
}
for (const file of files) {
  const expected = readFileSync(join(web, file));
  const matches = embedded.filter((bytes) =>
    file === "index.html"
      ? normalize(bytes) === normalize(expected)
      : bytes.equals(expected),
  );
  assert.equal(matches.length, 1, file);
  console.log(file, createHash("sha256").update(matches[0]).digest("hex"));
}
