# QMD with Korean Search Support

QMD(Query Markup Documents) 검색 엔진을 위한 Docker 구성입니다. 한국어 형태소 분석기(Kiwi)와 Elasticsearch(es-hangul)가 통합되어 있습니다.

## 특징

- **한국어 형태소 분석**: Kiwi C++ 라이브러리 통합
- **Elasticsearch 통합**: es-hangul 플러그인으로 한글 검색 최적화
- **BM25 + Vector + LLM Reranking**: 하이브리드 검색
- **MCP 서버**: Claude Code와 통합

## 서비스 구성

| 서비스 | 포트 | 설명 |
|--------|------|------|
| QMD | 3719 | 검색 API 서버 |
| Elasticsearch | 9200 | 문서 저장소 + 한글 분석 |
| Kibana | 5601 | ES 대시보드 (선택) |

## 시작하기

```bash
# 1. 환경 설정 복사
cp .env.example .env

# 2. 필요시 .env 수정 (기본값 사용 가능)

# 3. 서비스 시작
docker-compose up -d

# 4. Kibana UI 포함 시작
docker-compose --profile ui up -d

# 5. 로그 확인
docker-compose logs -f qmd
docker-compose logs -f elasticsearch
```

## API 사용

### 건강 확인
```bash
curl http://localhost:3719/health
```

### 문서 인덱싱
```bash
curl -X POST http://localhost:3719/index \
  -H "Content-Type: application/json" \
  -d '{
    "path": "/path/to/file.md",
    "content": "문서 내용...",
    "metadata": {"tags": ["korean", "search"]}
  }'
```

### 검색
```bash
curl -X POST http://localhost:3719/search \
  -H "Content-Type: application/json" \
  -d '{
    "query": "형태소 분석",
    "limit": 10
  }'
```

## 한국어 검색 설정

### 형태소 분석기 토크나이저

| 토크나이저 | 설명 |
|-----------|------|
| `korean` | Kiwi 기반 형태소 분석 (기본) |
| `default` | QMD 기본 토크나이저 |
| `mecab` | MeCab 기반 (별도 설치 필요) |

### Elasticsearch 한글 분석기

```bash
# 한글 형태소 분석 테스트
curl -X POST http://localhost:9200/_analyze \
  -H "Content-Type: application/json" \
  -d '{
    "analyzer": "korean",
    "text": "형태소 분석 테스트"
  }'
```

## 유지보수

```bash
# 서비스 중지
docker-compose down

# 데이터 초기화 (볼륨 포함)
docker-compose down -v

# 이미지 재빌드
docker-compose build --no-cache

# 로그 rotation
docker-compose logs --tail=100 -f qmd
```

## 문제 해결

### Elasticsearch 시작 실패
```bash
# 메모리 부족 시 vm.max_map_count 증가
sudo sysctl -w vm.max_map_count=262144
# 영구 적용
echo "vm.max_map_count=262144" | sudo tee -a /etc/sysctl.conf
```

### Kiwi 모델 다운로드 실패
모델이 자동으로 다운로드되지 않는 경우:
```bash
docker exec gido-qmd wget -O /app/models/ko_model.bin \
  https://github.com/bab2min/kiwi/releases/download/v0.12.0/ko_model.bin
```

### 포트 충돌
`.env` 파일에서 포트 변경:
```env
QMD_PORT=3720
ES_PORT=9201
```

## GIDO 통합

GIDO에서 QMD 사용:
```bash
# 현재 프로젝트 인덱싱
gido muse index

# 검색
gido muse search "형태소 분석"

# 동기화 상태
gido muse sync
```

## 라이선스

- QMD: MIT License
- Kiwi: LGPL v3.0
- Elasticsearch: Apache License 2.0
- es-hangul: Apache License 2.0
