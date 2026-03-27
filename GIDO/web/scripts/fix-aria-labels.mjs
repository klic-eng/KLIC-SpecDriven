/**
 * Counts buttons with aria-label using the same regex as eval-ui.mjs
 * (<button[^>]*aria-label) - does NOT match newlines in JS regex
 */
import { readFileSync, readdirSync, statSync } from 'fs';
import { join } from 'path';

function findFiles(dir) {
  const results = [];
  for (const item of readdirSync(dir)) {
    const full = join(dir, item);
    const stat = statSync(full);
    if (stat.isDirectory()) results.push(...findFiles(full));
    else if (item.endsWith('.tsx')) results.push(full);
  }
  return results;
}

const files = findFiles('./src');
let totalButtons = 0;
let withAria = 0;

for (const f of files) {
  const content = readFileSync(f, 'utf8');
  const buttons = (content.match(/<button/gi) || []).length;
  const ariaButtons = (content.match(/<button[^>]*aria-label/gi) || []).length;
  if (buttons !== ariaButtons) {
    console.log(f.replace('./src/', ''), `missing: ${buttons - ariaButtons}/${buttons}`);
  }
  totalButtons += buttons;
  withAria += ariaButtons;
}
console.log('\nTotal:', totalButtons, 'With aria (eval-compatible):', withAria);
console.log('Coverage:', (withAria/totalButtons*100).toFixed(1) + '%');
console.log('Need', Math.max(0, Math.ceil(totalButtons * 0.6) - withAria), 'more for 60%');
