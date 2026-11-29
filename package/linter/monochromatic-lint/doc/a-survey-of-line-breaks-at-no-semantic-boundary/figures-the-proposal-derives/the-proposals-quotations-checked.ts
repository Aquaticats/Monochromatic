// the-proposals-quotations-checked.ts
// Checks every fenced block of the proposal that quotes a repository file.
// For each block it collects the paths the preceding twelve non-blank lines name, and the line number a
// path is named with, then looks for the block's lines, in order, among that file's lines.
// A block that matches no candidate is reported as a mismatch unless it is one of the fixtures and tables
// listed below, which quote no file.
// Run from the folder holding the copies:
//   node the-proposals-quotations-checked.ts <proposal.md> <copies-root> <worktree-root>
// <copies-root> holds the files at the survey commit under their repository paths, and <worktree-root>
// is where a file quoted as it stands today is read.
// This is the TypeScript the round of 2026-11-28 rewrote from `the-proposals-quotations-checked.py`;
// both print the same bytes on the same proposal and copies.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const proposalPath: string = process.argv[2]!;
const copiesRoot: string = process.argv[3]!;
const worktreeRoot: string = process.argv[4]!;
const lines: string[] = readFileSync(proposalPath, 'utf8').split('\n');

// Blocks that quote no repository file: fixtures the proposal shows, tables it derives, and the
// commands and outputs it prints. Each is named by its own first line.
const NOT_A_QUOTATION: readonly string[] = [
  'paths in the kept list:',
  'block-marker      65',
  'doc/planning        45,636',
  '# from package/linter/monochromatic-lint',
  'kind              A',
  'no to all five kinds',
  'Aaa bbb',
  'running 1 test',
  '$ monochromatic-lint',
  '$ cat fixed-comma.md',
  '$ git show',
  'SURVEY_LIST=',
  'ec6828ff',
];

/** One fenced block: the proposal line its fence closes on, the twelve lines before it, and its lines. */
type Block = {
  endLine: number;
  before: string[];
  body: string[];
};

const blocks: Block[] = [];
const window: string[] = [];
let index: number = 0;
while (index < lines.length) {
  const line: string = lines[index]!;
  const fence: RegExpExecArray | null = /^(\s*)```(\w*)$/u.exec(line);
  if (fence !== null) {
    const indent: string = fence[1]!;
    const body: string[] = [];
    index += 1;
    while (index < lines.length && !/^\s*```$/u.test(lines[index]!)) {
      const item: string = lines[index]!;
      body.push(item.startsWith(indent) ? item.slice(indent.length) : item);
      index += 1;
    }
    blocks.push({ endLine: index, before: window.slice(-12), body });
    index += 1;
    continue;
  }
  if (line.trim().length > 0) {
    window.push(line.trim());
  }
  index += 1;
}

const PAIR: RegExp = /`([\w./@+-]+\.(?:md|rs)):(\d+)`/gu;
const PLAIN: RegExp = /`([\w./@+-]+\.(?:md|rs))`/gu;

/** One file a block may quote: its path, and the line it is named with, or `null` where no line is named. */
type Candidate = {
  path: string;
  number: number | null;
};

/** How Python prints a list of (path, line) tuples, which the mismatch line shows. */
function pythonCandidates(candidates: readonly Candidate[]): string {
  const printed: string[] = candidates.map(function tuple(entry: Candidate): string {
    const number: string = entry.number === null ? 'None' : entry.number.toString();
    return "('" + entry.path + "', " + number + ')';
  });
  return '[' + printed.join(', ') + ']';
}

/** How Python's `repr` writes a string that is shown with `!r`. */
function pythonRepr(text: string): string {
  const quote: string = text.includes("'") && !text.includes('"') ? '"' : "'";
  let body: string = '';
  for (const character of text) {
    if (character === '\\') {
      body += '\\\\';
    } else if (character === quote) {
      body += '\\' + character;
    } else if (character === '\n') {
      body += '\\n';
    } else if (character === '\r') {
      body += '\\r';
    } else if (character === '\t') {
      body += '\\t';
    } else if ((character.codePointAt(0) ?? 0) < 0x20 || character.codePointAt(0) === 0x7f) {
      body += '\\x' + (character.codePointAt(0) ?? 0).toString(16).padStart(2, '0');
    } else {
      body += character;
    }
  }
  return quote + body + quote;
}

/** Every match a pattern makes, as its captured groups. */
function captures(
  pattern: RegExp,
  text: string,
): RegExpExecArray[] {
  const found: RegExpExecArray[] = [];
  const scanned: RegExp = new RegExp(pattern.source, pattern.flags);
  let match: RegExpExecArray | null = scanned.exec(text);
  while (match !== null) {
    found.push(match);
    if (match[0].length === 0) {
      scanned.lastIndex += 1;
    }
    match = scanned.exec(text);
  }
  return found;
}

