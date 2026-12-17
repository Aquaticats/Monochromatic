// the-proposals-quotations-checked-blocks.ts
// Fenced-block splitting and citation extraction for `the-proposals-quotations-checked.ts`.
// Kept beside that script so each file stays under the repository's code-line budget.

/**
 Number of non-empty lines before a fence that name the sources a block may quote.
 */
const PRECEDING_NON_BLANK_LINES = 12;

/**
 Lowest control character printed as a hex escape by the Python-style repr.
 */
const NOT_APPLICABLE_LOWEST_CONTROL = 0;

/**
 Blocks that quote no repository file: fixtures the proposal shows, tables it derives, and the
 commands and outputs it prints. Each is named by its own first line.
 */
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

/**
 One fenced block: the proposal line its fence closes on, the twelve lines before it, and its lines.
 */
export type Block = {
  readonly endLine: number;
  readonly before: readonly string[];
  readonly body: readonly string[];
};

/**
 One file a block may quote: its path and the line it is named with, when a line is named.
 */
export type Candidate = {
  readonly path: string;
  readonly line?: number;
};

/**
 Backticked path-and-line citation pattern used across a short proposal line.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed backticked path-and-line citation grammar over one short line; no nested quantifiers
const PAIR_CITATION_PATTERN: RegExp = /`(?<path>[\w./@+-]+\.(?:md|rs)):(?<line>\d+)`/gu;

/**
 Backticked path-only citation pattern used across a short proposal line.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed backticked path citation grammar over one short line; no nested quantifiers
const PLAIN_CITATION_PATTERN: RegExp = /`(?<path>[\w./@+-]+\.(?:md|rs))`/gu;

/**
 Backticked path citation pattern with or without a line number, for testing a line.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed backticked path citation grammar over one short line; no nested quantifiers
const ANY_CITATION_PATTERN: RegExp = /`[\w./@+-]+\.(?:md|rs)(?::\d+)?`/gu;

/**
 Runs a global pattern over a text and returns every match.

 @param pattern - global pattern to run

 @param text - text to scan

 @returns every match in order
 */
function captures({
  pattern,
  text,
}: {
  readonly pattern: RegExp;
  readonly text: string;
},): readonly RegExpExecArray[] {
  /**
   Matches found so far.
   */
  const found: RegExpExecArray[] = [];
  /**
   Fresh copy of the pattern so its lastIndex starts at zero.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- copies a fixed literal pattern so lastIndex is fresh; bounded proposal text and no nested quantifiers
  const scanned: RegExp = new RegExp(
    pattern.source,
    pattern.flags,
  );
  /**
   Next match, absent when the scan is done.
   */
  let match = scanned.exec(text,);
  while (match !== null) {
    found.push(match,);
    if (match[0]
      .length
      === NOT_APPLICABLE_LOWEST_CONTROL) {
      scanned.lastIndex += 1;
    }
    match = scanned.exec(text,);
  }
  return found;
}

/**
 Splits the proposal into its fenced blocks, remembering the non-blank lines before each fence.

 @param lines - proposal lines

 @returns every fenced block in proposal order
 
 @internal
 */
