# CLI 도구 명령어 구조 비교 분석

GIDO 명령어 구조 설계를 위한 참고 자료입니다.

## 분석 대상

| 도구 | 분야 | 명령어 수 | 특징 |
|------|------|----------|------|
| **git** | 버전 관리 | ~40개 | 하위 명령어 구조 |
| **docker** | 컨테이너 | ~40개 | object-action 패턴 |
| **kubectl** | 쿠버네티스 | ~50개 | 리소스 기반 |
| **npm** | 패키지 관리 | ~30개 | 단순 구조 |
| **cargo** | Rust 빌드 | ~20개 | 하위 명령어 |
| **gh** | GitHub CLI | ~30개 | 리소스 기반 |
| **aws** | AWS CLI | ~200개 | 서비스 기반 |

---

## 1. Git (버전 관리)

### 구조: 하위 명령어

```
git
├── init           # 프로젝트 초기화
├── clone          # 복제
├── add            # 스테이징
├── commit         # 커밋
├── push           # 원격 저장소
├── pull           # 가져오기
├── branch         # 브랜치
├── merge          # 병합
├── rebase         # 리베이스
├── status         # 상태 확인
├── log            # 커밋 로그
├── diff           # 변경 사항
├── remote         # 원격 저장소
├── reset          # 리셋
├── stash          # 임시 저장
├── tag            # 태그
├── fetch          # 가져오기
└── config         # 설정
```

### 특징
- **하위 명령어**: `git branch`, `git remote`
- **동사-명사**: `commit`, `merge`, `status`
- **짧은 별칭**: `git co` = `git checkout` (사용자 정의)

---

## 2. Docker (컨테이너)

### 구조: object-action 패턴

```
docker
├── ps             # 프로세스 목록
├── images         # 이미지 관리
│   ├── build
│   ├── pull
│   ├── push
│   ├── ls
│   └── rm
├── containers     # 컨테이너 관리
│   ├── run
│   ├── start
│   ├── stop
│   ├── rm
│   └── exec
├── volume         # 볼륨 관리
│   ├── ls
│   ├── create
│   └── rm
├── network        # 네트워크
├── compose        # 여러 컨테이너 orchestration
└── swarm          # 클러스터 관리
```

### 특징
- **object-action**: `docker images build`
- **리소스 기반**: images, containers, volumes
- **하위 명령어**: `docker compose`

---

## 3. kubectl (쿠버네티스)

### 구조: 리소스 + 동사

```
kubectl
├── get            # 조회
├── create         # 생성
├── apply          # 적용
├── delete         # 삭제
├── edit           # 편집
├── patch          # 패치
├── logs           # 로그
├── exec           # 실행
├── port-forward   # 포트 포워딩
├── scale          # 스케일링
├── rollout        # 롤아웃트
├── top            # 리소스 사용량
└── describe       # 상세 정보
```

### 특징
- **리소스 중심**: `kubectl get pods`, `kubectl create deployment`
- **동사 위주**: get, create, delete, apply
- **짧은 별칭**: `k` = `kubectl`

---

## 4. npm (패키지 관리)

### 구조: 단순 명령어

```
npm
├── install        # 설치
├── uninstall      # 제거
├── update         # 업데이트
├── run            # 스크립트 실행
├── test           # 테스트
├── build          # 빌드
├── publish        # 배포
├── config         # 설정
├── cache          # 캐시
├── init           # 초기화
├── list           # 목록
├── outdated       # 오래된 패키지
├── audit          # 보안 감사
├── ci             # CI 정보
└── deprecate      # 폐지 예고
```

### 특징
- **단순함**: 복잡한 계층 없음
- **동작 중심**: install, run, test
- **별칭 없음**: npm으로 통일

---

## 5. cargo (Rust 패키지/빌드)

### 구조: 하위 명령어 + 동사

```
cargo
├── new            # 새 프로젝트
├── build          # 빌드
├── run            # 실행
├── test           # 테스트
├── check          # 검사 (컴파일)
├── doc            # 문서 생성
├── publish        # 배포
├── install        # 설치
├── uninstall      # 제거
├── update         # 업데이트
├── clean          # 정리
├── clippy         # 린터
└── tree           # 의존성 트리
```

### 특징
- **하위 명령어**: 거음 없음
- **빌드 도구**: new, build, run, test
- **Rust 생태계**: crates.io 연동

---

## 6. gh (GitHub CLI)

### 구조: 리소스 + 동사

```
gh
├── repo           # 저장소
│   ├── create
│   ├── fork
│   ├── clone
│   └── view
├── pr             # Pull Request
│   ├── create
│   ├── list
│   ├── view
│   ├── merge
│   └── checks
├── issue          # 이슈
│   ├── create
│   ├── list
│   └── view
├── release        # 릴리즈
├── workflow       # 워크플로우
├── action         # GitHub Actions
├── auth           # 인증
└── config         # 설정
```

### 특징
- **리소스 기반**: `gh pr`, `gh issue`, `gh repo`
- **GitHub 워크플로우**: PR, Issue, Release, Workflow
- **API 래퍼**: GitHub REST API

---

## 7. aws (AWS CLI)

### 구조: 서비스 기반