/** Whether a text is one of the blocks that quote no file. */
function quotesNoFile(first: string): boolean {
  for (const prefix of NOT_A_QUOTATION) {
    if (first.startsWith(prefix)) {
      return true;
    }
  }
  return false;
}

/** The candidates of one block, in the order the check tries them. */
function candidatesOf(before: readonly string[], first: string): Candidate[] {
  const candidates: Candidate[] = [];
  if (first.startsWith('"Put the semantic')) {
    // the hold's words: the paragraph above them names the record, not the lines
    candidates.push({ path: 'doc/planning/repository-linter-stays-at-zero.md', number: 40 });
  }
  for (const item of before) {
    for (const match of captures(PAIR, item)) {
      candidates.push({ path: match[1]!, number: Number.parseInt(match[2]!, 10) });
    }
    for (const match of captures(PLAIN, item)) {
      candidates.push({ path: match[1]!, number: null });
    }
  }
  return candidates;
}

/** The distinct candidates of one block, in the order Python's `sorted(set(...))` gives them. */
function sortedCandidates(candidates: readonly Candidate[]): Candidate[] {
  const distinct: Map<string, Candidate> = new Map<string, Candidate>();
  for (const entry of candidates) {
    distinct.set(entry.path + '\u0000' + String(entry.number), entry);
  }
  const ordered: Candidate[] = [...distinct.values()];
  ordered.sort(function byPathThenLine(one: Candidate, other: Candidate): number {
    if (one.path !== other.path) {
      return one.path < other.path ? -1 : 1;
    }
    return (one.number ?? -1) - (other.number ?? -1);
  });
  return ordered;
}

let matched: number = 0;
let skipped: number = 0;
let problems: number = 0;
for (const block of blocks) {
  const wanted: string[] = block.body.map(function trimmed(item: string): string {
    return item.trim();
  });
  const first: string = block.body.length > 0 ? block.body[0]! : '';
  let namesAPath: boolean = false;
  for (const item of block.before) {
    if (captures(PAIR, item).length > 0 || captures(PLAIN, item).length > 0) {
      namesAPath = true;
    }
  }
  if (quotesNoFile(first) && !first.startsWith('"Put the semantic')) {
    skipped += 1;
    console.log(
      'quotes no file, at proposal line ' +
        block.endLine +
        ': ' +
        pythonRepr(first.slice(0, 70)),
    );
    continue;
  }
  if (!namesAPath && !first.startsWith('"Put the semantic')) {
    skipped += 1;
    console.log(
      'quotes no file, at proposal line ' +
        block.endLine +
        ': ' +
        pythonRepr(first.slice(0, 70)),
    );
    continue;
  }
  const candidates: Candidate[] = candidatesOf(block.before, first);
  let foundPath: string | null = null;
  let foundStart: number = 0;
  let foundRoot: string = '';
  const reversed: Candidate[] = [...candidates].reverse();
  for (const entry of reversed) {
    for (const root of [worktreeRoot, copiesRoot]) {
      const full: string = join(root, entry.path);
      if (!existsSync(full)) {
        continue;
      }
      const fileLines: string[] = readFileSync(full, 'utf8')
        .split('\n')
        .map(function trimmed(line: string): string {
          return line.trim();
        });
      const starts: number[] = [];
      if (entry.number !== null && root === copiesRoot) {
        for (let offset = 0; offset < wanted.length; offset += 1) {
          starts.push(entry.number - 1 - offset);
        }
      } else {
        for (let at = 0; at < fileLines.length; at += 1) {
          starts.push(at);
        }
      }
      for (const start of starts) {
        if (start >= 0 && start + wanted.length <= fileLines.length) {
          let same: boolean = true;
          for (let offset = 0; offset < wanted.length; offset += 1) {
            if (wanted[offset] !== fileLines[start + offset]) {
              same = false;
            }
          }
          if (same) {
            foundPath = entry.path;
            foundStart = start + 1;
            foundRoot = root;
            break;
          }
        }
      }
      if (foundPath !== null) {
        break;
      }
    }
    if (foundPath !== null) {
      break;
    }
  }
  if (foundPath !== null) {
    matched += 1;
    console.log(
      'ok, proposal line ' +
        block.endLine +
        ': ' +
        wanted.length +
        ' lines are ' +
        foundPath +
        ' lines ' +
        foundStart +
        '..' +
        (foundStart + wanted.length - 1),
    );
  } else {
    problems += 1;
    console.log(
      'MISMATCH at proposal line ' +
        block.endLine +
        ': candidates ' +
        pythonCandidates(sortedCandidates(candidates)),
    );
    console.log('   block begins: ' + first.slice(0, 100));
  }
  void foundRoot;
}

console.log();
console.log('blocks that quote a file and match it: ' + matched);
console.log('blocks that quote no file: ' + skipped);
console.log('blocks that do not match: ' + problems);
process.exitCode = problems === 0 ? 0 : 1;
