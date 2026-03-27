#!/usr/bin/env node
/**
 * GIDO UI Quality Evaluator v2
 *
 * gstack 컨셉 + Minimalist Monochrome 디자인 시스템 기반
 *
 * 점수 체계 (100점 만점):
 *   [30] Functionality  — 콘솔 에러, TS 에러, 테스트 통과
 *   [25] Design System  — 디자인 시스템 준수도 (색상, radius, shadow, 타이포, 트랜지션)
 *   [20] Accessibility  — focus-visible, aria, semantic HTML, skip link, 터치 타겟
 *   [15] Structure      — 컴포넌트 수, 파일 크기, 코드 분할
 *   [10] Build Health   — 빌드 성공, 번들 크기, 린트 에러
 */

import { execSync } from 'child_process';
import { readFileSync, readdirSync, existsSync } from 'fs';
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

/** Concatenate all TSX/CSS source files for static analysis */
function getAllSource() {
  const tsx = run(`find ${SRC_DIR} -name '*.tsx' -exec cat {} + 2>/dev/null`);
  const css = run(`find ${SRC_DIR} -name '*.css' -exec cat {} + 2>/dev/null`);
  return { tsx, css, all: tsx + '\n' + css };
}

// ─── [30] Functionality ───────────────────────────────────

function evalFunctionality() {
  let score = 30;
  const details = [];

  // 1. Lightpanda DOM check
  const hasLightpanda = run('which lightpanda');
  if (hasLightpanda) {
    const distIndex = join(WEB_DIR, 'dist', 'index.html');
    if (existsSync(distIndex)) {
      const dump = run(`lightpanda fetch --dump semantic_tree file://${distIndex} 2>&1`);
      if (!dump || dump.length < 50) {
        score -= 8;
        details.push('semantic tree empty (-8)');
      }
    }
  }

  // 2. TypeScript 에러
  const tscOutput = run('npx tsc --noEmit 2>&1 | grep -c "error TS" || echo 0');
  const tsErrors = parseInt(tscOutput) || 0;
  if (tsErrors > 0) {
    const penalty = Math.min(15, tsErrors * 2);
    score -= penalty;
    details.push(`tsc errors: ${tsErrors} (-${penalty})`);
  }

  // 3. 테스트 통과율
  const testOutput = run('npx vitest run 2>&1 | tail -5');
  const failMatch = testOutput.match(/(\d+)\s*(failed|FAIL)/i);
  const failed = failMatch ? parseInt(failMatch[1]) : 0;
  if (failed > 0) {
    score -= Math.min(10, failed * 3);
    details.push(`test failures: ${failed}`);
  }

  return { score: Math.max(0, score), details };
}

// ─── [25] Design System ──────────────────────────────────

