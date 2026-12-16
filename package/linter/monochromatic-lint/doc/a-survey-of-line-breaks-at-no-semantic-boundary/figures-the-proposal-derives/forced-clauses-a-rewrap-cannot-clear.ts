// forced-clauses-a-rewrap-cannot-clear.ts
// Existence check: a forced clause (120 characters or wider once joined) of three words or fewer has no
// rewrap that clears a finding of the short-line or the short-next-line predicate, because every line of
// such a rewrap holds one or two words and ends at no boundary. If every position a break could take in
// the clause is of a class some answer to the kinds question permits, then that answer clears it.
// Reads copies of the files at the survey commit under <root>/doc-audit (made with git show, one file a
// basename). Run: node forced-clauses-a-rewrap-cannot-clear.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from
// `forced-clauses-a-rewrap-cannot-clear.py`; both print the same bytes on the same copies.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root: string = join(process.argv[2]!, 'doc-audit');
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

/** Whether a line starts a block rather than continuing a paragraph. */
function startsBlock(text: string): boolean {
  const stripped: string = text.trim();
  return '>#|'.includes(stripped.slice(0, 1)) || /^(?:```|~~~|[-*+] |\d+[.)] )/u.test(stripped);
}

/** The class of a break, read from the first token of the next line's prose and the end of the previous one's. */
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
  if ('`*_~[!'.includes(text.slice(0, 1))) {
    return 'inline-span';
  }
  const first: RegExpExecArray | null = /^[A-Za-z]+/u.exec(text);
  if (first !== null && CONJUNCTIONS.has(first[0].toLowerCase())) {
    return 'conjunction';
  }
  const previous: string = previousText.trimEnd();
  if (previous.endsWith('--') || previous.endsWith('—') || previous.endsWith('–')) {
    return 'dash';
  }
  return 'ordinary';
}

/** A clause: the file it is in, the line its first line is, its width and its words. */
type Clause = {
  name: string;
  firstLine: number;
  width: number;
  words: string[];
};

// A paragraph is a run of non-blank lines whose first line is not a heading, a fence, a table row or a
// list marker; a clause is the run of lines from one ending at a break point to the next one.
const clauses: { name: string; firstLine: number; lines: string[] }[] = [];
const files: string[] = readdirSync(root).sort();
for (const name of files) {
  const lines: string[] = readFileSync(join(root, name), 'utf8').split('\n');
  let inParagraph: boolean = false;
  let clause: string[] = [];
  for (let index = 0; index < lines.length; index += 1) {
    const line: string = lines[index]!;
    const stripped: string = line.trim();
    const block: boolean = startsBlock(stripped) || stripped.startsWith('---');
    if (stripped.length === 0) {
      inParagraph = false;
      continue;
    }
    if (block) {
      inParagraph = false;
      continue;
    }
    if (!inParagraph) {
      inParagraph = true;
      clause = [];
    }
    clause.push(line);
    if (endsAtBreakPoint(line)) {
      if (clause.length >= 2) {
        clauses.push({ name, firstLine: index - clause.length + 2, lines: clause });
      }
      clause = [];
    }
  }
  if (inParagraph && clause.length >= 2) {
    clauses.push({ name, firstLine: lines.length - clause.length + 1, lines: clause });
  }
}

const forced: Clause[] = [];
for (const entry of clauses) {
  const texts: string[] = entry.lines.map(function trimmed(item: string): string {
    return item.trim();
  });
  let characters: number = 0;
  for (const item of texts) {
    characters += item.length;
  }
  const width: number = characters + (texts.length - 1);
  if (width < LIMIT) {
    continue;
  }
  forced.push({
    name: entry.name,
    firstLine: entry.firstLine,
    width,
    words: texts.join(' ').split(/\s+/u),
  });
}

console.log(
  'files read: ' +
    files.length +
    '; clauses of two or more lines: ' +
    clauses.length +
    '; of those forced (width at least ' +
    LIMIT +
    '): ' +
    forced.length,
);
const short: Clause[] = forced.filter(function threeOrFewer(item: Clause): boolean {
  return item.words.length <= 3;
});
const five: Clause[] = forced.filter(function fiveOrFewer(item: Clause): boolean {
  return item.words.length <= 5;
});
console.log(
  'forced clauses of three words or fewer: ' +
    short.length +
    '; of five words or fewer: ' +
    five.length,
);
console.log();
console.log('each forced clause of three words or fewer: the class of the break it would hold at each position');
for (const item of short) {
  const positions: string[] = [];
  const joined: string = item.words.join(' ');
  for (let cut = 1; cut < item.words.length; cut += 1) {
    // the clause as text, with the break before word `cut` of `cut + 1`
    const start: number = item.words.slice(0, cut).join(' ').length;
    positions.push(classify(joined.slice(start + 1), joined.slice(0, start)));
  }
  const onlyOrdinary: boolean = positions.every(function isOrdinary(position: string): boolean {
    return position === 'ordinary';
  });
  console.log(
    item.name +
      ':' +
      item.firstLine +
      ' width ' +
      item.width +
      ', ' +
      item.words.length +
      ' words: ' +
      pythonList(positions) +
      (onlyOrdinary ? '   NO REWRAP CLEARS IT UNDER ANY ANSWER' : ''),
  );
}
console.log();
let everyPositionOrdinary: number = 0;
for (const item of short) {
  if (item.words.length <= 1) {
    continue;
  }
  const joined: string = item.words.join(' ');
  let ordinary: boolean = true;
  for (let cut = 1; cut < item.words.length; cut += 1) {
    const start: number = item.words.slice(0, cut).join(' ').length;
    if (classify(joined.slice(start + 1), joined.slice(0, start)) !== 'ordinary') {
      ordinary = false;
    }
  }
  if (ordinary) {
    everyPositionOrdinary += 1;
  }
}
console.log(
  'of the ' +
    short.length +
    ', clauses whose every position is ordinary-class: ' +
    everyPositionOrdinary,
);

/** How Python prints a list of strings, which is what this script's positions line shows. */
function pythonList(items: readonly string[]): string {
  if (items.length === 0) {
    return '[]';
  }
  return "['" + items.join("', '") + "']";
}
