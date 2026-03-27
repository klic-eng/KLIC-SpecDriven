import { readdirSync, readFileSync, statSync } from 'fs';
import { join } from 'path';

function findFiles(dir) {
  const results = [];
  for (const item of readdirSync(dir)) {
    const full = join(dir, item);
    const stat = statSync(full);
    if (stat.isDirectory()) results.push(...findFiles(full));
    else if (item.match(/\.tsx?$/)) results.push(full);
  }
  return results;
}

const regex = /<button[^>]*class[^>]*(?:h-[2-9]|p-1|p-2)[^>]*>/gi;
let total = 0;
for (const f of findFiles('./src')) {
  const content = readFileSync(f, 'utf8');
  const matches = content.match(regex);
  if (matches) {
    console.log(f.replace('./src/', ''), matches.length);
    matches.forEach(m => {
      const trigger = m.match(/(?:p-1|p-2|h-[2-9])/g);
      console.log(' trigger:', trigger, 'context:', m.substring(0, 100).replace(/\n/g, '\\n'));
    });
    total += matches.length;
  }
}
console.log('Total:', total);
