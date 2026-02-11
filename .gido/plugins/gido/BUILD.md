# GIDO Plugin Build

This plugin uses a split structure where command definitions are in `commands/` but need to be copied to `skills/` for Claude Code discovery.

## Directory Structure

```
.gido/plugins/gido/
├── commands/          # Source of truth for command definitions
│   ├── analyze:*.md   # Analysis commands
│   ├── check:*.md     # Check/validation commands
│   ├── code:*.md      # Code generation/fix commands
│   ├── chobo/         # Chobo PDCA commands
│   └── ...
├── skills/            # Claude Code discovers skills here
│   ├── analyze:*.md   # Copied from commands/ (via build)
│   ├── check:*.md
│   └── ...
├── agents/            # GIDO agent definitions
├── templates/         # Spec templates
└── build-skills.sh    # Build script
```

## Why Two Directories?

Claude Code discovers skills in the `skills/` directory, but we organize source definitions in `commands/` for:
1. Clear separation of concerns
2. Better organization by functional category
3. Ability to add metadata without cluttering skill frontmatter

## Build Process

### Quick Build

```bash
cd .gido/plugins/gido
./build-skills.sh
```

### Using Make

```bash
cd .gido/plugins/gido
make build-skills
```

## Workflow

### Recommended: Use Git Hooks (Auto-sync)

```bash
# Install once
cd .gido/plugins/gido
./install-hooks.sh
```

Now just edit and commit - hooks auto-sync:
```bash
# Edit commands/
git add commands/
git commit -m "feat: update command xyz"
# ↑ skills/ auto-synced and added to commit automatically
```

### Manual: Run Build Script

```bash
# Edit source files in commands/
./build-skills.sh

# Commit both
git add commands/ skills/
git commit -m "feat: update command xyz"
```

## Distribution

For package distribution, include:
- `commands/` - Source definitions
- `skills/` - Built/copied files (run build before packaging)
- `agents/` - Agent definitions
- `templates/` - Spec templates

## CI/CD Integration

Add to your CI pipeline:

```yaml
# .github/workflows/plugin.yml
- name: Build GIDO Skills
  run: |
    cd .gido/plugins/gido
    ./build-skills.sh
```

## Troubleshooting

### Skills not showing in Claude Code

1. Run build script: `./build-skills.sh`
2. Restart Claude Code
3. Check skill files exist: `ls skills/*.md`

### Build script fails

- Ensure bash is available: `which bash`
- Check permissions: `chmod +x build-skills.sh`
- Verify paths are correct

### Files out of sync

- `commands/` is the source of truth
- Re-run build: `make clean-skills build-skills`
- Always build after modifying commands/
