# QMD Hybrid Search 운영 가이드

## 개요

QMD는 92% 토큰 절감을 제공하는 하이브리드 검색 엔진입니다:
- **BM25**: 전문 키워드 검색 (SQLite FTS5)
- **Vector**: 시맨틱 검색 (임베딩)
- **RRF Fusion**: 순위 병합 알고리즘
- **Re-ranking**: LLM 기반 재정렬

## 시작/중지

```bash
# QMD 서비스 시작
docker-compose up -d qmd

# QMD 서비스 중지
docker-compose stop qmd

# QMD 서비스 재시작
docker-compose restart qmd

# QMD 로그 확인
docker-compose logs -f qmd

# QMD 업데이트
docker-compose pull qmd
docker-compose up -d qmd
```

## 초기 인덱싱

```bash
# 첫 실행 시 인덱싱
docker-compose exec gido-qmd qmd index /workspace

# 파일 감시 모드로 시작 (자동 재인덱싱)
docker-compose exec gido-qmd qmd serve --watch /workspace
```

## 헬스체크

```bash
# QMD 헬스체크
curl http://localhost:3719/health

# 예상 응답: {"status": "ok"}
```

## 문제 해결

| 증상 | 조치 | 명령어 |
|------|------|--------|
| 검색 결과 없음 | 인덱싱 필요 | `docker-compose exec gido-qmd qmd index /workspace` |
| 컨테이너 충돌 | 기존 컨테이너 제거 | `docker rm -f gido-qmd` |
| 포트 충돌 | 3719 포트 확인 | `lsof -i :3719` |
| 메모리 부족 | 메모리 제한 증가 | docker-compose.yml에 `mem_limit` 추가 |

## 롤백 절차

QMD 다운 시 GIDO는 내장 키워드 검색으로 자동 폴백합니다.
