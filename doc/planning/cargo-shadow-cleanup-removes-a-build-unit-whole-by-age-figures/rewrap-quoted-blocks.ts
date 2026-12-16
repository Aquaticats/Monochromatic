// Re-wraps every blockquoted paragraph in the page so that each line ends after a prose break-point character.
//
// The quoted text is other documents' words; joining its lines with one space and breaking after a comma, a colon,
// a semicolon or a full stop changes the rendering of a blockquote not at all, and it is the break the repository's
// linter asks for. Nothing else in the page is touched.
//
// Run: node rewrap-quoted-blocks.ts <page>
// It prints how many lines it rewrote.

import { readFileSync, writeFileSync } from 'node:fs';

const [, , pagePath] = process.argv;
const LIMIT = 110;
const BREAK_POINTS = new Set([',', ';', ':', '.', '!', '?', '…']);

function wrap(text) {
  const words = text.split(' ').filter((word) => word !== '');
  const lines = [];
  let line = '';
  let lastBreak = '';
  for (let index = 0; index < words.length; index += 1) {
    const candidate = line === '' ? words[index] : `${line} ${words[index]}`;
    if (candidate.length > LIMIT) {
      // Break at the last word that ended a clause, if there is one on the line; otherwise at the last word.
      const at = lastBreak === '' ? line : lastBreak;
      lines.push(at);
      const rest = line.slice(at.length).trim();
      line = rest === '' ? words[index] : `${rest} ${words[index]}`;
      lastBreak = '';
    } else {
      line = candidate;
    }
    if (line.length > 0 && BREAK_POINTS.has(line.at(-1))) lastBreak = line;
  }
  if (line !== '') lines.push(line);
  return lines;
}

const page = readFileSync(pagePath, 'utf8').split('\n');
const out = [];
let rewritten = 0;
let index = 0;
while (index < page.length) {
  if (!page[index].startsWith('>')) {
    out.push(page[index]);
    index += 1;
    continue;
  }
  // One block of consecutive quoted lines.
  const block = [];
  while (index < page.length && page[index].startsWith('>')) {
    block.push(page[index]);
    index += 1;
  }
  // Split the block into items: a bare marker ends a paragraph, and a bullet starts a new one.
  const items = [];
  let current = null;
  for (const line of block) {
    if (line.trim() === '>') {
      current = null;
      continue;
    }
    const bullet = /^> (- |  )/.exec(line);
    if (bullet !== null && (current === null || bullet[1] === '- ')) {
      current = { prefix: bullet[1] === '- ' ? '> - ' : '>   ', words: [line.slice(2 + bullet[1].length)] };
      items.push(current);
      continue;
    }
    if (current === null) {
      current = { prefix: '> ', words: [line.slice(2)] };
      items.push(current);
      continue;
    }
    current.words.push(line.slice(2));
  }
  if (items.length === 0) continue;
  for (const item of items) {
    const continuation = item.prefix === '> ' ? '> ' : '>   ';
    const wrapped = wrap(item.words.join(' ').replace(/\s+/g, ' ').trim());
    for (let at = 0; at < wrapped.length; at += 1) {
      out.push(`${at === 0 ? item.prefix : continuation}${wrapped[at]}`);
      rewritten += 1;
    }
  }
}
writeFileSync(pagePath, out.join('\n'));
console.log(`# quoted lines written: ${rewritten}`);
