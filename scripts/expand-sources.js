#!/usr/bin/env node
const fs = require("fs");
const path = require("path");
const dir = __dirname;
let bundle = {};
for (const name of fs.readdirSync(dir)) {
  if (name.startsWith("source-bundle") && name.endsWith(".json")) {
    Object.assign(bundle, JSON.parse(fs.readFileSync(path.join(dir, name), "utf8")));
  }
}
for (const [rel, b64] of Object.entries(bundle)) {
  const out = path.join(__dirname, "..", rel);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, Buffer.from(b64, "base64"));
  console.log("wrote", rel);
}
const iconsDir = path.join(__dirname, "..", "src-tauri", "icons");
fs.mkdirSync(iconsDir, { recursive: true });
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.ico", "icon.icns"]) {
  fs.writeFileSync(path.join(iconsDir, name), png);
}
console.log("icons ok");
