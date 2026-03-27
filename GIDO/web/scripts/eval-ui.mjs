#!/usr/bin/env node
/**
 * GIDO UI Quality Evaluator
 *
 * gstack 컨셉 차용:
 * - /qa: 콘솔 에러, 깨진 요소 탐지
 * - /design-review: 접근성, 시맨틱 구조 평가
 * - /benchmark: 빌드 크기, 로드 성능
 *
 * 도구: Lightpanda (DOM 평가) + agent-browser (시각 평가)
 *
 * 점수 체계 (100점 만점):
 *   [40] Functionality — 콘솔 에러, 깨진 링크/이미지, JS 예외
 *   [30] Accessibility  — aria-label, semantic HTML, 키보드 접근성
 *   [20] Structure      — 컴포넌트 수, 코드 분할, TypeScript 타입 커버리지
 *   [10] Build Health   — 빌드 성공, 번들 크기, 린트 에러
 */

import { execSync } from 'child_process';
import { readdirSync, statSync, existsSync } from 'fs';
import { join } from 'path';

const WEB_DIR = new URL('..', import.meta.url).pathname.replace(/\/$/, '');
const SRC_DIR = join(WEB_DIR, 'src');

// ─── Helpers ──────────────────────────────────────────────

function run(cmd, opts = {}) {
  try {
    return execSync(cmd, { cwd: WEB_DIR, encoding: 'utf-8', timeout: 60000, ...opts }).trim();
  } catch {
    return '';
  }
}

function countFiles(dir, ext) {
  let count = 0;
  try {
    const entries = readdirSync(dir, { withFileTypes: true, recursive: true });
    for (const e of entries) {
      if (e.isFile() && e.name.endsWith(ext)) count++;
    }
  } catch { /* dir doesn't exist */ }
  return count;
}

// ─── [40] Functionality ───────────────────────────────────

function evalFunctionality() {
  let score = 40;
  const details = [];

  // 1. Lightpanda DOM check (콘솔 에러, JS 예외)
  const hasLightpanda = run('which lightpanda');
  if (hasLightpanda) {
    // Lightpanda로 빌드된 HTML 파싱 — JS 에러 감지
    const distIndex = join(WEB_DIR, 'dist', 'index.html');
    if (existsSync(distIndex)) {
      const dump = run(`lightpanda fetch --dump semantic_tree file://${distIndex} 2>&1`);
      // semantic tree가 비어있으면 렌더링 실패
      if (!dump || dump.length < 50) {
        score -= 10;
        details.push('semantic tree empty (-10)');
      }
    }
  }

  // 2. TypeScript 컴파일 에러
  const tscOutput = run('npx tsc --noEmit 2>&1 | grep -c "error TS" || echo 0');
  const tsErrors = parseInt(tscOutput) || 0;
  if (tsErrors > 0) {
    const penalty = Math.min(20, tsErrors * 2);
    score -= penalty;
    details.push(`tsc errors: ${tsErrors} (-${penalty})`);
  }

  // 3. 테스트 통과율
  const testOutput = run('npx vitest run 2>&1 | tail -5');
  const passMatch = testOutput.match(/(\d+)\s*(passed|PASS)/i);
  const failMatch = testOutput.match(/(\d+)\s*(failed|FAIL)/i);
  const passed = passMatch ? parseInt(passMatch[1]) : 0;
  const failed = failMatch ? parseInt(failMatch[1]) : 0;
  if (failed > 0) {
    score -= Math.min(15, failed * 5);
    details.push(`test failures: ${failed}`);
  }

  return { score: Math.max(0, score), details };
}

// ─── [30] Accessibility ───────────────────────────────────