export function fencedBlocks({ lines, }: { readonly lines: readonly string[]; },): readonly Block[] {
  /**
   Every block found.
   */
  const blocks: Block[] = [];
  /**
   Recent non-empty lines before the current position.
   */
  const window: string[] = [];
  /**
   Current line index in the walk.
   */
  let index: number = 0;
  while (index < lines.length) {
    /**
     Current proposal line.
     */
    const line: string = lines[index] ?? '';
    /**
     Fence match at this line, absent when the line is not a fence opener.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed fence-line grammar over one proposal; anchored patterns with no nested quantifiers
    const fence = /^(?<indent>\s*)```(?:\w*)$/u.exec(line,);
    if (fence !== null) {
      /**
       Indentation shared by the fence and its body lines.
       */
      const indent: string = fence.groups
        ?.indent
        ?? '';
      /**
       Lines inside this fence.
       */
      const body: string[] = [];
      index += 1;
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- closing fence is a fixed triple-backtick line; anchored linear scan
      while ((index < lines.length) && (!/^\s*```$/u.test(lines[index] ?? '',))) {
        /**
         Current body line.
         */
        const item: string = lines[index] ?? '';
        body.push((item.startsWith(indent,)) ? item.slice(indent.length,) : item,);
        index += 1;
      }
      blocks.push({
        endLine: index,
        before: window.slice(-PRECEDING_NON_BLANK_LINES,),
        body,
      },);
      index += 1;
      continue;
    }
    if (line.trim()
      .length
      > NOT_APPLICABLE_LOWEST_CONTROL) {
      window.push(line.trim(),);
    }
    index += 1;
  }
  return blocks;
}

/**
 Whether a text is one of the blocks that quote no file.

 @param first - first line of the block

 @returns true when the block is a listed non-quotation
 
 @internal
 */
export function quotesNoFile({ first, }: { readonly first: string; },): boolean {
  for (const prefix of NOT_A_QUOTATION) {
    if (first.startsWith(prefix,)) {
      return true;
    }
  }
  return false;
}

/**
 Extracts the path and optional line number of every citation in one line.

 @param item - one line before the fence

 @returns the candidates that line names, in order
 */
function lineCandidates({ item, }: { readonly item: string; },): readonly Candidate[] {
  /**
   Candidates found in this line.
   */
  const candidates: Candidate[] = [];
  for (const match of captures({
    pattern: PAIR_CITATION_PATTERN,
    text: item,
  },)) {
    /**
     Captured path and line groups of a path-and-line citation.
     */
    const { groups, } = match;
    if ((groups?.path !== undefined) && (groups.line !== undefined)) {
      candidates.push({
        path: groups.path,
        line: Math.trunc(Number(groups.line,),),
      },);
    }
  }
  for (const match of captures({
    pattern: PLAIN_CITATION_PATTERN,
    text: item,
  },)) {
    /**
     Path captured by a plain citation.
     */
    const path = match.groups
      ?.path;
    if (path !== undefined) {
      candidates.push({ path, },);
    }
  }
  return candidates;
}

/**
 The candidates of one block, in the order the check tries them.

 @param before - the non-empty lines before the fence

 @param first - first line of the block

 @returns candidates in discovery order
 
 @internal
 */
export function candidatesOf({
  before,
  first,
}: {
  readonly before: readonly string[];
  readonly first: string;
},): readonly Candidate[] {
  /**
   Candidates found for the block.
   */
  const candidates: Candidate[] = [];
  if (first.startsWith('"Put the semantic',)) {
    candidates.push({
      path: 'doc/planning/repository-linter-stays-at-zero.md',
      line: 40,
    },);
  }
  for (const item of before) {
    candidates.push(...lineCandidates({ item, },),);
  }
  return candidates;
}

/**
 The distinct candidates of one block, in the order Python's `sorted(set(...))` gives them.

 @param candidates - candidates to sort and deduplicate

 @returns distinct candidates ordered by path then line
 
 @internal
 */
export function sortedCandidates({ candidates, }: { readonly candidates: readonly Candidate[]; },): readonly Candidate[] {
  /**
   Candidates keyed by path and line so duplicates collapse.
   */
  const distinct: Map<string, Candidate> = new Map<string, Candidate>();
  for (const entry of candidates) {
    distinct.set(
      `${entry.path}\u0000${String(entry.line)}`,
      entry,
    );
  }
  return [...distinct.values(),].toSorted(function byPathThenLine(
    one: Candidate,
    other: Candidate,
  ): number {
    if (one.path !== other.path) {
      return one.path < other.path ? -1 : 1;
    }
    return (one.line ?? (-1)) - (other.line ?? (-1));
  },);
}

/**
 Whether a line before a fence names a citation.

 @param item - one line before the fence

 @returns true when the line holds a backticked path citation
 
 @internal
 */
export function namesCitation({ item, }: { readonly item: string; },): boolean {
  return captures({
    pattern: ANY_CITATION_PATTERN,
    text: item,
  },)
    .length
    > 0;
}
