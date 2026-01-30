# GIDO Marketplace

GIDO(Get It Done with Order) 플러그인을 배포하는 Claude Code 마켓플레이스입니다.

## Installation

```bash
# Add marketplace
claude plugin marketplace add /path/to/gido-marketplace

# Or from GitHub (when published)
claude plugin marketplace add github:klic-sdd/gido-marketplace

# Install plugin
claude plugin install gido-spec-driven
```

## Available Plugins

### gido-spec-driven

EARS + RFC 2119 기반의 스펙 주도 개발 방법론 플러그인

**Features:**
- EARS + RFC 2119 스펙 작성
- 티어 기반 구현 계획 (MVP/Core/Product/RFP)
- TDD 기반 구현 워크플로우
- 코드 리뷰 및 검증

**Commands:**
- `/gido:start` - 기능 개발 시작
- `/gido:spec` - 스펙 작성
- `/gido:plan` - 구현 계획
- `/gido:amen` - TDD 구현
- `/gido:verify` - 검증

## Directory Structure

```
marketplace/
├── .claude-plugin/
│   └── marketplace.json      # Marketplace manifest
├── plugins/
│   └── gido-spec-driven/     # Plugin directory
│       ├── .claude-plugin/
│       │   └── plugin.json   # Plugin manifest
│       ├── skills/
│       ├── commands/
│       └── agents/
└── README.md
```

## Publishing

To publish this marketplace:

1. Push to GitHub repository
2. Users can add via: `claude plugin marketplace add github:owner/repo`

## License

MIT License - KLIC Engineering
