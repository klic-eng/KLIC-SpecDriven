# 3. 워크플로우

## 3.1 전체 개발 흐름

```mermaid
flowchart TD
    START([프로젝트 시작]) --> INIT{초기화 여부}
    INIT -->|미초기화| GIDO_INIT["gido init"]
    INIT -->|이미 초기화됨| SELECT_USER{사용자 유형}

    GIDO_INIT --> SELECT_USER

    SELECT_USER -->|초보 개발자/비개발자| PLAN["/gido-plan<br/>21개 질문 기획"]
    SELECT_USER -->|개발자| CHECK_PROJECT{프로젝트 유형}

    PLAN --> HADA_Q7{Q7 완료}
    HADA_Q7 -->|hada 실행| HADA["/gido-hada<br/>창의적 연결"]
    HADA_Q7 -->|건너뛰기| DOCS[기획 문서 생성]
    HADA --> DOCS

    DOCS --> SPECS["/gido-spec new<br/>스펙 생성"]

    CHECK_PROJECT -->|신규| DIRECT_SPEC["/gido-spec new<br/>직접 스펙 작성"]
    CHECK_PROJECT -->|레거시| REVERSE["/gido-reverse<br/>역공학"]

    REVERSE --> SPECS
    DIRECT_SPEC --> SPECS

    SPECS --> VALIDATE["gido spec validate<br/>검증"]
    VALIDATE --> AMEN["gido amen<br/>기도 강림<br/>코드 생성"]

    AMEN --> TRUST["/gido-trust<br/>TRUST 5 검증"]
    TRUST --> REVIEW["/gido-review<br/>2단계 리뷰"]

    REVIEW --> PUSH["gido push<br/>기도 올림<br/>PR 생성"]

    PUSH --> ANSWER["gido prayer-book answer<br/>응답 표시"]
    ANSWER --> ARCHIVE["gido prayer-book archive<br/>아카이빙"]

    ARCHIVE --> COMPLETE([기도 응답 완료])

    %% 개발 루프
    COMPLETE -.->|새 기도| SPECS

    %% 품질 검사
    VALIDATE -.->|품질 불통과| FIX{수정 여부}
    FIX -->|자동 수정| AUTO_FIX[--auto-fix]
    FIX -->|수정 안 함| REPORT["gido report<br/>리포트"]

    AUTO_FIX --> VALIDATE
    REPORT --> STOP([중단])

    %% 디버깅
    AMEN -.->|버그 발생| DEBUG["/gido-debug<br/>체계적 디버깅"]
    DEBUG --> AMEN

    style PLAN fill:#e1f5fe
    style HADA fill:#fff3e0
    style SPECS fill:#f3e5f5
    style AMEN fill:#e8f5e9
    style PUSH fill:#fff9c4
    style ANSWER fill:#c8e6c9
    style COMPLETE fill:#a5d6a7
```

## 3.2 시나리오별 워크플로우

### 시나리오 1: 신규 프로젝트 (초보 개발자/비개발자)

```mermaid
flowchart LR
    A[아이디어] --> B["/gido-plan<br/>21개 질문"]
    B --> C[Q1~Q6: 기본 정보]
    C --> D[Q7: 핵심 기능]
    D --> E{hada 실행?}
    E -->|예| F["/gido-hada<br/>10가지 도메인 연결]
    E -->|아니오| G[Q8~Q21]
    F --> G
    G --> H[기획 문서 자동 생성]
    H --> I["/gido-spec new<br/>스펙 변환"]
    I --> J["gido amen<br/>코드 생성"]
    J --> K["gido push<br/>PR 생성]

    style B fill:#e1f5fe
    style F fill:#fff3e0
    style I fill:#f3e5f5
    style J fill:#e8f5e9
```

### 시나리오 2: 신규 프로젝트 (개발자)

```mermaid
flowchart LR
    A[명세서/아이디어] --> B["/gido-spec new<br/>직접 스펙 작성]
    B --> C["gido spec validate<br/>EARS+RFC 2119 검증"]
    C --> D{검증 통과?}
    D -->|예| E["gido amen<br/>코드 생성"]
    D -->|아니오| F[수정]
    F --> C
    E --> G["/gido-trust<br/>TRUST 5 검증"]
    G --> H["/gido-review<br/>2단계 리뷰]
    H --> I["gido push<br/>PR 생성"]

    style B fill:#f3e5f5
    style C fill:#fff9c4
    style E fill:#e8f5e9
    style G fill:#c8e6c9
```

