#!/usr/bin/env node
"use strict";

const https = require("https");
const http = require("http");
const fs = require("fs");
const path = require("path");
const os = require("os");
const zlib = require("zlib");

const VERSION = require("../package.json").version;
const REPO = "klic-co-kr/Klic-Harness";
const BIN_DIR = path.join(os.homedir(), ".klic-harness", "bin");

function getPlatformTarget() {
  const platform = os.platform();
  const arch = os.arch();

  const map = {
    darwin: { arm64: "gido-darwin-arm64", x64: "gido-darwin-x64" },
    linux: { arm64: "gido-linux-arm64", x64: "gido-linux-x64" },
    win32: { x64: "gido-windows-x64.exe" },
  };

  const target = map[platform]?.[arch];
  if (!target) {
    console.warn(
      `Unsupported platform: ${platform}-${arch}. Skipping binary download.`
    );
    return null;
  }
  return target;
}

function download(url, dest) {
  return new Promise((resolve, reject) => {
    const follow = (u) => {
      const mod = u.startsWith("https") ? https : http;
      mod
        .get(u, { headers: { "User-Agent": "klic-harness-installer" } }, (res) => {
          if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
            follow(res.headers.location);
            return;
          }
          if (res.statusCode !== 200) {
            reject(new Error(`HTTP ${res.statusCode} for ${u}`));
            return;
          }

          const stream = fs.createWriteStream(dest);
          res.pipe(stream);
          stream.on("finish", () => {
            stream.close();
            resolve();
          });
          stream.on("error", reject);
        })
        .on("error", reject);
    };
    follow(url);
  });
}

async function main() {
  const target = getPlatformTarget();
  if (!target) return;

  const ext = os.platform() === "win32" ? ".exe" : "";
  const binPath = path.join(BIN_DIR, `gido${ext}`);

  // Skip if already exists
  if (fs.existsSync(binPath)) {
    return;
  }

  console.log(`Downloading GIDO binary: ${target}`);

  fs.mkdirSync(BIN_DIR, { recursive: true });

  const url = `https://github.com/${REPO}/releases/download/v${VERSION}/${target}`;

  try {
    await download(url, binPath);

    // Make executable (Unix)
    if (os.platform() !== "win32") {
      fs.chmodSync(binPath, 0o755);
    }

    console.log(`Installed: ${binPath}`);
  } catch (err) {
    // Binary not found in release yet — non-fatal for dev
    console.warn(
      `Binary download failed (this is OK during development): ${err.message}`
    );
    console.warn(
      `Build from source: cd GIDO && cargo build --release`
    );
  }
}

main().catch((err) => {
  console.error("Binary download error:", err.message);
  // Non-fatal — don't exit with error
});
