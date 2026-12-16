// the-examples-checked-against-their-files.ts
// Checks, for every break the proposal quotes, that the line the proposal names is the line the break
// ends at, that the quotation the proposal prints is that file's own lines, and measures the class,
// the clause width, the forced flag and the word counts.
// The quoted text is read from the file here, never retyped, so this output is the text to quote.
// Reads copies of the files at the survey commit: make them with
//   git show bc5b4ca2ba:<path> > <root>/<path>
// and pass <root>. Run: node the-examples-checked-against-their-files.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from
// `the-examples-checked-against-their-files.py`; both print the same bytes on the same copies.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const root: string = process.argv[2]!;
const CLOSERS: string = '"\')\]}”’»›';
const BREAK_POINTS: string = ',.;:?!';
const CONJUNCTIONS: ReadonlySet<string> = new Set(
  (
    'and but or nor yet so for because although though while when where which who whom whose that if unless' +
    ' until since as before after whether than then plus versus via'
  ).split(' '),
);
const LIMIT: number = 120;

/** Whether a line's last visible character is one the rule counts as a semantic boundary. */
function endsAtBreakPoint(text: string): boolean {
  let stripped: string = text.trimEnd();
  while (stripped.length > 0 && CLOSERS.includes(stripped.at(-1)!)) {
    stripped = stripped.slice(0, -1);
  }
  return stripped.length > 0 && BREAK_POINTS.includes(stripped.at(-1)!);
}

/** The prose of a line: a Rust doc comment's markers are taken off, and any other line stands as it is. */
function prose(
  line: string,
  isRust: boolean,
): string {
  if (!isRust) {
    return line;
  }
  return line.replace(/^\s*\/\/\/\s?/u, '');
}

