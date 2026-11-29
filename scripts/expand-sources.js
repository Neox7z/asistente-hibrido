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
    console.log("extracted tar sources (" + tarParts.length + " parts)");
  } catch (e) {
    console.error("tar extract failed", e.message);
    process.exit(1);
  }
}

const iconsDir = path.join(root, "src-tauri", "icons");
fs.mkdirSync(iconsDir, { recursive: true });
const buf = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAYAAABzenr0AAAANElEQVR42u3OMQEAAAjDMMC/52ECvhBI0N3RAilSpEiRIkWKFClSpEiRIkWKFClSpEiRIkX6D4gAAQD0AJq5AAAAAElFTkSuQmCC",
  "base64"
);
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.png", "icon.ico", "icon.icns"]) {
  fs.writeFileSync(path.join(iconsDir, name), buf);
}
console.log("icons ok");

const need = [
  "src/index.html",
  "src/main.js",
  "src/styles.css",
  "src-tauri/src/llm.rs",
  "src-tauri/src/tools/files.rs",
];
for (const rel of need) {
  const p = path.join(root, rel);
  if (!fs.existsSync(p)) {
    console.error("MISSING after expand:", rel);
    process.exit(1);
  }
  console.log("ok", rel, fs.statSync(p).size);
}
console.log("expand done");
