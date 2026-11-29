// the-rule-files-prose-walked.ts
// Counts the breaks inside paragraphs of one Markdown file and classes each break that falls at no
// semantic boundary, by the first token of the next line's prose. It reads a copy of the file at the
// survey commit, made with `git show bc5b4ca2ba:AGENTS.md > <root>/AGENTS.md`.
// This is a line walker, not the linter: it reads no syntax tree and lays no paragraph out, so its
// figures are indicative and the survey's rustdoc reader is what counts for the corpus.
// Run: node the-rule-files-prose-walked.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from `the-rule-files-prose-walked.py`;
// both print the same bytes on the same copy.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const path: string = join(process.argv[2]!, 'AGENTS.md');
const CLOSERS: string = '"\')\]}”’»›';
const BREAK_POINTS: string = ',.;:?!';
const CONJUNCTIONS: ReadonlySet<string> = new Set(
  (
    'and but or nor yet so for because although though while when where which who whom whose that if unless' +
    ' until since as before after whether than then plus versus via'
  ).split(' '),
);

/** Whether a line's last visible character is one the rule counts as a semantic boundary. */
function endsAtBreakPoint(text: string): boolean {
  let stripped: string = text.trimEnd();
  while (stripped.length > 0 && CLOSERS.includes(stripped.at(-1)!)) {
    stripped = stripped.slice(0, -1);
  }
  return stripped.length > 0 && BREAK_POINTS.includes(stripped.at(-1)!);
}

/** Whether a line starts a block rather than continuing a paragraph. */
function startsBlock(text: string): boolean {
  const stripped: string = text.trim();
  if (stripped.length === 0) {
    return false;
  }
  if ('>#|'.includes(stripped[0]!)) {
    return true;
  }
  return /^(```|~~~|[-*+] |\d+[.)]|[A-Z0-9]{3}:)/u.test(stripped);
}

/** The class of a break, read from the first token of the next line and the end of the one before it. */
function classify(
  nextText: string,
  previousText: string,
): string {
  const text: string = nextText.trim();
  if (startsBlock(text)) {
    return 'block-marker';
  }
  if (text.startsWith('(')) {
    return 'parenthesis';
  }
  if (text.length > 0 && '`*_~[!'.includes(text[0]!)) {
    return 'inline-span';
  }
  const first: RegExpExecArray | null = /[A-Za-z]+/u.exec(text);
  if (first !== null && CONJUNCTIONS.has(first[0].toLowerCase())) {
    return 'conjunction';
  }
  const previous: string = previousText.trimEnd();
  if (previous.endsWith('--') || previous.endsWith('—') || previous.endsWith('–')) {
    return 'dash';
  }
  return 'ordinary';
}

/** Whether a line continues a paragraph: not blank, not a block start and not a thematic break. */
function isParagraphLine(line: string): boolean {
  const stripped: string = line.trim();
  return stripped.length > 0 && !startsBlock(stripped) && !stripped.startsWith('---');
}

/** Whether a line ends in a dash. */
function endsInDash(line: string): boolean {
  const stripped: string = line.trim();
  return stripped.endsWith('--') || stripped.endsWith('—') || stripped.endsWith('–');
}

const lines: string[] = readFileSync(path, 'utf8').split('\n');
const paragraph: boolean[] = lines.map(isParagraphLine);
let breaks: number = 0;
const noBoundary: { line: number; kind: string; text: string }[] = [];
let dashes: number = 0;
for (const line of lines) {
  if (endsInDash(line)) {
    dashes += 1;
  }
}
for (let index = 1; index < lines.length; index += 1) {
  // the break between line index and the line before it, when both are paragraph lines
  if (!(paragraph[index]! && paragraph[index - 1]!)) {
    continue;
  }
  breaks += 1;
  if (!endsAtBreakPoint(lines[index - 1]!)) {
    noBoundary.push({
      line: index,
      kind: classify(lines[index]!, lines[index - 1]!),
      text: lines[index - 1]!.trim(),
    });
  }
}

const counts: Map<string, number> = new Map<string, number>();
for (const entry of noBoundary) {
  counts.set(entry.kind, (counts.get(entry.kind) ?? 0) + 1);
}

console.log('file: ' + path);
console.log('breaks inside paragraphs: ' + breaks);
console.log('breaks at no boundary: ' + noBoundary.length);
for (const kind of ['block-marker', 'conjunction', 'dash', 'inline-span', 'ordinary', 'parenthesis']) {
  console.log('  ' + kind + ': ' + (counts.get(kind) ?? 0));
}
console.log('lines ending in a dash: ' + dashes);
console.log();
console.log('each break at no boundary, with the line it ends:');
for (const entry of noBoundary) {
  console.log('  line ' + entry.line + ' [' + entry.kind + '] ' + entry.text.slice(0, 110));
}
console.log();
console.log(
  "a break before a conjunction or a parenthesis is not a break the rule's fixer writes: it writes only",
);
console.log('after one of its six characters, so those two kinds cannot be its output in this file');
