#!/usr/bin/env node
"use strict";

const { spawn, execSync } = require("child_process");
const path = require("path");
const fs = require("fs");
const os = require("os");

const args = process.argv.slice(2);
const command = args[0];

const VERSION = require("../package.json").version;
const BIN_DIR = path.join(os.homedir(), ".klic-harness", "bin");

function getBinaryPath() {
  const ext = os.platform() === "win32" ? ".exe" : "";
  return path.join(BIN_DIR, `gido${ext}`);
}

function ensureBinary() {
  const bin = getBinaryPath();
  if (!fs.existsSync(bin)) {
    console.error(
      "GIDO binary not found. Run `npx klic-harness install` or reinstall the package."
    );
    console.error(
      "Expected location: " + bin
    );
    process.exit(1);
  }
  return bin;
}

function runGido(gidoArgs) {
  const bin = ensureBinary();
  const child = spawn(bin, gidoArgs, { stdio: "inherit" });
  child.on("exit", (code) => process.exit(code || 0));
}

function initProject(targetPath) {
  const dest = path.resolve(targetPath || ".");
  console.log(`Initializing GIDO project at ${dest}`);

  // Create .gido directory structure
  const gidoDir = path.join(dest, ".gido");
  const dirs = [
    path.join(gidoDir, "specs"),
    path.join(gidoDir, "config"),
    path.join(gidoDir, "mappings"),
    path.join(gidoDir, "data"),
  ];
  dirs.forEach((d) => {
    fs.mkdirSync(d, { recursive: true });
    console.log(`  Created ${path.relative(dest, d)}`);
  });

  // Copy constitution.toml
  const pluginConfig = path.join(
    __dirname,
    "..",
    "plugin",
    "config",
    "constitution.toml"
  );
  if (fs.existsSync(pluginConfig)) {
    const destConfig = path.join(gidoDir, "config", "constitution.toml");
    if (!fs.existsSync(destConfig)) {
      fs.copyFileSync(pluginConfig, destConfig);
      console.log("  Created config/constitution.toml");
    } else {
      console.log("  config/constitution.toml already exists, skipped");
    }
  }

  // Install Claude Code plugin files
  installPlugin(dest);
}

function installPlugin(projectPath) {
  const dest = projectPath || process.cwd();
  const pluginDir = path.join(__dirname, "..", "plugin");

  // Copy skills
  const skillsDir = path.join(dest, ".claude", "skills", "gido");
  copyDir(path.join(pluginDir, "skills"), skillsDir);
  console.log("  Installed skills to .claude/skills/gido/");

  // Copy commands
  const commandsDir = path.join(dest, ".claude", "commands", "gido");
  copyDir(path.join(pluginDir, "commands"), commandsDir);
  console.log("  Installed commands to .claude/commands/gido/");

  // Copy agents
  const agentsDir = path.join(dest, ".claude", "agents");
  copyDir(path.join(pluginDir, "agents"), agentsDir);
  console.log("  Installed agents to .claude/agents/");

  // Copy rules
  const rulesDir = path.join(dest, ".claude", "rules");
  copyDir(path.join(pluginDir, "rules"), rulesDir);
  console.log("  Installed rules to .claude/rules/");

  // Copy .claude-plugin
  const claudePluginDir = path.join(dest, ".claude-plugin");
  copyDir(path.join(pluginDir, ".claude-plugin"), claudePluginDir);
  console.log("  Installed .claude-plugin/");

  console.log("\nGIDO plugin installed successfully!");
}

function copyDir(src, dest) {
  if (!fs.existsSync(src)) return;
  fs.mkdirSync(dest, { recursive: true });

  const entries = fs.readdirSync(src, { withFileTypes: true });
  for (const entry of entries) {
    const srcPath = path.join(src, entry.name);
    const destPath = path.join(dest, entry.name);

    if (entry.isDirectory()) {
      copyDir(srcPath, destPath);
    } else {
      fs.copyFileSync(srcPath, destPath);
    }
  }
}

// Main
switch (command) {
  case "--version":
  case "-v":
    console.log(`klic-harness v${VERSION}`);
    break;

  case "init":
    initProject(args[1]);
    break;

  case "install":
    installPlugin(args[1]);
    break;

  case undefined:
  case "--help":
  case "-h":
    console.log(`klic-harness v${VERSION} — GIDO Spec-Driven Development`);
    console.log("");
    console.log("Usage:");
    console.log("  npx klic-harness              Run GIDO CLI");
    console.log("  npx klic-harness init [path]   Initialize project (.gido/ + plugin)");
    console.log("  npx klic-harness install [path] Install Claude Code plugin only");
    console.log("  npx klic-harness --version     Show version");
    break;

  default:
    // Pass through to gido binary
    runGido(args);
    break;
}