/** The class of a break, read from the first token of the next line's prose and the end of the previous one's. */
function classify(
  nextProse: string,
  previousProse: string,
): string {
  const text: string = nextProse.trim();
  if ('>#|'.includes(text.slice(0, 1))) {
    return 'block-marker';
  }
  if (/^(?:```|~~~|[-*+] |\d+[.)] )/u.test(text)) {
    return 'block-marker';
  }
  if (text.startsWith('(')) {
    return 'parenthesis';
  }
  if ('`*_~[!'.includes(text.slice(0, 1))) {
    return 'inline-span';
  }
  const first: RegExpExecArray | null = /^[A-Za-z]+/u.exec(text);
  if (first !== null && CONJUNCTIONS.has(first[0].toLowerCase())) {
    return 'conjunction';
  }
  const previous: string = previousProse.trimEnd();
  if (previous.endsWith('--') || previous.endsWith('—') || previous.endsWith('–')) {
    return 'dash';
  }
  return 'ordinary';
}

/** How many words a text holds, as Python's `str.split` counts them. */
function wordCount(text: string): number {
  const trimmed: string = text.trim();
  if (trimmed.length === 0) {
    return 0;
  }
  return trimmed.split(/\s+/u).length;
}

/** How Python's `repr` writes a value this script compares. */
function pythonRepr(value: number | boolean | string | null): string {
  if (value === null) {
    return 'None';
  }
  if (typeof value === 'boolean') {
    return value ? 'True' : 'False';
  }
  if (typeof value === 'number') {
    return value.toString();
  }
  return "'" + value + "'";
}

/** One break the proposal quotes, with the figures it prints beside it, `null` where it prints none. */
type Example = {
  label: string;
  path: string;
  number: number;
  first: number;
  last: number;
  wantClass: string | null;
  wantWidth: number | null;
  wantForced: boolean | null;
  wantOwn: number | null;
  wantNext: number | null;
};

// label, path, the line the break ends at, the first and last line quoted, then the figures the
// proposal prints (null where it prints none).
const EXAMPLES: readonly Example[] = [
  { label: 'A, doc', path: 'doc/philosophy/agents.md', number: 313, first: 312, last: 314, wantClass: 'ordinary', wantWidth: 107, wantForced: false, wantOwn: 11, wantNext: 2 },
  { label: 'A, Rust doc', path: 'package/git-policy/cli/src/native/service/wait_ceilings.rs', number: 71, first: 70, last: 72, wantClass: 'ordinary', wantWidth: 48, wantForced: false, wantOwn: 8, wantNext: 1 },
  { label: 'B, doc', path: 'doc/philosophy/agents.md', number: 606, first: 605, last: 607, wantClass: 'ordinary', wantWidth: 41, wantForced: false, wantOwn: 2, wantNext: 5 },
  { label: 'B, Rust doc', path: 'package/git-policy/cli/src/native/service/wait_ceilings.rs', number: 192, first: 191, last: 193, wantClass: 'ordinary', wantWidth: 54, wantForced: false, wantOwn: 2, wantNext: 7 },
  { label: 'D leaves (forced)', path: 'doc/philosophy/agents.md', number: 180, first: 180, last: 181, wantClass: null, wantWidth: 129, wantForced: true, wantOwn: null, wantNext: null },
  { label: 'F1', path: '.agents/skills/android-emulator/SKILL.md', number: 22, first: 22, last: 23, wantClass: 'inline-span', wantWidth: 162, wantForced: true, wantOwn: null, wantNext: 1 },
  { label: 'F2', path: '.agents/skills/css/SKILL.md', number: 170, first: 170, last: 171, wantClass: 'conjunction', wantWidth: 83, wantForced: false, wantOwn: 2, wantNext: 8 },
  { label: 'kind block-marker', path: 'doc/audit/tech-mold-linker-vet-2026-10-05.md', number: 786, first: 786, last: 787, wantClass: 'block-marker', wantWidth: null, wantForced: null, wantOwn: null, wantNext: null },
  { label: 'kind parenthesis', path: '.agents/skills/choosing-technology/SKILL.md', number: 151, first: 151, last: 152, wantClass: 'parenthesis', wantWidth: 128, wantForced: true, wantOwn: null, wantNext: 3 },
  { label: 'kind inline-span', path: '.agents/skills/android-emulator/SKILL.md', number: 22, first: 22, last: 23, wantClass: 'inline-span', wantWidth: 162, wantForced: true, wantOwn: null, wantNext: null },
  { label: 'kind conjunction', path: '.agents/skills/css/SKILL.md', number: 170, first: 170, last: 171, wantClass: 'conjunction', wantWidth: 83, wantForced: false, wantOwn: null, wantNext: null },
  { label: 'kind dash', path: '.agents/skills/project-code-review/PHILOSOPHY.md', number: 24, first: 24, last: 25, wantClass: 'dash', wantWidth: null, wantForced: null, wantOwn: null, wantNext: null },
  { label: 'kind ordinary', path: '.agents/skills/css/SKILL.md', number: 54, first: 54, last: 55, wantClass: 'ordinary', wantWidth: 94, wantForced: false, wantOwn: null, wantNext: null },
  { label: 'calibration ordinary', path: '.agents/skills/choosing-technology/SKILL.md', number: 688, first: 688, last: 689, wantClass: 'ordinary', wantWidth: 122, wantForced: true, wantOwn: null, wantNext: null },
];

let problems: number = 0;
for (const example of EXAMPLES) {
  const isRust: boolean = example.path.endsWith('.rs');
  const lines: string[] = readFileSync(join(root, example.path), 'utf8').split('\n');
  const ownRaw: string = lines[example.number - 1]!;
  const nextRaw: string = lines[example.number]!;
  const own: string = prose(ownRaw, isRust);
  const next: string = prose(nextRaw, isRust);

  // the clause: from the previous line ending at a break point through the next one
  let start: number = example.number - 1;
  while (
    start > 0 &&
    prose(lines[start - 1]!, isRust).trim().length > 0 &&
    !endsAtBreakPoint(prose(lines[start - 1]!, isRust))
  ) {
    start -= 1;
  }
  let end: number = example.number;
  while (
    end < lines.length &&
    prose(lines[end]!, isRust).trim().length > 0 &&
    !endsAtBreakPoint(prose(lines[end]!, isRust))
  ) {
    end += 1;
  }
  const clause: string[] = [];
  for (const line of lines.slice(start, end + 1)) {
    clause.push(prose(line, isRust).trim());
  }
  let clauseCharacters: number = 0;
  for (const item of clause) {
    clauseCharacters += item.length;
  }
  const width: number = clauseCharacters + (clause.length - 1) + (isRust ? 1 : 0);
  const kind: string = classify(next, own);
  const ownStartsClause: boolean = start === example.number - 1;

  console.log('== ' + example.label + '  ' + example.path + ':' + example.number);
  console.log('   the quoted text, read from the file:');
  for (let index = example.first - 1; index < example.last; index += 1) {
    console.log('   |' + lines[index]!);
  }
  console.log(
    '   the break ends at line ' +
      example.number +
      " (the quotation's line " +
      (example.number - example.first + 1) +
      ' of ' +
      (example.last - example.first + 1) +
      ')',
  );
  console.log(
    '   class ' +
      kind +
      '; clause ' +
      width +
      ' characters (lines ' +
      (start + 1) +
      '..' +
      (end + 1) +
      '); forced ' +
      (width >= LIMIT ? 'True' : 'False'),
  );
  console.log(
    '   own line ' +
      wordCount(own) +
      ' words; next line ' +
      wordCount(next) +
      ' words; the clause opens on the break line: ' +
      (ownStartsClause ? 'True' : 'False'),
  );
  const measured: readonly (readonly [string, number | boolean | string, number | boolean | string | null])[] = [
    ['class', kind, example.wantClass],
    ['clause width', width, example.wantWidth],
    ['forced', width >= LIMIT, example.wantForced],
    ['own-line words', wordCount(own), example.wantOwn],
    ['next-line words', wordCount(next), example.wantNext],
  ];
  for (const [what, value, printed] of measured) {
    if (printed !== null && value !== printed) {
      problems += 1;
      console.log(
        '   DIFFERS: ' + what + ' measured ' + pythonRepr(value) + ', the proposal printed ' + pythonRepr(printed),
      );
    }
  }
  console.log();
}

console.log('measurements that differ from the proposal: ' + problems);
console.log(
  "the parenthesis class's clause width is the one figure the review did not check; it is measured here",
);
