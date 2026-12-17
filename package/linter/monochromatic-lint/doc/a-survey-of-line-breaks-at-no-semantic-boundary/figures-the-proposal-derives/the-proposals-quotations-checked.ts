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

import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type Block,
  type Candidate,
  candidatesOf,
  fencedBlocks,
  namesCitation,
  quotesNoFile,
  sortedCandidates,
} from './the-proposals-quotations-checked-blocks.ts';

/**
 Command-line slot holding the proposal path.
 */
const PROPOSAL_ARGUMENT = 2;

/**
 Command-line slot holding the copies root.
 */
const COPIES_ARGUMENT = 3;

/**
 Command-line slot holding the worktree root.
 */
const WORKTREE_ARGUMENT = 4;

/**
 Proposal file to check, taken from the script's first argument.
 */
const proposalPath: string = process.argv[PROPOSAL_ARGUMENT] ?? '';

/**
 Root holding the copies of files at the survey commit, taken from the second argument.
 */
const copiesRoot: string = process.argv[COPIES_ARGUMENT] ?? '';

/**
 Root where files quoted as they stand today are read, taken from the third argument.
 */
const worktreeRoot: string = process.argv[WORKTREE_ARGUMENT] ?? '';

/**
 Number of characters of a block's first line shown in a quotes-no-file message.
 */
const PRINTED_FIRST_LINE_CHARACTERS = 70;

/**
 Number of characters of a block's first line shown in a mismatch message.
 */
const PRINTED_BLOCK_FIRST_CHARACTERS = 100;

/**
 Offset in a candidate tuple that names the line number when printed, absent when none was named.
 */
const NO_LINE_NUMBER = -1;

/**
 Lowest control character printed as a hex escape by the Python-style repr.
 */
const FIRST_CONTROL_CHARACTER = '\u0020'.codePointAt(0,) ?? 0;

/**
 Del character printed as a hex escape by the Python-style repr.
 */
const DEL_CHARACTER = '\u007F'.codePointAt(0,) ?? 0;

/**
 Sentinel standing for a candidate file that does not exist under a root.
 */
const ABSENT_FILE: unique symbol = Symbol('candidate file is absent under this root');

/**
 Sentinel standing for a block that matched no candidate.
 */
const NOT_MATCHED: unique symbol = Symbol('block matches no candidate file');

/**
 One matching block: the file path and the first line it was found at.
 */
type MatchPlace = {
  readonly foundPath: string;
  readonly foundStart: number;
};

/**
 How Python prints a list of (path, line) tuples, which the mismatch line shows.

 @param candidates - candidates to print

 @returns the Python list literal
 */
function pythonCandidates({ candidates, }: { readonly candidates: readonly Candidate[]; },): string {
  /**
   Printed tuple for each candidate.
   */
  const printed: readonly string[] = candidates.map(function tuple(entry: Candidate,): string {
    /**
     Line number text, or `None` when no line was named.
     */
    const number: string = entry.line === undefined ? 'None' : entry.line
      .toString();
    return `('${entry.path}', ${number})`;
  },);
  return `[${printed.join(', ',)}]`;
}

/**
 How Python's `repr` writes a string that is shown with `!r`.

 @param text - string to quote

 @returns the Python repr literal
 */
function pythonRepr({ text, }: { readonly text: string; },): string {
  /**
   Quote character Python selects: double quotes when the text holds a single quote and no double quote.
   */
  const quote: string = text.includes('\'',) && (!text.includes('"',)) ? '"' : '\'';
  /**
   Escaped body pieces.
   */
  const body: string[] = [];
  for (const character of text) {
    /**
     Code point of the current character.
     */
    const codePoint: number = character.codePointAt(0,) ?? 0;
    if (character === '\\') {
      body.push(String.raw`\\`,);
    }
    else if (character === quote) {
      body.push(`\\${character}`,);
    }
    else if (character === '\n') {
      body.push(String.raw`\n`,);
    }
    else if (character === '\r') {
      body.push(String.raw`\r`,);
    }
    else if (character === '\t') {
      body.push(String.raw`\t`,);
    }
    else if ((codePoint < FIRST_CONTROL_CHARACTER) || (codePoint === DEL_CHARACTER)) {
      body.push(`\\x${codePoint.toString(16,)
        .padStart(
          2,
          '0',
        )}`,);
    }
    else {
      body.push(character,);
    }
  }
  return `${quote}${body.join('',)}${quote}`;
}

/**
 Whether a file exists at a path.

 @param path - full path to probe

 @returns true when the path can be accessed
 */
async function fileExists({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    return false;
  }
}

/**
 Reads a file as trimmed lines after confirming it exists.

 @param path - full path to read

 @returns trimmed lines, or the absent sentinel when the file does not exist
 */
async function trimmedLinesAt({ path, }: { readonly path: string; },): Promise<readonly string[] | typeof ABSENT_FILE> {
  if (!await fileExists({ path, },)) {
    return ABSENT_FILE;
  }
  return (await readFile(
    path,
    'utf8',
  ))
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },);
}

