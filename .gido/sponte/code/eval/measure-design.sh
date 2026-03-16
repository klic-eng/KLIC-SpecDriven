set -o pipefail

VARIANT="${1:-variant-a}"
PROTO_DIR=".gido/prototypes/sejong-edu-field-learning"
VARIANT_DIR="$PROTO_DIR/$VARIANT"

SL_ERRORS=0
if [ -d "$VARIANT_DIR/css" ]; then
    SL_ERRORS=$(cd "$VARIANT_DIR" && \
        npx stylelint "css/*.css" --formatter json 2>/dev/null | \
        jq "[.[]?.warnings?.length // 0] | add // 0" 2>/dev/null || echo "0")
fi
SL_ERRORS=${SL_ERRORS:-0}
SL_ERRORS=$(echo "$SL_ERRORS" | tr -d '[:space:]')
if [ "$SL_ERRORS" -ge 10 ] 2>/dev/null; then
    SL_SCORE=0
elif [ "$SL_ERRORS" -gt 0 ] 2>/dev/null; then
    SL_SCORE=$((100 - SL_ERRORS * 10))
else
    SL_SCORE=100
fi

CSS_SIZE=0
if [ -d "$VARIANT_DIR/css" ]; then
    CSS_SIZE=$(cd "$VARIANT_DIR" && find css -name "*.css" -exec cat {} + 2>/dev/null | wc -c || echo "0")
fi
CSS_SIZE=${CSS_SIZE:-0}
CSS_SIZE=$(echo "$CSS_SIZE" | tr -d '[:space:]')
if [ "$CSS_SIZE" -le 20000 ]; then
    CSS_SCORE=100
elif [ "$CSS_SIZE" -ge 60000 ]; then
    CSS_SCORE=0
else
    CSS_SCORE=$((100 - (CSS_SIZE - 20000) / 400))
fi

HTML_SCORE=100
HTML_FILE="$VARIANT_DIR/index.html"
if [ -f "$HTML_FILE" ]; then
    if ! grep -q 'lang=' "$HTML_FILE" 2>/dev/null; then
        HTML_SCORE=$((HTML_SCORE - 10))
    fi
    if ! grep -q 'viewport' "$HTML_FILE" 2>/dev/null; then
        HTML_SCORE=$((HTML_SCORE - 10))
    fi
    if ! grep -q '<title>' "$HTML_FILE" 2>/dev/null; then
        HTML_SCORE=$((HTML_SCORE - 10))
    fi
fi
HTML_SCORE=$((HTML_SCORE > 0 ? HTML_SCORE : 0))

JS_SIZE=0
if [ -d "$VARIANT_DIR/js" ]; then
    JS_SIZE=$(cd "$VARIANT_DIR" && find js -name "*.js" -exec cat {} + 2>/dev/null | wc -c || echo "0")
fi
JS_SIZE=${JS_SIZE:-0}
JS_SIZE=$(echo "$JS_SIZE" | tr -d '[:space:]')
if [ "$JS_SIZE" -le 20000 ]; then
    JS_SCORE=100
elif [ "$JS_SIZE" -ge 80000 ]; then
    JS_SCORE=0
else
    JS_SCORE=$((100 - (JS_SIZE - 20000) / 600))
fi

COMBINED=$(( (SL_SCORE * 30 + CSS_SCORE * 25 + HTML_SCORE * 25 + JS_SCORE * 20) / 100 ))

echo "design_score=$COMBINED"
echo "# Details: stylelint=$SL_SCORE css=$CSS_SCORE html=$HTML_SCORE js=$JS_SCORE"
echo "# Raw: sl_errors=$SL_ERRORS css_bytes=$CSS_SIZE js_bytes=$JS_SIZE"
