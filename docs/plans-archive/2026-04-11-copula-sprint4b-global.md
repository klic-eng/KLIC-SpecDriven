# Copula Sprint 4+: 글로벌 확장

> **목표**: GIDO 내부 지식을 넘어 모든 프로젝트의 소스코드, 사용자 지정 지식 저장소를
> 통합 인덱싱하여 글로벌 지식 그래프 구축

**기간**: 2주 | **의존성**: S4 | **저장소**: `.gido/copula/` (gido_paths 해석 따름)

---

## 설계 원칙

| 원칙 | 설명 |
|------|------|
| **글로벌 단일 그래프** | 모든 프로젝트의 지식이 하나의 그래프에 통합 |
| **프로젝트 자동 분리** | 그래프 내에서 프로젝트 스코프로 논리 분리 (물리 분리 아님) |
| **언어별 제외 패턴** | node_modules, target, .git 등 언어/도구별 자동 제외 |
| **사용자 지정 소스** | `copula source add <path>`로 임의 지식 저장소 등록 |
| **증분 인덱싱** | SHA256 핑거프린트 기반 변경 파일만 재인덱싱 |

---

## 저장소 구조

```
.gido/copula/                         # 경로는 gido_paths 해석 따름
├── graph/                            # 노드/엣지 데이터 (MuseStore)
├── manifests/                        # 프로젝트별 인덱싱 상태
│   ├── gido-klic-specdriven.json
│   ├── my-react-app.json
│   └── _user-sources.json
├── config.toml                       # Copula 설정
├── exclusions.toml                   # 언어별 제외 패턴
├── trees/                            # PageIndex 트리
├── snapshots/                        # 시간별 스냅샷
└── wiki/                             # Obsidian 위키
```

---

## 산출물

### 1. 모듈 구조

```
GIDO/src/muse/copula/
├── (S0-S4 파일들)
├── global.rs          # 글로벌 인덱서 오케스트레이터
├── source_watcher.rs  # 파일시스템 변경 감지 (notify 크레이트)
├── lang_exclusions.rs # 언어별 제외 패턴 관리
└── project_scope.rs   # 프로젝트 스코프 관리
```

### 2. 언어별 제외 패턴 (`lang_exclusions.rs`)

```rust
/// 언어/프레임워크별 자동 제외 패턴
pub struct ExclusionRules {
    patterns: Vec<GlobPattern>,
}

impl ExclusionRules {
    /// 기본 제외 규칙 (모든 언어 공통)
    pub fn default_exclusions() -> Vec<&'static str> {
        vec![
            ".git", ".svn", ".hg",
            "node_modules", "vendor", "__pycache__",
            "target", "build", "dist", "out",
            ".next", ".nuxt", ".cache",
            "*.min.js", "*.min.css", "*.bundle.js",
            ".env", "*.lock", "package-lock.json", "yarn.lock",
            "*.pyc", "*.so", "*.dll", "*.dylib", "*.exe",
            "coverage", ".coverage", "htmlcov",
            ".idea", ".vscode", ".DS_Store",
        ]
    }

    /// 언어별 추가 제외 규칙
    pub fn language_exclusions(lang: &str) -> Vec<&'static str> {
        match lang {
            "rust" => vec!["target/", "Cargo.lock", "**/*.rs.bk"],
            "javascript" | "typescript" => vec![
                "node_modules/", "dist/", "build/",
                ".next/", ".nuxt/", "coverage/",
                "*.min.js", "*.min.ts", "*.bundle.*",
            ],
            "python" => vec![
                "__pycache__/", ".venv/", "venv/",
                "*.egg-info/", ".tox/", ".mypy_cache/",
            ],
            "go" => vec!["vendor/", "bin/"],
            "java" | "kotlin" => vec![
                "build/", ".gradle/", "**/*.class",
            ],
            "c" | "cpp" => vec![
                "build/", "cmake-build-*/", "*.o", "*.a",
            ],
            _ => vec![],
        }
    }

    /// 사용자 커스텀 제외 규칙 로드
    pub fn load_custom(exclusions_path: &Path) -> Result<Self, String>;
}
```

### 3. 글로벌 인덱서 (`global.rs`)