function evalDesignSystem(src) {
  let score = 25;
  const details = [];

  // 1. border-radius 금지 — rounded-* 클래스 사용 위반 (/5)
  const roundedMatches = (src.all.match(/rounded-(?!none)\w+/g) || []);
  // CSS border-radius 위반도 체크
  const cssRadiusMatches = (src.css.match(/border-radius\s*:\s*(?!0)/g) || []);
  const radiusViolations = roundedMatches.length + cssRadiusMatches.length;
  if (radiusViolations > 0) {
    const penalty = Math.min(5, Math.ceil(radiusViolations / 10));
    score -= penalty;
    details.push(`rounded violations: ${radiusViolations} (-${penalty})`);
  }

  // 2. 색상 제한 — 허용: #000, #fff, #f5f5f5, #525252, #e5e5e5 + CSS vars (/5)
  const ALLOWED_COLORS = new Set([
    '#000', '#000000', '#fff', '#ffffff', '#f5f5f5', '#525252', '#e5e5e5',
    'black', 'white', 'transparent', 'currentcolor', 'inherit',
  ]);
  // hex 색상 추출 (CSS/Tailwind에서)
  const hexColors = (src.all.match(/#[0-9a-fA-F]{3,8}\b/g) || []);
  const violations = hexColors.filter(c => {
    const norm = c.toLowerCase().replace(/^#([0-9a-f])\1([0-9a-f])\2([0-9a-f])\3$/, '#$1$2$3');
    return !ALLOWED_COLORS.has(norm) && !ALLOWED_COLORS.has(c.toLowerCase());
  });
  // Tailwind color classes (bg-blue-500, text-red-300 etc.) — non-black/white/gray
  const colorClasses = (src.tsx.match(/(?:bg|text|border|ring)-(?:red|blue|green|yellow|purple|pink|orange|indigo|teal|cyan|emerald|violet|fuchsia|rose|amber|lime|sky)-\d+/g) || []);
  const colorViolations = violations.length + colorClasses.length;
  if (colorViolations > 0) {
    const penalty = Math.min(5, Math.ceil(colorViolations / 5));
    score -= penalty;
    details.push(`color violations: ${colorViolations} (-${penalty})`);
  }

  // 3. 그림자 금지 — shadow-* 사용 위반 (/5)
  const shadowMatches = (src.all.match(/shadow-(?!none)\w+/g) || []);
  const cssShadowMatches = (src.css.match(/box-shadow\s*:\s*(?!none)/g) || []);
  const shadowViolations = shadowMatches.length + cssShadowMatches.length;
  if (shadowViolations > 0) {
    const penalty = Math.min(5, Math.ceil(shadowViolations / 5));
    score -= penalty;
    details.push(`shadow violations: ${shadowViolations} (-${penalty})`);
  }

  // 4. serif 폰트 사용 여부 (/3)
  const hasSerif = src.all.includes('Playfair') || src.all.includes('Source Serif')
    || src.all.includes('Georgia') || src.all.includes('font-serif')
    || src.css.includes('serif');
  if (!hasSerif) {
    score -= 3;
    details.push('no serif font (-3)');
  }

  // 5. 오버사이즈 타이포 — text-5xl 이상 존재 (/3)
  const largeType = (src.tsx.match(/text-[5-9]xl/g) || []);
  if (largeType.length === 0) {
    score -= 3;
    details.push('no oversized typography (-3)');
  }

  // 6. transition 100ms 이하만 (/2)
  const slowTransitions = (src.all.match(/duration-(?:200|300|500|700|1000)/g) || []);
  if (slowTransitions.length > 3) {
    score -= 2;
    details.push(`slow transitions: ${slowTransitions.length} (-2)`);
  }

  // 7. 수평 구분선 사용 — border-t 또는 <hr (/2)
  const hasDividers = src.tsx.includes('border-t') || src.tsx.includes('<hr')
    || src.tsx.includes('border-b-') || src.css.includes('border-top');
  if (!hasDividers) {
    score -= 2;
    details.push('no horizontal dividers (-2)');
  }

  return { score: Math.max(0, score), details };
}

// ─── [20] Accessibility ──────────────────────────────────

function evalAccessibility(src) {
  let score = 20;
  const details = [];

  // 1. focus-visible 사용 (/5)
  const focusVisible = (src.tsx.match(/focus-visible/g) || []).length;
  if (focusVisible === 0) {
    score -= 5;
    details.push('no focus-visible styles (-5)');
  } else if (focusVisible < 5) {
    score -= 2;
    details.push(`focus-visible: ${focusVisible} instances (-2)`);
  }

  // 2. aria-label 커버리지 (/4)
  const buttonCount = (src.tsx.match(/<button/gi) || []).length;
  const ariaButtonCount = (src.tsx.match(/<button[^>]*aria-label/gi) || []).length;
  if (buttonCount > 0) {
    const ariaRatio = ariaButtonCount / buttonCount;
    if (ariaRatio < 0.3) {
      score -= 4;
      details.push(`aria-label: ${Math.round(ariaRatio * 100)}% (-4)`);
    } else if (ariaRatio < 0.6) {
      score -= 2;
      details.push(`aria-label: ${Math.round(ariaRatio * 100)}% (-2)`);
    }
  }

  // 3. img alt 속성 (/3)
  const imgCount = (src.tsx.match(/<img/gi) || []).length;
  const altCount = (src.tsx.match(/<img[^>]*alt=/gi) || []).length;
  if (imgCount > 0 && altCount < imgCount) {
    const missing = imgCount - altCount;
    score -= Math.min(3, missing);
    details.push(`img without alt: ${missing}`);
  }

  // 4. semantic HTML (/3)
  const semanticTags = ['<main', '<nav', '<header', '<footer', '<section', '<article'];
  let semanticCount = 0;
  for (const tag of semanticTags) {
    if (src.tsx.includes(tag)) semanticCount++;
  }
  if (semanticCount < 3) {
    score -= 3;
    details.push(`semantic tags: ${semanticCount}/6 (-3)`);
  }

  // 5. skip link 존재 (/2)
  const hasSkipLink = src.tsx.includes('skip') && (src.tsx.includes('#main') || src.tsx.includes('#content'));
  if (!hasSkipLink) {
    score -= 2;
    details.push('no skip link (-2)');
  }

  // 6. 터치 타겟 44px — min-h-11 또는 h-11+ 사용 (/3)
  // Tailwind h-11 = 44px, p-3 on button ≈ 44px touch target
  const smallButtons = (src.tsx.match(/<button[^>]*class[^>]*(?:h-[2-9]|p-1|p-2)[^>]*>/gi) || []);
  if (smallButtons.length > 5) {
    score -= 3;
    details.push(`small touch targets: ~${smallButtons.length} (-3)`);
  }

  return { score: Math.max(0, score), details };
}

// ─── [15] Structure ──────────────────────────────────────

function evalStructure() {
  let score = 15;
  const details = [];

  const componentCount = countFiles(join(SRC_DIR, 'components'), '.tsx');
  const pageCount = countFiles(join(SRC_DIR, 'pages'), '.tsx');
  const hookCount = countFiles(join(SRC_DIR, 'hooks'), '.ts');

  if (componentCount < 5) {
    score -= 4;
    details.push(`components: ${componentCount} (< 5, -4)`);
  }
  if (pageCount < 3) {
    score -= 3;
    details.push(`pages: ${pageCount} (< 3, -3)`);
  }
  if (hookCount < 2) {
    score -= 2;
    details.push(`hooks: ${hookCount} (< 2, -2)`);
  }

  // 800줄 초과 파일
  const bigFiles = run(`find ${SRC_DIR} -name '*.tsx' -o -name '*.ts' | xargs wc -l 2>/dev/null | awk '$1 > 800 && !/total/ {print $2}' | wc -l`);
  const bigCount = parseInt(bigFiles) || 0;
  if (bigCount > 0) {
    score -= Math.min(4, bigCount * 2);
    details.push(`files >800 lines: ${bigCount}`);
  }

  // CSS 변수 중앙화 — index.css에 --foreground/--background 정의
  const indexCSS = run(`cat ${join(SRC_DIR, 'index.css')} 2>/dev/null`);
  const hasCSSVars = indexCSS.includes('--foreground') || indexCSS.includes('--background');
  if (!hasCSSVars) {
    score -= 2;
    details.push('no CSS variables centralized (-2)');
  }

  details.push(`components:${componentCount} pages:${pageCount} hooks:${hookCount}`);
  return { score: Math.max(0, score), details };
}

// ─── [10] Build Health ───────────────────────────────────

function evalBuildHealth() {
  let score = 10;
  const details = [];

  const buildResult = run('npm run build 2>&1; echo $?');
  const buildSuccess = buildResult.endsWith('0');
  if (!buildSuccess) {
    score -= 10;
    details.push('build FAILED (-10)');
    return { score: 0, details };
  }

  const distSize = run(`du -sk ${join(WEB_DIR, 'dist')} 2>/dev/null | cut -f1`);
  const sizeKB = parseInt(distSize) || 0;
  if (sizeKB > 5000) {
    score -= 3;
    details.push(`bundle: ${sizeKB}KB (> 5MB, -3)`);
  }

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

const src = getAllSource();

const func = evalFunctionality();
const design = evalDesignSystem(src);
const a11y = evalAccessibility(src);
const struct = evalStructure();
const build = evalBuildHealth();

const total = func.score + design.score + a11y.score + struct.score + build.score;

const report = [
  `[${func.score}/30] Functionality: ${func.details.join(', ') || 'OK'}`,
  `[${design.score}/25] Design System: ${design.details.join(', ') || 'OK'}`,
  `[${a11y.score}/20] Accessibility: ${a11y.details.join(', ') || 'OK'}`,
  `[${struct.score}/15] Structure: ${struct.details.join(', ') || 'OK'}`,
  `[${build.score}/10] Build Health: ${build.details.join(', ') || 'OK'}`,
  `───────────────`,
  `Total: ${total}/100`,
].join('\n');

process.stderr.write(report + '\n');
console.log(total);
