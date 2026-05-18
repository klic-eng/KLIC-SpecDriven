# GIDO Command Reference

EARS + RFC 2119 표기법 기반 스펙 주도 개발 도구.

```
gido                      웹 대시보드 시작 (기본값)
gido spec new <name>      새 스펙 생성
gido code create <spec>   스펙에서 코드 생성
gido check quality <path> 코드 품질 검사
```

---

## spec — 스펙 관리

```
gido spec new <name>          새 스펙 생성
gido spec edit <name>         스펙 편집
gido spec validate [name]     스펙 검증 (EARS + RFC 2119)
gido spec list [-v]           스펙 목록 조회
gido spec status <name>       특정 스펙 상태 확인
gido spec parse <name>        스펙 파싱 (마크다운 → JSON)
gido spec export <name>       스펙 내보내기
```

---

## code — 코드 관리

```
gido code create <spec>       스펙에서 코드 생성 (TDD)
gido code analyze <path>      코드 경로 분석
gido code review [target]     코드 검토
gido code fix [name]          코드 수정 (품질 이슈)
gido code quality <path>      코드 품질 검사
```

---

## check — 검사/검증

```
gido check compliance <file>  AI 기본법(K-LAW) 준수 검사
gido check quality <path>     코드 품질 검사
gido check security <path>    보안 검사 (OWASP Top 10)
gido check spec [name]        스펙 검증
gido check gate               품질 게이트 (CI/CD용)
gido check all                전체 검사 실행
```

---

## analyze — 분석

```
gido analyze gap <spec>       갭 분석 (스펙 vs 코드)
gido analyze impact <spec>    변경 영향 분석
gido analyze sync [spec]      동기화 상태 확인
gido analyze diff <spec>      Git 기반 변경 비교
gido analyze reverse <path>   코드 → 스펙 역추출
gido analyze mapping [spec]   스펙-코드 매핑 조회
gido analyze context          프로젝트 컨텍스트 생성
gido analyze muse             MUSE 패턴 분석
```

---

## util — 유틸리티

```
gido util search "<keyword>"         스펙 키워드 검색
gido util list [specs|tools|hooks]   목록 조회
gido util export <spec> [--format]   내보내기 (html, json, md)
gido util watch                      파일 변경 감시
```

---

## project — 프로젝트 관리

```
gido project init <name>      프로젝트 초기화
gido project status           프로젝트 상태 확인
gido project workflow start   워크플로우 세션 시작
gido project workflow list    워크플로우 목록
gido project hada             인지적 사고 (Hada)
gido project domain           도메인 관리
gido project change           변경 관리
```

---

## sponte — 자율 실험 루프

```
gido sponte setup --track <spec|code|policy>   인터랙티브 셋업
gido sponte run --track <spec|code>            실험 사이클 시작
gido sponte strategy --track <spec|code>       전략 사이클 1회 실행
gido sponte resume --track <spec|code>         세션 이어받기
gido sponte status                             양 트랙 상태 요약
gido sponte report                             실험 히스토리 보고서
gido sponte query --track <t> [--failures|--confirmed|--hypotheses]
gido sponte compare                            4그룹 비교 실행
gido sponte compare-report                     비교 리포트 조회
```

> `policy` 트랙은 setup만 지원 (run 미지원)

---

## muse — 자기강화 학습

```
gido muse suggest             패턴 기반 제안 생성
gido muse suggestions         대기 중인 제안 목록
gido muse accept              제안 수락
gido muse reject              제안 거부
gido muse evolve              진화 제안 생성
gido muse status              MUSE 상태 확인
gido muse stats               통계 정보
gido muse search <q>          키워드 검색 (BM25)
gido muse vsearch <q>         의미 검색 (Vector)
gido muse query <q>           하이브리드 검색
gido muse collect             컨텍스트 수집 실행
gido muse analyze             관측 데이터 분석 (패턴 추출)
gido muse error-db            에러 지식 베이스
gido muse domain              메모리 도메인 관리
gido muse promote <skill>     스킬 → 플러그인 경로 승격
gido muse demote <skill>      스킬 플러그인 경로 강등
gido muse migrate             flat → domain 구조 마이그레이션
```

---

## markdown — Markdown 저장소

MUSE SOUL / MEMORY / HEARTBEAT 파일 관리.

```
gido markdown init                                     파일 초기화
gido markdown list                                     파일 목록
gido markdown read --type <soul|memory|heartbeat>      파일 읽기
gido markdown append --type <t> --title <t> --content <c>
gido markdown write --type <t> --content <c>           파일 직접 쓰기
```

---

## copula — 지식 그래프

```
gido copula search <query>    지식 검색
gido copula health            건강 점수 확인
gido copula stats             통계 정보
gido copula index             인덱싱 실행 (지식 그래프 재구성)
gido copula gaps              갭 분석 (고아 노드, 누락 연결)
gido copula analysis          그래프 분석 (god 노드, 서프라이즈 연결)
gido copula export            지식 그래프 내보내기
gido copula diff              스냅샷 변경 비교
gido copula explain <node>    노드 설명
```

---

## harness — 무결성 게이트

```
gido harness check [--config <path>]   전제조건 게이트 실행
gido harness seal <files...>           파일 SHA-256 실링
gido harness verify                    실링 무결성 검증
gido harness results                   결과 TSV 조회
```

---

## hooks — 이벤트 훅

지원 이벤트: `UserPromptSubmit` · `PreToolUse` · `PostToolUse` · `Stop`

```
gido hooks list                          등록된 훅 목록
gido hooks register --file hook.json     JSON 파일로 등록
gido hooks run <id> --event <event>      훅 테스트 실행
gido hooks remove <id>                   훅 삭제
gido hooks trigger <event>               이벤트 트리거
```

---

## web — 웹 대시보드

```
gido web start [--port 5555] [--open]   서버 시작 (기본 포트: 5555)
gido web stop                           서버 중지
gido web status                         서버 상태 확인
```

---

## claude — Claude Code 연동

```
gido claude muse ""                    MUSE 대시보드
gido claude muse patterns <kw>         패턴 검색
gido claude muse instincts [domain]    본능 목록
gido claude muse memory [query]        메모리 검색
gido claude muse evolve --domain <d>   진화 제안
gido claude inject-context --query <q> 컨텍스트 주입
```

---

## auth — OAuth 인증

```
gido auth login openai [--device]   OpenAI 로그인 (브라우저 PKCE / Device Code)
gido auth logout openai             로그아웃
gido auth status                    인증 상태 확인
```

---

## lex — 규칙 집행

```
gido lex check [spec] [--staged]    규칙 준수 검사 (staged 파일 한정 옵션)
```

---

## tools — 도구 관리

```
gido tools list              설치된 도구 목록
gido tools install <name>    도구 설치
gido tools uninstall <name>  도구 제거
```
