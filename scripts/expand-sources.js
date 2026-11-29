#!/usr/bin/env node
const fs = require("fs");
const path = require("path");

const root = path.join(__dirname, "..");
const partsDir = path.join(__dirname, "parts");
const mapping = {
  "styles": "src/styles.css",
  "mainjs": "src/main.js",
  "llm": "src-tauri/src/llm.rs",
  "files": "src-tauri/src/tools/files.rs",
};

for (const name of fs.readdirSync(__dirname)) {
  if (name.startsWith("source-bundle") && name.endsWith(".json")) {
    const bundle = JSON.parse(fs.readFileSync(path.join(__dirname, name), "utf8"));
    for (const [rel, b64] of Object.entries(bundle)) {
      const out = path.join(root, rel);
      fs.mkdirSync(path.dirname(out), { recursive: true });
      fs.writeFileSync(out, Buffer.from(b64, "base64"));
      console.log("bundle wrote", rel);
    }
  }
}

if (fs.existsSync(partsDir)) {
  for (const [key, rel] of Object.entries(mapping)) {
    let i = 0;
    let b64 = "";
    while (true) {
      const p = path.join(partsDir, `${key}.${i}.b64`);
      if (!fs.existsSync(p)) break;
      b64 += fs.readFileSync(p, "utf8").trim();
      i++;
    }
    if (b64) {
      const out = path.join(root, rel);
      fs.mkdirSync(path.dirname(out), { recursive: true });
      fs.writeFileSync(out, Buffer.from(b64, "base64"));
      console.log("parts wrote", rel, "from", i, "chunks");
    }
  }
}

const iconsDir = path.join(root, "src-tauri", "icons");
fs.mkdirSync(iconsDir, { recursive: true });
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.ico", "icon.icns"]) {
  fs.writeFileSync(path.join(iconsDir, name), png);
}
console.log("icons ok");
