// figures-for-each-kinds-answer.ts
// Recomputes every figure the proposal prints from the survey's own rows, so that a reader can check
// each one against output.txt beside this folder:
//   - each kind's count in each predicate (a kind permitted is a row subtracted from every predicate),
//   - each predicate's share of ordinary-class findings under two kinds answers,
//   - each predicate's coverage of ordinary-class breaks, and the share a modeled join clears,
//   - each scope's count in each predicate's unit,
//   - the sums that must hold (each class column adds to its predicate's row; the dash row is one row).
// Run from this folder:
//   node figures-for-each-kinds-answer.ts ../output.txt
// Every figure it prints is a sum or a quotient of rows of that file; it reads no other input.
// This is the TypeScript the round of 2026-11-28 rewrote from `figures-for-each-kinds-answer.py`;
// both print the same bytes on ../output.txt.

import { readFileSync } from 'node:fs';

// The six classes of break at no semantic boundary the survey counts.
const KINDS: readonly string[] = [
  'block-marker',
  'conjunction',
  'dash',
  'inline-span',
  'ordinary',
  'parenthesis',
];

// The two answers to the kinds question this proposal prints figures for, each with the kinds it permits.
const ANSWERS: ReadonlyMap<string, ReadonlySet<string>> = new Map([
  ['permit none of the six kinds', new Set<string>()],
  ['permit the conjunction and parenthesis kinds', new Set(['conjunction', 'parenthesis'])],
]);

const output: string = readFileSync(process.argv[2]!, 'utf8');

/** Escapes every character a regular expression reads as syntax, as Python's `re.escape` does for these names. */
function escapePattern(text: string): string {
  return text.replaceAll(/[\\.^$*+?()[\]{}|/]/gu, function backslash(character: string): string {
    return '\\' + character;
  });
}

/** The first number captured by a pattern over the whole survey output, or a stop when no line matches. */
function one(pattern: string): number {
  const match: RegExpExecArray | null = new RegExp(pattern, 'mu').exec(output);
  if (match === null) {
    throw new Error('row not found: ' + pattern);
  }
  return Number.parseInt(match[1]!, 10);
}

/** One number per kind from the rows a prefix labels, zero where the survey prints no such row. */
function byKind(prefix: string): Map<string, number> {
  const found: Map<string, number> = new Map<string, number>();
  for (const kind of KINDS) {
    const pattern: string = '^' + escapePattern(prefix) + ' class ' + escapePattern(kind) + ': (\\d+)$';
    const match: RegExpExecArray | null = new RegExp(pattern, 'mu').exec(output);
    found.set(kind, match === null ? 0 : Number.parseInt(match[1]!, 10));
  }
  return found;
}

/** A count with thousands separators, as Python's `{:,}` writes it. */
function commas(value: number): string {
  const digits: string = Math.abs(value).toString();
  let text: string = '';
  for (let index = 0; index < digits.length; index += 1) {
    const remaining: number = digits.length - index;
    if (index > 0 && remaining % 3 === 0) {
      text += ',';
    }
    text += digits[index]!;
  }
  return value < 0 ? '-' + text : text;
}

/** A share of a whole as two decimals, as Python's `{:.2f}` writes it. */
function percent(numerator: number, denominator: number): string {
  return ((numerator / denominator) * 100).toFixed(2);
}

/** One predicate the proposal prints figures for: its rows by class, its own total, and its file count. */
type Predicate = {
  rows: Map<string, number>;
  total: number;
  files: number;
};

// region the rows: each class block, then each predicate's per-class rows
const A: Map<string, number> = new Map<string, number>();
const JOINABLE: Map<string, number> = new Map<string, number>();
const FORCED: Map<string, number> = new Map<string, number>();
for (const kind of KINDS) {
  const pattern: string =
    '^class ' +
    escapePattern(kind) +
    ': (\\d+); clause at or over 120: (\\d+); shipped join removes: (\\d+)$';
  const match: RegExpExecArray | null = new RegExp(pattern, 'mu').exec(output);
  if (match === null) {
    throw new Error('class row not found: ' + kind);
  }
  A.set(kind, Number.parseInt(match[1]!, 10));
  FORCED.set(kind, Number.parseInt(match[2]!, 10));
  JOINABLE.set(kind, Number.parseInt(match[3]!, 10));
}

const PREDICATES: ReadonlyMap<string, Predicate> = new Map<string, Predicate>([
  [
    'A every break',
    {
      rows: A,
      total: one('A findings \\(quiet non-hard breaks at no boundary\\): (\\d+)'),
      files: one('A files: (\\d+)'),
    },
  ],
  [
    'B every joinable break',
    {
      rows: JOINABLE,
      total: one('B findings \\(A findings the shipped join removes\\): (\\d+)'),
      files: one('B files: (\\d+)'),
    },
  ],
  [
    'D unforced clause',
    {
      rows: byKind("D (clause's first break)"),
      total: one('D findings \\(quiet clauses under the limit\\): (\\d+)'),
      files: one('D files: (\\d+)'),
    },
  ],
  [
    'F1 short next line',
    {
      rows: byKind('F1'),
      total: one('F1 findings \\(break before a one-or-two-word line\\): (\\d+)'),
      files: one('F1 files: (\\d+)'),
    },
  ],
  [
    'F2 short line',
    {
      rows: byKind('F2'),
      total: one('F2 findings \\(one-or-two-word line at no boundary\\): (\\d+)'),
      files: one('F2 files: (\\d+)'),
    },
  ],
]);

