# Sponte Code Track - Design Quality Experiment

## 목표
세종대학교 사범대학 부설중고등학교 2026 현장학습 프로토타입의 디자인 품질 점수를 최적화한다.

## 메트릭
- **이름**: design_quality
- **방향**: higher_is_better
- **측정**: Stylelint 에러, CSS 크기, HTML 품질, JS 크기의 가중 평균

## 타겟
- 프로토타입 경로: `.gido/prototypes/sejong-edu-field-learning/variant-a/`

## 수정 가능한 파일
- `.gido/prototypes/sejong-edu-field-learning/variant-a/css/layout.css`
- `.gido/prototypes/sejong-edu-field-learning/variant-a/css/pages.css`
- `.gido/prototypes/sejong-edu-field-learning/variant-a/js/components.js`
- `.gido/prototypes/sejong-edu-field-learning/variant-a/js/interactions.js`
- `.gido/prototypes/sejong-edu-field-learning/variant-a/js/data.js`
- `.gido/prototypes/sejong-edu-field-learning/variant-a/js/app.js`

## 제약 조건
1. FDE 프레임워크 규칙 준수 (`@layer custom` 사용)
2. CDN 링크 금지 (오프라인 `_vendor/` 사용)
3. UMD 라이브러리는 `window.` 접두사 사용
4. 다크모드 `data-theme="dark"` 지원
5. `--color-bg-base` 등 존재하지 않는 토큰 사용 금지

## 가설 후보
1. CSS 변수 최적화로 파일 크기 축소
2. 중복 스타일 제거로 Stylelint 에러 감소
3. JS 함수 모듈화로 유지보수성 향상
4. 반응형 브레이크포인트 정비

## 베이스라인
- 현재 점수: 55
- 목표 점수: 80+

## 전략 로그
자동으로 `strategy_log.jsonl`에 기록됨.
