#!/usr/bin/env node
"use strict";

const fs = require("fs");
const path = require("path");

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

function installPlugin(projectPath) {
  const dest = path.resolve(projectPath || process.cwd());
  const pluginDir = path.join(__dirname, "..", "plugin");

  if (!fs.existsSync(pluginDir)) {
    console.error("Plugin directory not found. Reinstall the package.");
    process.exit(1);
  }

  const targets = [
    { src: "skills", dest: ".claude/skills/gido" },
    { src: "commands", dest: ".claude/commands/gido" },
    { src: "agents", dest: ".claude/agents" },
    { src: "rules", dest: ".claude/rules" },
    { src: ".claude-plugin", dest: ".claude-plugin" },
  ];

  for (const t of targets) {
    const src = path.join(pluginDir, t.src);
    const dst = path.join(dest, t.dest);
    copyDir(src, dst);
    console.log(`  Installed ${t.src} -> ${t.dest}`);
  }

  console.log("\nGIDO Claude Code plugin installed successfully!");
}

const target = process.argv[2];
installPlugin(target);