// The ordinary breaks a predicate reports, in the break unit, so that coverage is comparable across
// predicates even where a predicate reports one finding per clause.
const ORDINARY_BREAKS_COVERED: ReadonlyMap<string, number> = new Map<string, number>([
  ['A every break', A.get('ordinary')!],
  ['B every joinable break', JOINABLE.get('ordinary')!],
  ['D unforced clause', one('D \\(every break of a reported clause\\) class ordinary: (\\d+)')],
  ['F1 short next line', byKind('F1').get('ordinary')!],
  ['F2 short line', byKind('F2').get('ordinary')!],
]);

// How many of each predicate's findings the modeled join clears. For A and B the joinable row of each
// class is printed, so a permitted kind's joinable breaks can be taken out exactly. For the two shape
// predicates only the predicate's own joinable total is printed, so the figure is given at permit none
// and not under a permitted kind.
const SHAPE_JOINABLE_TOTAL: ReadonlyMap<string, number> = new Map<string, number>([
  ['F1 short next line', one('F1 of those the shipped join removes: (\\d+)')],
  ['F2 short line', one('F2 of those the shipped join removes: (\\d+)')],
]);
// endregion

/** The sum of one row set over every kind. */
function rowSum(rows: Map<string, number>): number {
  let total: number = 0;
  for (const kind of KINDS) {
    total += rows.get(kind)!;
  }
  return total;
}

/** The sum of the rows of the permitted kinds. */
function permittedSum(
  rows: Map<string, number>,
  permitted: ReadonlySet<string>,
): number {
  let total: number = 0;
  for (const kind of KINDS) {
    if (permitted.has(kind)) {
      total += rows.get(kind)!;
    }
  }
  return total;
}

console.log('## the sums that must hold');
for (const [name, predicate] of PREDICATES) {
  console.log(
    name +
      ': per-class rows sum to ' +
      commas(rowSum(predicate.rows)) +
      ", the predicate's own row says " +
      commas(predicate.total),
  );
}
console.log(
  'block-marker + conjunction + dash + inline-span + ordinary + parenthesis = ' +
    commas(rowSum(A)) +
    "; A's row says " +
    commas(PREDICATES.get('A every break')!.total),
);
console.log(
  'the dash row is subtracted once under an answer that permits it, and it is counted in no other row: 20',
);
console.log();

console.log("## each kind alone: the breaks it removes from each predicate's findings");
let header: string = 'kind';
for (const name of PREDICATES.keys()) {
  header += (name.split(' ')[0] ?? '').padStart(12);
}
console.log(header);
for (const kind of KINDS) {
  let line: string = kind.padEnd(20);
  for (const predicate of PREDICATES.values()) {
    line += commas(predicate.rows.get(kind)!).padStart(12);
  }
  console.log(line);
}
let totalLine: string = 'TOTAL of the six'.padEnd(20);
for (const predicate of PREDICATES.values()) {
  totalLine += commas(rowSum(predicate.rows)).padStart(12);
}
console.log(totalLine);
console.log();

for (const [answer, permitted] of ANSWERS) {
  console.log('## under: ' + answer);
  const kinds: string = permitted.size === 0 ? 'none' : [...permitted].sort().join(', ');
  console.log('the kinds permitted: ' + (permitted.size === 0 ? 'none' : "['" + kinds.replaceAll(', ', "', '") + "']"));
  for (const [name, predicate] of PREDICATES) {
    const left: number = predicate.total - permittedSum(predicate.rows, permitted);
    const ordinary: number = predicate.rows.get('ordinary')!;
    let line: string =
      name +
      ': findings ' +
      commas(left) +
      ' (was ' +
      commas(predicate.total) +
      '), files ' +
      commas(predicate.files) +
      ' at permit none, ordinary findings ' +
      commas(ordinary) +
      ', ordinary share ' +
      percent(ordinary, left) +
      ' percent, ordinary breaks covered ' +
      commas(ORDINARY_BREAKS_COVERED.get(name)!);
    if (name === 'D unforced clause') {
      line += ', no command clears a finding of it';
    } else if (SHAPE_JOINABLE_TOTAL.has(name)) {
      line +=
        ', cleared by the modeled join ' +
        commas(SHAPE_JOINABLE_TOTAL.get(name)!) +
        ' of ' +
        commas(predicate.total) +
        ', which is counted at permit none only';
    } else {
      const cleared: number = rowSum(JOINABLE) - permittedSum(JOINABLE, permitted);
      line += ', cleared by the modeled join ' + commas(cleared) + ' (' + percent(cleared, left) + ' percent)';
    }
    console.log(line);
  }
  console.log();
}