```rust
/// 모든 프로젝트의 지식을 통합 인덱싱
pub struct GlobalIndexer {
    store: CopulaStore,
    config: GlobalConfig,
    exclusions: ExclusionRules,
    project_scopes: HashMap<String, ProjectScope>,
}

/// 프로젝트 스코프 — 그래프 내 논리적 분리
pub struct ProjectScope {
    pub id: String,                    // 프로젝트 고유 ID (경로 해시)
    pub name: String,                  // 프로젝트명
    pub root_path: PathBuf,            // 프로젝트 루트 경로
    pub project_type: ProjectType,     // GIDO / 일반 / 지식저장소
    pub languages: Vec<String>,        // 감지된 언어
    pub manifest: IndexManifest,       // 인덱싱 상태
    pub last_indexed: DateTime<Utc>,
}

pub enum ProjectType {
    Gido,                              // .gido/ 디렉토리 있음
    Generic,                           // 일반 소프트웨어 프로젝트
    KnowledgeRepo,                     // 사용자 지정 지식 저장소
}

/// 인덱싱 소스 유형 (S1 IndexSource 확장)
pub enum GlobalIndexSource {
    /// GIDO 내부 지식 — S1의 IndexSource::Specs/Mappings/Muse/Sponte/Config/Docs/Data를 래핑
    GidoInternal { project_path: PathBuf },
    /// 일반 소스코드 (프로젝트 루트의 모든 소스 파일)
    SourceCode { project_path: PathBuf },
    /// 사용자 지정 지식 저장소 (문서, 위키, 노트 등)
    KnowledgeRepo {
        path: PathBuf,
        format: KnowledgeFormat,
    },
}

pub enum KnowledgeFormat {
    Markdown,       // .md 파일들
    Plaintext,      // .txt 파일들
    Json,           // .json 데이터
    Toml,           // .toml 설정/데이터
    Yaml,           // .yaml/.yml 데이터
}
```

### 4. 소스코드 인덱싱 전략

소스코드에서 추출하는 지식 노드:

| 소스 | 노드 타입 | 추출 내용 |
|------|----------|----------|
| 함수/메서드 | Concept | 시그니처, 역할, 복잡도 |
| 클래스/구조체 | Concept | 필드, 메서드, 상속관계 |
| 모듈/파일 | Concept | 모듈 역할, 익스포트 |
| 테스트 파일 | Pattern | 테스트 패턴, 커버리지 힌트 |
| 설정 파일 | Rule | 환경설정, 빌드 규칙 |
| README/문서 | Decision | 아키텍처 결정, 설계 의도 |
| TODO/FIXME | Bug | 알려진 이슈, 기술 부채 |
| import/의존성 | Concept (엣지) | 모듈 간 의존관계 |

**언어별 파서**:

| 언어 | 파서 | 기존 GIDO 인프라 |
|------|------|-----------------|
| Rust | `syn` 크레이트 | `rust_analyzer.rs` 재사용 |
| Python | tree-sitter | `treesitter.rs` 재사용 |
| TypeScript/JS | tree-sitter | `treesitter.rs` 재사용 |
| Go | tree-sitter | `treesitter.rs` 재사용 |
| Java | tree-sitter | `treesitter.rs` 재사용 |
| 기타 | 텍스트 매칭 | 정규식 기반 폴백 |

### 5. 프로젝트 자동 발견

```rust
/// 등록된 프로젝트 및 신규 프로젝트 자동 발견
pub struct ProjectDiscovery {
    config: GlobalConfig,
}

impl ProjectDiscovery {
    /// config.toml에 등록된 모든 프로젝트 경로 스캔
    pub fn discover_registered(&self) -> Vec<ProjectScope>;

    /// 지정된 디렉토리에서 신규 프로젝트 감지
    pub fn detect_project(path: &Path) -> Option<ProjectScope>;

    /// 프로젝트 언어 감지 (확장자 기반 휴리스틱)
    pub fn detect_languages(path: &Path) -> Vec<String>;
}
```

### 6. 글로벌 설정 (`config.toml`)

