#!/usr/bin/env bash
# Sponte Review Quality Metric
# Measures the quality of agent-harness code review report
# Output: review_score=NN (0-100)

set -euo pipefail

REPORT=".gido/sponte/code/reports/agent-harness-review.md"

if [ ! -f "$REPORT" ]; then
  echo "review_score=0"
  exit 0
fi

REPORT_LINES=$(wc -l < "$REPORT" | tr -d ' ')

# --- 1. Coverage (30%) — 20 key files mentioned ---
TOTAL=0; COVERED=0
for f in cli.rs guardrail.rs permission.rs safety.rs pathing.rs main.rs state.rs db.rs crypto.rs feed.rs engine.rs monica.rs openai.rs claude.rs context.rs types.rs chat.rs ChatWindow.jsx App.jsx SettingsModal.jsx; do
  TOTAL=$((TOTAL+1))
  grep -q "$f" "$REPORT" 2>/dev/null && COVERED=$((COVERED+1))
done
COV_SCORE=$((COVERED * 100 / TOTAL))

# --- 2. Issues (25%) — severity markers, 20+ = 100 ---
C=$(grep -ci "CRITICAL" "$REPORT" 2>/dev/null || echo 0)
H=$(grep -ci "HIGH" "$REPORT" 2>/dev/null || echo 0)
M=$(grep -ci "MEDIUM" "$REPORT" 2>/dev/null || echo 0)
L=$(grep -ci "LOW" "$REPORT" 2>/dev/null || echo 0)
T=$((C+H+M+L))
[ "$T" -ge 20 ] && ISS=100 || ISS=$((T * 100 / 20))

# --- 3. Categories (25%) — 6+ = 100 ---
CAT=0
for c in "보안" "성능" "아키텍처" "에러" "테스트" "코드 품질" "Security" "Performance" "Architecture" "Error" "Test" "Quality"; do
  grep -qi "$c" "$REPORT" 2>/dev/null && CAT=$((CAT+1))
done
[ "$CAT" -ge 6 ] && CAT_SCORE=100 || CAT_SCORE=$((CAT * 100 / 6))

# --- 4. Depth (20%) — 500+ lines = 100 ---
[ "$REPORT_LINES" -ge 500 ] && DEP=100 || DEP=$((REPORT_LINES * 100 / 500))

SCORE=$(( (COV_SCORE*30 + ISS*25 + CAT_SCORE*25 + DEP*20) / 100 ))

echo "coverage=$COV_SCORE (${COVERED}/${TOTAL})"
echo "issues=$ISS (${T}: ${C}C/${H}H/${M}M/${L}L)"
echo "categories=$CAT_SCORE (${CAT})"
echo "depth=$DEP (${REPORT_LINES} lines)"
echo "review_score=$SCORE"