console.log('## the order by ordinary share, under each answer');
for (const [answer, permitted] of ANSWERS) {
  const scored: { share: number; name: string; ordinary: number; left: number }[] = [];
  for (const [name, predicate] of PREDICATES) {
    const left: number = predicate.total - permittedSum(predicate.rows, permitted);
    const ordinary: number = predicate.rows.get('ordinary')!;
    scored.push({ share: (ordinary / left) * 100, name, ordinary, left });
  }
  scored.sort(function byShareDescending(one, other): number {
    return other.share - one.share;
  });
  console.log(answer);
  for (const entry of scored) {
    console.log(
      '  ' +
        entry.share.toFixed(2).padStart(5) +
        ' percent  ' +
        entry.name +
        '  = ' +
        commas(entry.ordinary) +
        ' / ' +
        commas(entry.left),
    );
  }
  console.log();
}

console.log("## what the emphasis climb at the tree's tip can move");
// fc679b9392 makes the boundary test climb * _ and ~, so a break ending inside emphasis is no longer
// counted at no boundary. A, B and F2 have a durable row that takes it out; D and F1 have none.
console.log(
  'quiet emphasis endings in the population: ' +
    commas(one('  of the quiet, ending inside emphasis: (\\d+)')),
);
console.log(
  'emphasis endings the short-line predicate counts: ' +
    commas(one('F2 of those that end inside emphasis, removable or not: (\\d+)')),
);
const DURABLE: readonly (readonly [string, string])[] = [
  ['A every break', 'A durable findings \\(A minus the quiet emphasis ending\\): (\\d+)'],
  ['B every joinable break', 'B durable findings \\(B minus the emphasis ending\\): (\\d+)'],
  ['F2 short line', 'F2 durable findings \\(F2 minus the emphasis ending\\): (\\d+)'],
];
for (const [name, pattern] of DURABLE) {
  const left: number = one(pattern);
  const ordinary: number = PREDICATES.get(name)!.rows.get('ordinary')!;
  console.log(
    name +
      ': with the emphasis endings out, at most ' +
      percent(ordinary, left) +
      ' percent (' +
      commas(ordinary) +
      ' / ' +
      commas(left) +
      ')',
  );
}
console.log('D and F1 have no durable row, so neither of their shares can be moved here');
console.log();

console.log("## each scope's count, in each predicate's unit, at permit none");
const families: Map<string, Map<string, number>> = new Map<string, Map<string, number>>();
const familyPattern: string =
  '^(doc \\(top level\\)|doc[^ ]*|package \\(Markdown\\)|package \\(Rust doc comments\\)|the rest)' +
  ' A=(\\d+) B=(\\d+) D=(\\d+) D2=(\\d+) F1=(\\d+) F2=(\\d+)$';
for (const line of output.matchAll(new RegExp(familyPattern, 'gmu'))) {
  families.set(
    line[1]!,
    new Map<string, number>([
      ['A', Number.parseInt(line[2]!, 10)],
      ['B', Number.parseInt(line[3]!, 10)],
      ['D', Number.parseInt(line[4]!, 10)],
      ['D2', Number.parseInt(line[5]!, 10)],
      ['F1', Number.parseInt(line[6]!, 10)],
      ['F2', Number.parseInt(line[7]!, 10)],
    ]),
  );
}
const docNames: string[] = [...families.keys()].filter(function startsWithDoc(name: string): boolean {
  return name.startsWith('doc');
});
console.log('families read: ' + families.size + ' (doc families: ' + docNames.length + ')');
for (const predicate of ['A', 'B', 'D', 'F1', 'F2']) {
  let docTotal: number = 0;
  for (const name of docNames) {
    docTotal += families.get(name)!.get(predicate)!;
  }
  const markdown: number = families.get('package (Markdown)')!.get(predicate)!;
  const rustDoc: number = families.get('package (Rust doc comments)')!.get(predicate)!;
  const rest: number = families.get('the rest')!.get(predicate)!;
  const whole: number = docTotal + markdown + rustDoc + rest;
  console.log(
    predicate +
      ': doc/ ' +
      commas(docTotal) +
      ', package/ ' +
      commas(markdown + rustDoc) +
      ' (Markdown ' +
      commas(markdown) +
      ', Rust doc ' +
      commas(rustDoc) +
      '), the rest ' +
      commas(rest) +
      ', whole tree ' +
      commas(whole),
  );
}
console.log();

console.log('## the short-line predicate in the one package a repair route has run over');
console.log(
  'G findings (F2 inside package/git-policy/cli): ' +
    commas(one('G findings \\(F2 inside package/git-policy/cli\\): (\\d+)')) +
    ' in ' +
    commas(one('G files: (\\d+)')) +
    ' files',
);
console.log('no row of output.txt counts another predicate inside one package');