```toml
# .gido/copula/config.toml (gido_paths 해석 따름)

[global]
# 인덱싱할 프로젝트 루트 목록
projects = [
    "~/projects/gido-klic-specdriven",
    "~/projects/my-react-app",
    "~/projects/api-server",
]

# 사용자 지정 지식 저장소
[[sources]]
path = "~/notes/architecture-decisions"
format = "markdown"
label = "아키텍처 결정 기록"

[[sources]]
path = "~/documents/tech-radar"
format = "markdown"
label = "기술 레이더"

[exclusions]
# 추가 제외 패턴 (언어별 기본 제외 위에 추가)
custom = [
    "*.generated.*",
    "migrations/",
    "seeds/",
]

[indexing]
# 인덱싱 스케줄
auto_index_on_changes = true
watch_interval_secs = 300        # 5분마다 변경 감지
max_file_size_kb = 500           # 500KB 이상 파일 스킵
max_depth = 10                   # 디렉토리 깊이 제한

[cross_project]
# 크로스 프로젝트 연결 감지
detect_shared_patterns = true    # 공통 패턴 감지
detect_shared_deps = true        # 공통 의존성 감지
```

---

## CLI 명령어

```bash
# === 글로벌 인덱싱 ===
gido copula index                          # 모든 등록 프로젝트 인덱싱
gido copula index --project <name>         # 특정 프로젝트만 인덱싱
gido copula index --source-code            # 소스코드만 인덱싱
gido copula index --full                   # 전체 재인덱싱

# === 프로젝트 관리 ===
gido copula project list                   # 등록된 프로젝트 목록
gido copula project add <path>             # 신규 프로젝트 등록
gido copula project remove <name>          # 프로젝트 등록 해제
gido copula project scan <directory>       # 디렉토리 내 프로젝트 자동 발견

# === 지식 소스 관리 ===
gido copula source add <path> [--format <fmt>] [--label <name>]
gido copula source list
gido copula source remove <name>

# === 글로벌 쿼리 ===
gido copula query "인증 패턴"              # 모든 프로젝트에서 검색
gido copula query "인증 패턴" --project gido  # 특정 프로젝트만
gido copula cross-project                  # 크로스 프로젝트 연결 분석

# === 설정 ===
gido copula config show                    # 현재 설정 확인
gido copula config set <key> <value>       # 설정 변경
```

---

## URI 체계 확장

```
# GIDO 내부 지식 (기존)
gido://copula/spec/G-SFR-AUTH-001
gido://copula/experiment/R1-code
gido://copula/pattern/tdd-first

# 글로벌 소스코드 (S4+ 추가)
gido://copula/project/{project_id}/concept/AuthMiddleware
gido://copula/project/{project_id}/concept/UserService
gido://copula/project/{project_id}/rule/eslint-config

# 사용자 지정 소스 (S4+ 추가)
gido://copula/source/{source_id}/decision/adr-001-oauth2
gido://copula/source/{source_id}/concept/microservices

# 크로스 프로젝트 엣지
gido://copula/edge/shared-pattern/auth-middleware
gido://copula/edge/shared-depjsonwebtoken
```

---

## S2 검색 엔진 확장 요구사항

글로벌 URI(`gido://copula/project/{id}/...`)가 도입되면 S2 검색 엔진에 다음 변경이 필요:

1. **프로젝트 필터**: `query`에 `--project` 플래그 추가 → `project_id` 접두사로 노드 필터링
2. **크로스 프로젝트 순위**: 같은 키워드에 여러 프로젝트의 노드가 매칭될 때, 현재 프로젝트 노드 우선
3. **커뮤니티 범위 확장**: 커뮤니티가 프로젝트 내로 한정 → `cross-project` 명령은 커뮤니티 경계를 프로젝트 경계로 확장
4. **트리 구조**: 프로젝트별 독립 트리 + 글로벌 크로스 프로젝트 트리

---

## 수용 기준

- [ ] `gido copula project add <path>` — 신규 프로젝트 등록 및 인덱싱
- [ ] `gido copula index` — 모든 등록 프로젝트 증분 인덱싱
- [ ] 언어별 제외 패턴: Rust, JS/TS, Python, Go, Java, C/C++ 지원
- [ ] `.git` + `node_modules` + `target` 등 기본 제외 자동 적용
- [ ] 프로젝트 스코프: 노드에 `project_id` 속성으로 논리 분리
- [ ] `gido copula source add <path>` — 사용자 지정 지식 저장소 등록
- [ ] 크로스 프로젝트 쿼리: 여러 프로젝트에서 동시 검색
- [ ] 크로스 프로젝트 연결: 공통 패턴/의존성 자동 감지
- [ ] 기존 S0-S4 기능이 글로벌 스코프에서도 정상 동작
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과