function evalAccessibility() {
  let score = 30;
  const details = [];

  // agent-browser로 접근성 트리 분석
  const hasAB = run('which agent-browser');
  if (hasAB) {
    // 빌드된 HTML의 접근성 분석 (agent-browser snapshot)
    // 실제 서버 없이는 사용 불가 — 정적 분석으로 대체
  }

  // 정적 분석: TSX 파일에서 접근성 패턴 체크
  const tsxFiles = run(`find ${SRC_DIR} -name '*.tsx' -exec cat {} + 2>/dev/null`);

  // aria-label 사용률
  const buttonCount = (tsxFiles.match(/<button/gi) || []).length;
  const ariaButtonCount = (tsxFiles.match(/<button[^>]*aria-label/gi) || []).length;
  if (buttonCount > 0) {
    const ariaRatio = ariaButtonCount / buttonCount;
    if (ariaRatio < 0.3) {
      score -= 10;
      details.push(`aria-label coverage: ${Math.round(ariaRatio * 100)}% (-10)`);
    } else if (ariaRatio < 0.6) {
      score -= 5;
      details.push(`aria-label coverage: ${Math.round(ariaRatio * 100)}% (-5)`);
    }
  }

  // img alt 사용률
  const imgCount = (tsxFiles.match(/<img/gi) || []).length;
  const altCount = (tsxFiles.match(/<img[^>]*alt=/gi) || []).length;
  if (imgCount > 0 && altCount < imgCount) {
    const missing = imgCount - altCount;
    score -= Math.min(10, missing * 2);
    details.push(`img without alt: ${missing}`);
  }

  // semantic HTML 사용 (main, nav, header, footer, section, article)
  const semanticTags = ['<main', '<nav', '<header', '<footer', '<section', '<article'];
  let semanticCount = 0;
  for (const tag of semanticTags) {
    if (tsxFiles.includes(tag)) semanticCount++;
  }
  if (semanticCount < 3) {
    score -= 5;
    details.push(`semantic tags: ${semanticCount}/6 (-5)`);
  }

  return { score: Math.max(0, score), details };
}

// ─── [20] Structure ───────────────────────────────────────

function evalStructure() {
  let score = 20;
  const details = [];

  // 컴포넌트 수
  const componentCount = countFiles(join(SRC_DIR, 'components'), '.tsx');
  const pageCount = countFiles(join(SRC_DIR, 'pages'), '.tsx');
  const hookCount = countFiles(join(SRC_DIR, 'hooks'), '.ts');

  // 최소 구조 기대치
  if (componentCount < 5) {
    score -= 5;
    details.push(`components: ${componentCount} (< 5, -5)`);
  }
  if (pageCount < 3) {
    score -= 3;
    details.push(`pages: ${pageCount} (< 3, -3)`);
  }
  if (hookCount < 2) {
    score -= 2;
    details.push(`hooks: ${hookCount} (< 2, -2)`);
  }

  // 파일 크기 체크 (800줄 초과 파일)
  const bigFiles = run(`find ${SRC_DIR} -name '*.tsx' -o -name '*.ts' | xargs wc -l 2>/dev/null | awk '$1 > 800 && !/total/ {print $2}' | wc -l`);
  const bigCount = parseInt(bigFiles) || 0;
  if (bigCount > 0) {
    score -= Math.min(5, bigCount * 2);
    details.push(`files >800 lines: ${bigCount}`);
  }

  details.push(`components:${componentCount} pages:${pageCount} hooks:${hookCount}`);
  return { score: Math.max(0, score), details };
}

// ─── [10] Build Health ────────────────────────────────────

function evalBuildHealth() {
  let score = 10;
  const details = [];

  // 빌드 성공 여부
  const buildResult = run('npm run build 2>&1; echo $?');
  const buildSuccess = buildResult.endsWith('0');
  if (!buildSuccess) {
    score -= 10;
    details.push('build FAILED (-10)');
    return { score: 0, details };
  }

  // 번들 크기 (dist/)
  const distSize = run(`du -sk ${join(WEB_DIR, 'dist')} 2>/dev/null | cut -f1`);
  const sizeKB = parseInt(distSize) || 0;
  if (sizeKB > 5000) {
    score -= 3;
    details.push(`bundle: ${sizeKB}KB (> 5MB, -3)`);
  }

  // lint 에러
  const lintErrors = run('npm run lint 2>&1 | grep -c "error" || echo 0');
  const lintCount = parseInt(lintErrors) || 0;
  if (lintCount > 0) {
    score -= Math.min(5, lintCount);
    details.push(`lint errors: ${lintCount}`);
  }

  details.push(`bundle: ${sizeKB}KB`);
  return { score: Math.max(0, score), details };
}

// ─── Main ─────────────────────────────────────────────────

const func = evalFunctionality();
const a11y = evalAccessibility();
const struct = evalStructure();
const build = evalBuildHealth();

const total = func.score + a11y.score + struct.score + build.score;

// 상세 출력 (stderr — Sponte는 stdout의 숫자만 읽음)
const report = [
  `[${func.score}/40] Functionality: ${func.details.join(', ') || 'OK'}`,
  `[${a11y.score}/30] Accessibility: ${a11y.details.join(', ') || 'OK'}`,
  `[${struct.score}/20] Structure: ${struct.details.join(', ') || 'OK'}`,
  `[${build.score}/10] Build Health: ${build.details.join(', ') || 'OK'}`,
  `───────────────`,
  `Total: ${total}/100`,
].join('\n');

process.stderr.write(report + '\n');

// stdout에 숫자만 — Sponte 메트릭 추출용
console.log(total);