/**
 Finds the first candidate and root whose file holds the block's lines in order.

 @param body - block body lines

 @param candidates - candidates to try, in reverse search order

 @param roots - roots to search, worktree first

 @returns the match place, or the not-matched sentinel
 */
async function findMatch({
  body,
  candidates,
  roots,
}: {
  readonly body: readonly string[];
  readonly candidates: readonly Candidate[];
  readonly roots: readonly string[];
},): Promise<MatchPlace | typeof NOT_MATCHED> {
  /**
   Wanted trimmed lines.
   */
  const wanted: readonly string[] = body.map(function trimmed(item: string,): string {
    return item.trim();
  },);
  for (const entry of candidates.toReversed()) {
    for (const root of roots) {
      /**
       File lines under this root, absent when the path does not exist.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- search order is fixed and early exit keeps the first matching root
      const fileLines: readonly string[] | typeof ABSENT_FILE = await trimmedLinesAt({
        path: join(
          root,
          entry.path,
        ),
      },);
      if (fileLines === ABSENT_FILE) {
        continue;
      }
      /**
       Candidate start offsets in the file's lines.
       */
      const starts: readonly number[] = ((entry.line !== undefined) && (root === copiesRoot))
        ? wanted.map(function offsetStart(
          _item: string,
          offset: number,
        ): number {
          return entry.line === undefined ? NO_LINE_NUMBER : entry.line - 1
            - offset;
        },)
        : fileLines.map(function everyStart(
          _item: string,
          at: number,
        ): number {
          return at;
        },);
      for (const start of starts) {
        if ((start >= 0) && ((start + wanted.length) <= fileLines.length)) {
          /**
           Whether every wanted line matches the file at the offset.
           */
          let same: boolean = true;
          for (let offset = 0; offset < wanted.length; offset += 1) {
            if (wanted[offset] !== fileLines[start + offset]) {
              same = false;
            }
          }
          if (same) {
            return {
              foundPath: entry.path,
              foundStart: start + 1,
            };
          }
        }
      }
    }
  }
  return NOT_MATCHED;
}

/**
 Checks every fenced block and prints one line per block and the totals.

 @returns the number of mismatched blocks
 */
async function checkBlocks(): Promise<number> {
  /**
   Lines of the proposal.
   */
  const lines: readonly string[] = (await readFile(
    proposalPath,
    'utf8',
  )).split('\n',);
  /**
   Every fenced block in the proposal.
   */
  const blocks: readonly Block[] = fencedBlocks({ lines, },);
  /**
   Blocks that quoted a file and matched it.
   */
  let matched: number = 0;
  /**
   Blocks that quoted no file.
   */
  let skipped: number = 0;
  /**
   Blocks that matched no candidate.
   */
  let problems: number = 0;
  for (const block of blocks) {
    /**
     First line of the block, or empty for an empty block.
     */
    const first: string = block.body[0] ?? '';
    /**
     Whether any line before the fence names a citation.
     */
    const namesAPath: boolean = block.before
      .some(function namesCandidate(item: string,): boolean {
        return namesCitation({ item, },);
      },);
    if (quotesNoFile({ first, },) && (!first.startsWith('"Put the semantic',))) {
      skipped += 1;
      console.log(
        `quotes no file, at proposal line ${block.endLine}: ${pythonRepr({ text: first.slice(
          0,
          PRINTED_FIRST_LINE_CHARACTERS,
        ) },)}`,
      );
      continue;
    }
    if ((!namesAPath) && (!first.startsWith('"Put the semantic',))) {
      skipped += 1;
      console.log(
        `quotes no file, at proposal line ${block.endLine}: ${pythonRepr({ text: first.slice(
          0,
          PRINTED_FIRST_LINE_CHARACTERS,
        ) },)}`,
      );
      continue;
    }
    /**
     Candidates this block may quote.
     */
    const candidates: readonly Candidate[] = candidatesOf({
      before: block.before,
      first,
    },);
    /**
     Match found for this block, or the not-matched sentinel.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- output lines follow the proposal's block order
    const place: MatchPlace | typeof NOT_MATCHED = await findMatch({
      body: block.body,
      candidates,
      roots: [
        worktreeRoot,
        copiesRoot,
      ],
    },);
    if (place === NOT_MATCHED) {
      problems += 1;
      console.log(
        `MISMATCH at proposal line ${block.endLine}: candidates ${pythonCandidates({ candidates: sortedCandidates({ candidates, },), },)}`,
      );
      console.log(`   block begins: ${first.slice(
        0,
        PRINTED_BLOCK_FIRST_CHARACTERS,
      )}`,);
      continue;
    }
    matched += 1;
    console.log(
      `ok, proposal line ${block.endLine}: ${block.body
        .length} lines are ${place.foundPath} lines ${place.foundStart}..${(place.foundStart
          + block.body
            .length) - 1}`,
    );
  }
  console.log();
  console.log(`blocks that quote a file and match it: ${matched}`,);
  console.log(`blocks that quote no file: ${skipped}`,);
  console.log(`blocks that do not match: ${problems}`,);
  return problems;
}

/**
 Number of mismatched blocks, used only to choose the exit status.
 */
const problems: number = await checkBlocks();
process.exitCode = problems === 0 ? 0 : 1;
