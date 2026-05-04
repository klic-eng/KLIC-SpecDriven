## Project Structure

```
project/
├── .gido/                           # GIDO core
│   ├── config/                      # Configuration
│   │   ├── constitution.toml        # Development rules
│   │   ├── preferences.toml         # User preferences
│   │   └── quality.toml             # Quality thresholds
│   ├── templates/                   # Spec templates
│   │   ├── spec.md                  # Standard spec
│   │   ├── constitution.md          # Constitution template
│   │   └── tier-{mvp,core,product}/ # Tier-specific templates
│   ├── specs/                       # Project specs
│   │   └── .gitkeep
│   ├── mappings/                    # Spec-to-code mappings
│   ├── plugins/                     # GIDO plugins
│   ├── data/                        # Project data
│   └── web.pid                      # Web server PID
├── .claude/                         # Claude Code integration
│   └── skills/gido/                 # Symlinked skills
├── CLAUDE.md                        # Project guidelines
└── .gitignore                       # Git ignores
```

## GIDO 초기화 중...

✓ .gido/config/constitution.toml 생성
✓ .gido/config/preferences.toml 생성
✓ .gido/templates/ 생성
✓ .gido/specs/ 생성
✓ .gido/mappings/ 생성
✓ CLAUDE.md 생성
✓ .gitignore 생성

## ✨ GIDO 프로젝트 초기화 완료!

### 다음 단계:
1. 스펙 생성:  gido spec new <name>
2. 계획 수립:  gido project plan <spec>
3. 구현:       gido code create <spec>
4. 검증:       gido verify

### 웹 대시보드:
gido web start → http://localhost:5555
```

### Initialize New Project

```bash
gido init ./my-project --name my-project
cd my-project
```

Creates new project directory.

### With Platform Selection

```bash
gido init . --platform claude
```

Sets up for Claude Code only.

### Minimal Template

```bash
gido init . --template minimal
```

Creates minimal structure without extras.

### Global Installation

```bash
gido init . --global
```

Sets up global GIDO configuration in ~/.gido/

## Templates

### Default Template

Standard GIDO setup with:
- Full configuration
- All templates
- Claude Code integration
- Web dashboard

### Minimal Template

Lightweight setup with:
- Basic configuration
- Core templates only
- No web dashboard

### Full Template

Complete setup with:
- All configurations
- All templates
- All integrations
- Examples and demos

## Configuration Files

### constitution.toml

```toml
[project]
name = "my-project"
version = "0.1.0"

[development]
# K-TDD-001: Tests before code
test_first = true
# K-TDD-002: No merge without tests
require_tests = true

[quality]
# Minimum test coverage
min_coverage = 80
# Max complexity
max_complexity = 10
```

### preferences.toml

```toml
[cli]
default_tier = "mvp"
auto_save = true
confirm_destructive = true

[export]
default_format = "html"
output_dir = "docs/"

[editor]
spec_format = "ears"
rfc2119_strict = true
```


Automatically creates symlinks to GIDO skills:

```bash
.claude/skills/gido → .gido/plugins/gido/commands/
```

This makes all GIDO commands available as `/gido:*` skills in Claude Code.

## Web Dashboard

Initialize sets up the web dashboard:

```bash
gido web start
```

Opens at http://localhost:5555 with:
- Spec browser
- Progress tracking
- Quality metrics
- Interactive editor

## Git Integration

Creates `.gitignore`:

```
.gido/web.pid
.gido/data/
.gido/mappings/*.json
.gido/*.pid
```

And recommends:

```
.gido/specs/          # Track specs
.gido/config/          # Track configuration
.gido/templates/       # Track templates
```

## Platform-Specific Setup

### Claude Code

```bash
gido init . --platform claude
```

- Creates skill symlinks
- Sets up hooks
- Configures for Claude Code

### Gemini

```bash
gido init . --platform gemini
```

- Gemini-specific templates
- API configuration
- Model settings

### All Platforms

```bash
gido init . --platform all
```

Sets up for all available platforms.

## Usage Workflow

```mermaid
graph LR
    A[New Project] --> B["gido init ."]
    B --> C["gido spec new feature"]
    C --> D["gido project plan feature"]
    D --> E["gido code create feature"]
    E --> F["gido verify"]
```

## Next Steps

1. **Create Spec**: `gido spec new <name>`
2. **Make Plan**: `gido project plan <spec>`
3. **Implement**: `gido code create <spec>`
4. **Start Dashboard**: `gido web start`
5. **View Progress**: `gido project status`

> 📎 [Exit Codes](references/exit-codes.md)
