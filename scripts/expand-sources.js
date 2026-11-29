#!/usr/bin/env node
const fs = require("fs");
const path = require("path");
const { execSync } = require("child_process");
const root = path.join(__dirname, "..");
const partsDir = path.join(__dirname, "parts");

const tarParts = [];
let i = 0;
while (fs.existsSync(path.join(partsDir, `tar.${i}.b64`))) {
  tarParts.push(fs.readFileSync(path.join(partsDir, `tar.${i}.b64`), "utf8").trim());
  i++;
}
if (tarParts.length) {
  const b64 = tarParts.join("");
  const buf = Buffer.from(b64, "base64");
  const tarPath = path.join(__dirname, "sources.tar.gz");
  fs.writeFileSync(tarPath, buf);
  try {
    execSync(`tar -xzf "${tarPath}" -C "${root}"`, { stdio: "inherit" });
    console.log("extracted tar sources");
  } catch (e) {
    console.error("tar extract failed", e.message);
  }
}

const mapping = {
  "styles": "src/styles.css",
  "mainjs": "src/main.js",
  "llm": "src-tauri/src/llm.rs",
  "files": "src-tauri/src/tools/files.rs",
};
if (fs.existsSync(partsDir)) {
  for (const [key, rel] of Object.entries(mapping)) {
    let j = 0, b64 = "";
    while (fs.existsSync(path.join(partsDir, `${key}.${j}.b64`))) {
      b64 += fs.readFileSync(path.join(partsDir, `${key}.${j}.b64`), "utf8").trim();
      j++;
    }
    if (b64) {
      const out = path.join(root, rel);
      fs.mkdirSync(path.dirname(out), { recursive: true });
      fs.writeFileSync(out, Buffer.from(b64, "base64"));
      console.log("parts wrote", rel);
    }
  }
}

const iconsDir = path.join(root, "src-tauri", "icons");
fs.mkdirSync(iconsDir, { recursive: true });
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.ico", "icon.icns"]) {
  fs.writeFileSync(path.join(iconsDir, name), png);
}
console.log("done");