```
aws
├── s3             # Object Storage
│   ├── ls
│   ├── cp
│   ├── sync
│   └── mb
├── ec2            # EC2
│   ├── run-instances
│   ├── describe-instances
│   └── start-instances
├── lambda         # Lambda
├── iam            # IAM
├── rds            # RDS
├── eks            # EKS
└── configure      # 설정
```

### 특징
- **서비스 기반**: `aws s3`, `aws ec2`, `aws lambda`
- **동사-명사**: `describe-`, `create-`, `delete-`
- **대규모**: 200+ 명령어

---

## 패턴 분석

### 패턴 1: 하위 명령어 (git, cargo)

```
{tool} {category} {action}

git branch {name}
git remote add {name}
cargo test {package}
```

**장점**: 계층형 구조, 명확한 그룹화
**단점**: 타이핑 많음

### 패턴 2: Object-Action (docker)

```
{tool} {object} {action}

docker images build
docker container run
docker volume ls
```

**장점**: 직관적, 리소스 중심
**단점**: object가 많아지면 복잡

### 패턴 3: 동사 위주 (npm)

```
{tool} {action}

npm install
npm test
npm run
```

**장점**: 단순함
**단점**: 스케일링 어려움

### 패턴 4: 리소스 기반 (kubectl, gh)

```
{tool} {resource} {action}

kubectl get pods
gh pr list
```

**장점**: 리소스 명확
**단점**: 리소스 추가 시 명령어 증가

---

## GIDO를 위한 추천 구조

### 옵션 1: Git 스타 (하위 명령어)

```
gido
├── spec           # 스펙 관리
│   ├── new
│   ├── validate
│   ├── status
│   └── list
├── code           # 코드 관리
│   ├── create       # (amen)
│   ├── analyze
│   ├── review
│   └── fix
├── quality        # 품질 관리
│   ├── check
│   ├── report
│   └── fix
└── project        # 프로젝트
    ├── init
    └── status
```

### 옵션 2: Docker 스타 (Object-Action)

```
gido
├── specs          # 스펙 리소스
│   ├── new
│   ├── validate
│   └── ls
├── code           # 코드 리소스
│   ├── create
│   ├── analyze
│   └── fix
└── quality        # 품질
    ├── check
    └── report
```

### 옵션 3: npm 스타 (단순 명령어)

```
gido
├── spec-new
├── spec-validate
├── code-create
├── code-analyze
├── quality-check
└── project-init
```

---

## 명령어 네이밍 관례

| 도구 | 스펙 | 코드 | 품질 |
|------|------|------|------|
| **git** | - | - | - |
| **docker** | - | `docker build` | - |
| **npm** | `npm test` | `npm run build` | - |
| **cargo** | - | `cargo test` | `cargo clippy` |
| **kubectl** | - | - | - |
| **gh** | - | `gh pr create` | - |

### 관찰

1. **spec → new, validate**: 표준적 패턴
2. **code → create**: `npm install`, `cargo new`와 유사
3. **quality → check**: `cargo check`, `kubectl get`와 유사
4. **analyze**: 독립 카테고리 (git diff)

---

## 최종 추천: Git 스타 (9개 카테고리 유지)

```bash
gido
├── chobo          # 0. 초보자용 PDCA
│   ├── new
│   ├── next
│   ├── guide
│   ├── status
│   ├── convert
│   └── archive
├── spec           # 1. 스펙 관리
│   ├── new
│   ├── validate
│   ├── status
│   ├── list
│   └── export
├── code           # 2. 코드 관리
│   ├── create      # (amen → create)
│   ├── analyze
│   ├── review
│   ├── fix
│   └── quality
├── check          # 3. 검사/검증
│   ├── compliance
│   ├── quality
│   ├── security
│   ├── spec
│   └── all
├── analyze        # 4. 분석
│   ├── gap
│   ├── impact
│   ├── sync
│   ├── diff
│   ├── mapping
│   └── reverse    # 코드→스펙 분석
├── reverse        # 4.5. 코드→스펙 (완성된 도구)
│   ├── scan
│   ├── extract
│   └── create
├── workflow      # 5. 워크플로우
│   ├── start
│   ├── plan
│   ├── execute
│   ├── status
│   └── phase
├── project        # 6. 프로젝트
│   ├── init
│   ├── status
│   ├── domain
│   └── change
├── tools          # 7. 도구
│   ├── web
│   ├── lsp
│   ├── ci
│   ├── hook
│   ├── skill
│   ├── browser
│   ├── template
│   └── update
└── util           # 8. 유틸리티
    ├── search
    ├── list
    ├── export
    ├── watch
    └── changelog
```

### 별칭 지원

```bash
# 짧은 별칭 (선택 사항)
gido s new           # gido spec new
gido s val           # gido spec validate
gido c cr            # gido code create
gido q ch            # gido quality check
```

---

## 참고

- git docs: https://git-scm.com/docs
- docker docs: https://docs.docker.com/engine/reference/commandline/
- kubectl docs: https://kubernetes.io/docs/reference/kubectl/
- npm docs: https://docs.npmjs.com/cli/
- cargo docs: https://doc.rust-lang.org/cargo/
- gh docs: https://cli.github.com/manual/
- aws docs: https://docs.aws.amazon.com/cli/