### 시나리오 3: 레거시 프로젝트 분석

```mermaid
flowchart LR
    A[레거시 코드] --> B["/gido-reverse<br/>역공학"]
    B --> C[코드 분석]
    C --> D[스펙 추출]
    D --> E["gido spec validate<br/>검증"]
    E --> F{추가 개발?}
    F -->|예| G["gido amen<br/>코드 생성"]
    F -->|아니오| H["gido prayer-book<br/>문서화"]
    G --> I["gido push<br/>PR 생성"]

    style B fill:#fff3e0
    style D fill:#f3e5f5
    style G fill:#e8f5e9
```

### 시나리오 4: 기도 실행 및 PR 생성

```mermaid
flowchart TD
    A[스펙 완료] --> B["gido amen &lt;id&gt;<br/>기도 강림"]
    B --> C{dry-run?}
    C -->|예| D[시뮬레이션]
    C -->|아니오| E[코드 생성]
    D --> F{확인 후 실행?}
    F -->|예| E
    F -->|아니오| STOP([중단])

    E --> G["/gido-trust<br/>TRUST 5 검증"]
    G --> H{품질 점수}
    H -->|80점 이상| I["/gido-review<br/>2단계 리뷰"]
    H -->|80점 미만| J{수정?}
    J -->|예| K["/gido-debug<br/>디버깅"]
    J -->|아니오| L["gido report<br/>리포트"]

    I --> M["gido push &lt;id&gt;<br/>PR 생성]
    K --> E

    M --> N{통합 대상}
    N -->|GitHub| O["gido integrate github"]
    N -->|Jira| P["gido integrate jira"]
    N -->|Slack| Q["gido integrate slack"]

    O --> R["gido prayer-book answer<br/>응답 표시"]
    P --> R
    Q --> R

    R --> S([기도 응답 완료])

    style B fill:#e8f5e9
    style E fill:#c8e6c9
    style G fill:#fff9c4
    style I fill:#e1f5fe
    style M fill:#f3e5f5
    style R fill:#a5d6a7
    style S fill:#81c784
```

## 3.3 명령어 조합 예시

### 예시 1: 완전한 기도 사이클

```bash
# 1. 기도(스펙) 작성
gido spec new user-auth

# 2. 기도 검증
gido spec validate user-auth

# 3. 기도 상태 확인
gido spec status user-auth

# 4. 기도 강림 (코드 생성)
gido amen user-auth --template rest-api --test-framework jest

# 5. TRUST 5 검증
/gido-trust

# 6. 2단계 리뷰
/gido-review

# 7. 기도 올림 (PR 생성)
gido push user-auth --to github --notify

# 8. 응답 표시
gido prayer-book answer user-auth --quality 95

# 9. 아카이빙
gido prayer-book archive user-auth
```

### 예시 2: 레거시 프로젝트 분석

```bash
# 1. 역공학
/gido-reverse

# 2. 추출된 스펙 검토
gido prayer-book list --status draft

# 3. 스펙 검증
gido spec validate reverse-extracted-001

# 4. 영향 분석
gido impact reverse-extracted-001 --dot

# 5. 리포트 생성
gido report --format html --output ./reports/legacy-analysis.html
```

### 예시 3: 워크플로우 자동화

```bash
# 1. 워크플로우 시작
gido workflow start --name "shopping-cart"

# 2. Git 훅 설정
gido git setup-hooks

# 3. CI/CD 설정
gido cicd setup --platform github --workflow nodejs

# 4. GitHub 연동
gido integrate github --create-pr --webhook

# 5. Slack 알림 설정
gido integrate slack --notify --channel "#dev-notifications"
```

---

[← 진입점 매트릭스](./02-entry-points.md) | [목차](../SKILL-DESIGN.md) | [파일 구조 & 표기법 →](./04-file-structure.md)

---

**← [SKILL-DESIGN.md](../SKILL-DESIGN.md)로 돌아가기**
