#!/usr/bin/env bash
# Sponte Review Quality Metric
# Measures the quality of agent-harness code review report
# Output: review_score=NN (0-100)

set -euo pipefail

REPORT=".gido/sponte/code/reports/agent-harness-review.md"
TARGET="/mnt/d/DEV/KLIC-Works/agent-harness"

# If no report exists yet, score is 0
if [ ! -f "$REPORT" ]; then
  echo "review_score=0"
  exit 0
fi

REPORT_SIZE=$(wc -c < "$REPORT" | tr -d ' ')
REPORT_LINES=$(wc -l < "$REPORT" | tr -d ' ')

# --- 1. Coverage Score (30%) ---
# Count how many key source files are mentioned in the report
TOTAL_KEY_FILES=0
COVERED_FILES=0

for f in cli.rs guardrail.rs permission.rs safety.rs main.rs state.rs db.rs crypto.rs feed.rs engine.rs monica.rs openai.rs claude.rs context.rs types.rs chat.rs auth.rs ChatWindow.jsx MessageBubble.jsx App.jsx; do
  TOTAL_KEY_FILES=$((TOTAL_KEY_FILES + 1))
  if grep -q "$f" "$REPORT" 2>/dev/null; then
    COVERED_FILES=$((COVERED_FILES + 1))
  fi
done

if [ "$TOTAL_KEY_FILES" -gt 0 ]; then
  COVERAGE_SCORE=$((COVERED_FILES * 100 / TOTAL_KEY_FILES))
else
  COVERAGE_SCORE=0
fi

# --- 2. Issue Count Score (25%) ---
# Count severity markers
CRITICAL_COUNT=$(grep -ci "CRITICAL" "$REPORT" 2>/dev/null || echo 0)
HIGH_COUNT=$(grep -ci "HIGH" "$REPORT" 2>/dev/null || echo 0)
MEDIUM_COUNT=$(grep -ci "MEDIUM" "$REPORT" 2>/dev/null || echo 0)
LOW_COUNT=$(grep -ci "LOW" "$REPORT" 2>/dev/null || echo 0)
TOTAL_ISSUES=$((CRITICAL_COUNT + HIGH_COUNT + MEDIUM_COUNT + LOW_COUNT))

# 20+ issues = 100, 10-19 = proportional, <10 = proportional
if [ "$TOTAL_ISSUES" -ge 20 ]; then
  ISSUE_SCORE=100
elif [ "$TOTAL_ISSUES" -gt 0 ]; then
  ISSUE_SCORE=$((TOTAL_ISSUES * 100 / 20))
else
  ISSUE_SCORE=0
fi

# --- 3. Category Score (25%) ---
# Check for review categories
CATEGORY_COUNT=0
for cat in "보안" "성능" "아키텍처" "에러" "테스트" "코드 품질" "Security" "Performance" "Architecture" "Error" "Test" "Quality"; do
  if grep -qi "$cat" "$REPORT" 2>/dev/null; then
    CATEGORY_COUNT=$((CATEGORY_COUNT + 1))
  fi
done
# Normalize: 6+ categories = 100
if [ "$CATEGORY_COUNT" -ge 6 ]; then
  CATEGORY_SCORE=100
elif [ "$CATEGORY_COUNT" -gt 0 ]; then
  CATEGORY_SCORE=$((CATEGORY_COUNT * 100 / 6))
else
  CATEGORY_SCORE=0
fi

# --- 4. Depth Score (20%) ---
# Based on report length (longer = deeper analysis, up to a point)
# 5000+ lines = 100, proportional below
if [ "$REPORT_LINES" -ge 5000 ]; then
  DEPTH_SCORE=100
elif [ "$REPORT_LINES" -ge 500 ]; then
  DEPTH_SCORE=$((REPORT_LINES * 100 / 5000))
elif [ "$REPORT_LINES" -gt 0 ]; then
  DEPTH_SCORE=$((REPORT_LINES * 100 / 5000))
else
  DEPTH_SCORE=0
fi

# --- Final Score ---
COMBINED=$(( (COVERAGE_SCORE * 30 + ISSUE_SCORE * 25 + CATEGORY_SCORE * 25 + DEPTH_SCORE * 20) / 100 ))

echo "# Review Quality Metrics"
echo "coverage=$COVERAGE_SCORE (${COVERED_FILES}/${TOTAL_KEY_FILES} key files)"
echo "issues=$ISSUE_SCORE (${TOTAL_ISSUES} total: ${CRITICAL_COUNT}C/${HIGH_COUNT}H/${MEDIUM_COUNT}M/${LOW_COUNT}L)"
echo "categories=$CATEGORY_SCORE (${CATEGORY_COUNT} categories)"
echo "depth=$DEPTH_SCORE (${REPORT_LINES} lines)"
echo "review_score=$COMBINED"
