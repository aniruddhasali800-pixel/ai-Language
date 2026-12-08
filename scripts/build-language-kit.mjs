#!/usr/bin/env node

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, "..");
const OUT_ZIP = path.join(REPO_ROOT, "dist", "sali-language-kit.zip");

const FORBIDDEN_PATTERNS = [
  /^demo\//i,
  /^demo-language\//i,
  /(^|\/)node_modules(\/|$)/i,
  /(^|\/)\.next(\/|$)/i,
  /(^|\/)target(\/|$)/i,
  /(^|\/)\.env(\.|$)/i,
  /^sali\/templates\//i,
  /^sali\/compiler\//i,
  /\.exe$/i,
  /\.tgz$/i,
];

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i += 1) {
    c ^= buf[i];
    for (let k = 0; k < 8; k += 1) {
      c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function dosDateTime(date) {
  const year = Math.max(1980, date.getFullYear());
  const dosTime =
    ((date.getHours() & 0x1f) << 11) |
    ((date.getMinutes() & 0x3f) << 5) |
    ((date.getSeconds() >> 1) & 0x1f);
  const dosDate =
    (((year - 1980) & 0x7f) << 9) |
    (((date.getMonth() + 1) & 0x0f) << 5) |
    (date.getDate() & 0x1f);
  return { dosTime, dosDate };
}

function buildZip(entries) {
  const localParts = [];
  const centralParts = [];
  let offset = 0;

  for (const entry of entries) {
    const nameBuf = Buffer.from(entry.zipPath, "utf8");
    const rawBuf = entry.data;
    const compressed = zlib.deflateRawSync(rawBuf);
    const useDeflate = compressed.length < rawBuf.length;
    const payload = useDeflate ? compressed : rawBuf;
    const method = useDeflate ? 8 : 0;
    const crc = crc32(rawBuf);
    const { dosTime, dosDate } = dosDateTime(entry.mtime);

    const localHeader = Buffer.alloc(30);
    localHeader.writeUInt32LE(0x04034b50, 0);
    localHeader.writeUInt16LE(20, 4);
    localHeader.writeUInt16LE(0x0800, 6); // UTF-8 filename flag
    localHeader.writeUInt16LE(method, 8);
    localHeader.writeUInt16LE(dosTime, 10);
    localHeader.writeUInt16LE(dosDate, 12);
    localHeader.writeUInt32LE(crc, 14);
    localHeader.writeUInt32LE(payload.length, 18);
    localHeader.writeUInt32LE(rawBuf.length, 22);
    localHeader.writeUInt16LE(nameBuf.length, 26);
    localHeader.writeUInt16LE(0, 28);

    localParts.push(localHeader, nameBuf, payload);

    const centralHeader = Buffer.alloc(46);
    centralHeader.writeUInt32LE(0x02014b50, 0);
    centralHeader.writeUInt16LE(20, 4);
    centralHeader.writeUInt16LE(20, 6);
    centralHeader.writeUInt16LE(0x0800, 8);
    centralHeader.writeUInt16LE(method, 10);
    centralHeader.writeUInt16LE(dosTime, 12);
    centralHeader.writeUInt16LE(dosDate, 14);
    centralHeader.writeUInt32LE(crc, 16);
    centralHeader.writeUInt32LE(payload.length, 20);
    centralHeader.writeUInt32LE(rawBuf.length, 24);
    centralHeader.writeUInt16LE(nameBuf.length, 28);
    centralHeader.writeUInt16LE(0, 30);
    centralHeader.writeUInt16LE(0, 32);
    centralHeader.writeUInt16LE(0, 34);
    centralHeader.writeUInt16LE(0, 36);
    centralHeader.writeUInt32LE(0, 38);
    centralHeader.writeUInt32LE(offset, 42);

    centralParts.push(centralHeader, nameBuf);
    offset += localHeader.length + nameBuf.length + payload.length;
  }

  const centralBuf = Buffer.concat(centralParts);
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(0, 4);
  eocd.writeUInt16LE(0, 6);
  eocd.writeUInt16LE(entries.length, 8);
  eocd.writeUInt16LE(entries.length, 10);
  eocd.writeUInt32LE(centralBuf.length, 12);
  eocd.writeUInt32LE(offset, 16);
  eocd.writeUInt16LE(0, 20);

  return Buffer.concat([...localParts, centralBuf, eocd]);
}

function collectLanguageFiles() {
  const specs = [
    // Rust compiler source and Cargo manifests
    { src: "compiler/Cargo.toml", zip: "compiler/Cargo.toml" },
    { src: "compiler/Cargo.lock", zip: "compiler/Cargo.lock" },
    ...fs
      .readdirSync(path.join(REPO_ROOT, "compiler", "src"))
      .sort()
      .map((f) => ({ src: `compiler/src/${f}`, zip: `compiler/src/${f}` })),

    // Node.js Sali CLI and preserved One CLI
    { src: "sali/package.json", zip: "sali/package.json" },
    { src: "sali/bin/sali.js", zip: "sali/bin/sali.js" },
    { src: "sali/README.md", zip: "sali/README.md" },
    { src: "cli/package.json", zip: "cli/package.json" },
    { src: "cli/bin/one.js", zip: "cli/bin/one.js" },

    // Language spec and docs
    { src: "docs/KIT_README.md", zip: "README.md" },
    { src: "docs/KIT_RUN.md", zip: "run.md" },
    { src: "docs/language-spec.md", zip: "docs/language-spec.md" },
    { src: "PRD.md", zip: "PRD.md" },
    { src: "readable-ui-language-prd.md", zip: "readable-ui-language-prd.md" },
    { src: "learn.md", zip: "learn.md" },

    // Portable setup, build, and ZIP recreation scripts
    { src: "scripts/setup.ps1", zip: "scripts/setup.ps1" },
    { src: "scripts/setup.sh", zip: "scripts/setup.sh" },
    { src: "scripts/build-language-kit.mjs", zip: "scripts/build-language-kit.mjs" },

    // Small .si and .one examples
    { src: "examples/hello.si", zip: "examples/hello.si" },
    { src: "examples/components/Border.one", zip: "examples/components/Border.one" },
    { src: "examples/pages/Home.one", zip: "examples/pages/Home.one" },
  ];

  const entries = [];
  for (const item of specs) {
    for (const pat of FORBIDDEN_PATTERNS) {
      if (pat.test(item.zip) || pat.test(item.src)) {
        throw new Error(`Refusing to include forbidden path in language kit: ${item.zip}`);
      }
    }
    const absPath = path.join(REPO_ROOT, item.src);
    if (!fs.existsSync(absPath)) {
      throw new Error(`Missing required language kit source file: ${item.src}`);
    }
    const stat = fs.statSync(absPath);
    entries.push({
      zipPath: item.zip,
      data: fs.readFileSync(absPath),
      mtime: stat.mtime,
    });
  }
  return entries;
}

function main() {
  const entries = collectLanguageFiles();
  const zipBuf = buildZip(entries);
  fs.mkdirSync(path.dirname(OUT_ZIP), { recursive: true });
  fs.writeFileSync(OUT_ZIP, zipBuf);

  console.log(`Created ${path.relative(REPO_ROOT, OUT_ZIP)} (${zipBuf.length} bytes, ${entries.length} files):`);
  for (const e of entries) {
    console.log(`  - ${e.zipPath}`);
  }
}

main();
