.PHONY: build-skills clean-skills help

# Build GIDO skills from commands directory
build-skills:
	@echo "🔨 Building GIDO skills..."
	@./build-skills.sh

# Clean copied skill files (keeps original skill files)
clean-skills:
	@echo "🧹 Cleaning copied skills..."
	@find skills -name "*.md" -type f -exec sh -c 'file="$$(realpath "$$1")"; [ "$$(dirname "$$file")" = "$$(dirname "$$1")" ] && rm "$$1"' _ {} \; 2>/dev/null || true
	@rm -rf skills/chobo/*.md 2>/dev/null || true
	@echo "✅ Clean complete"

# Show help
help:
	@echo "GIDO Plugin Build Commands:"
	@echo ""
	@echo "  make build-skills  - Copy commands/ to skills/ for Claude Code discovery"
	@echo "  make clean-skills  - Remove copied skill files"
	@echo "  make help         - Show this help message"
	@echo ""
	@echo "After modifying commands/ directory, run:"
	@echo "  1. make build-skills"
	@echo "  2. git add commands/ skills/"
	@echo "  3. git commit -m 'feat: update skills'"
