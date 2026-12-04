/**
 What a plain `mpm-shadow update`'s report says about the tools it held, read from its status and its `held` lines.

 A plain `update` moves every tool it can look up, keeps the row the lock already holds for each tool it cannot, writes
 the lock when anything moved, and ends `3` (`package/mpm-shadow/cli/README.md`, "A tool whose lookup fails is held" and
 "Exit codes"). Its report names each held tool on a line of its own, `held      <tool id>  <why the lookup failed>`, and
 its last line counts what moved and what was held. That last line has several forms and one of them says the lock "is
 already current" with a tool held, so this module reads the status and the `held` lines and never the summary: the
 status already says a tool was held, and the counts are words that change.

 One night looks like a night of many holds without being one: with no network the command keeps every entry whose
 request names one exact version without asking anything (`resolve_origin` in
 `package/mpm-shadow/cli/src/toolchain/update_resolve.rs`), holds every tool whose request needs a lookup, and ends `3`
 with the lock unchanged. That night is one event, the whole step's lookups failing, and not a hold of each tool. The tool
 lines alone tell it apart: every one of them then says `held` or `pinned` (a row the lock kept without a lookup), where a
 night that looked tools up and moved nothing prints `unchanged` for each tool that answered.

 @module
 */

//region Constants

/**
 The status a plain `mpm-shadow update` ends with when it held at least one tool and moved the rest.

 The command owns this number: `package/mpm-shadow/cli/src/constants.rs` declares
 `pub const THE_UPDATE_HELD_TOOLS_EXIT_CODE: i32 = 3;` and `package/mpm-shadow/cli/README.md` ("Exit codes") says `3` is
 `update` holding at least one tool whose lookup failed. A TypeScript build cannot import a Rust constant, so the number
 is written once here, and `daily-update-update-report.unit.test.ts` reads both files and fails when either says another
 number.
 */
export const THE_UPDATE_HELD_TOOLS_EXIT_CODE = 3;

/**
 Words a tool's own line starts with, from `format_update_report` in
 `package/mpm-shadow/cli/src/toolchain/update/the_update_report.rs`: a tool the auto-sync installed, one that moved
 nothing, one the lock kept because its request names one exact version, one a named update left out, one that moved,
 one that arrived, one whose lookup failed, and one that was held.
 */
const TOOL_LINE_WORDS: readonly string[] = [
  'added',
  'failed',
  'held',
  'kept',
  'pinned',
  'synced',
  'unchanged',
  'updated',
];

/**
 Words whose line says a tool answered a lookup, which is what tells a night of holds apart from a night whose lookups
 all failed.
 */
const ANSWERED_WORDS: readonly string[] = [
  'added',
  'synced',
  'unchanged',
  'updated',
];

/**
 The word a held line starts with, the one line this module takes data from.
 */
const HELD_WORD = 'held';

/**
 The word every summary line starts with, `toolchain update:` or `toolchain outdated:`, from which this module reads
 nothing.
 */
const SUMMARY_WORD = 'toolchain';

/**
 A held line as `format_update_report` writes it: the word, the padding its column layout puts after it, the tool id, the
 two spaces that separate the id from the reason, and the reason the lookup failed.
 */
const HELD_LINE = /^held {2,}(?<id>\S+) {2,}(?<reason>\S.*)$/u;

/**
 The run of spaces that separates one column of the report from the next.
 */
const SPACES = / +/u;

//endregion Constants

//region Types

/**
 One tool a plain `update` held, with the reason its line gives.
 */
export type HeldTool = {
  /**
   The tool's id, as the plan and the lock name it, such as `node` or `cargo:monorepo-tool`.
   */
  readonly id: string;
  /**
   Why the lookup failed, in the command's own words.
   */
  readonly reason: string;
};

/**
 What a command's report says about the tools it held.
 */
export type UpdateReportReading =
  /**
   The command did not end with the held status, so the caller judges it by its status as before.
   */
  | { readonly kind: 'not-held' }
  /**
   The command held these tools. `unread` holds every line of the report this run could not read, so a caller never
   reads a night that has one of them as clean.
   */
  | {
    readonly kind: 'held';
    readonly tools: readonly HeldTool[];
    readonly unread: readonly string[];
  }
  /**
   No tool answered a lookup, so every tool whose request needs one was held: one event for the step rather than a hold
   of each tool.
   */
  | {
    readonly kind: 'nothing-was-looked-up';
    readonly tools: readonly HeldTool[];
  };

//endregion Types

//region Reading the report

/**
 Reads one held line.

 @param line - one line of the command's report

 @returns the tool and its reason, or `undefined` when the line is no held line

 @example
 ```ts
 heldToolOf('held      node  no row for that archive',); // { id: 'node', reason: 'no row for that archive' }
 ```
 */
export function heldToolOf(line: string,): HeldTool | undefined {
  /**
   The line's parts, when it has the shape a held line has.
   */
  const parts = HELD_LINE.exec(line,);
  /**
   The id and the reason, which the pattern matched both of.
   */
  const id = parts?.groups?.id;
  const reason = parts?.groups?.reason;
  if ((id === undefined) || (reason === undefined))
    return undefined;
  return {
    id,
    reason,
  };
}

/**
 The word one line of the report starts with.

 @param line - one line of the command's report

 @returns the word a tool's line starts with, `toolchain` for the summary line, or empty for a line that names neither

 @example
 ```ts
 firstWord('unchanged bin',); // 'unchanged'
 ```
 */
export function firstWord(line: string,): string {
  return line.split(SPACES,)[0] ?? '';
}

/**
 Reads what a command's report says about the tools it held.

 @param exitCode - the status the command ended with

 @param outputScan - the longer part of its output, which holds every line of the report

 @returns what the report says: that it held nothing, the tools it held, or that nothing could be looked up

 @example
 ```ts
 const reading = readUpdateReport({ exitCode: 3, outputScan: report, },);
 ```
 */
export function readUpdateReport({
  exitCode,
  outputScan,
}: {
  readonly exitCode: number;
  readonly outputScan: string;
},): UpdateReportReading {
  if (exitCode !== THE_UPDATE_HELD_TOOLS_EXIT_CODE)
    return { kind: 'not-held', };
  /**
   The report's lines, without the empty one a final newline leaves.
   */
  const lines = outputScan.split('\n',)
    .filter(function isLine(line,) {
      return line.trim() !== '';
    },);
  /**
   The tools the report held, in the order it named them.
   */
  const tools: HeldTool[] = [];
  /**
   Lines this run could not read: a tool's line whose word it does not know, a held line without the shape it has, or any
   other line that is not the summary.
   */
  const unread: string[] = [];
  /**
   Whether a tool answered a lookup, which a night whose lookups all failed never says.
   */
  let answered = false;
  for (const line of lines) {
    /**
     The tool this line holds, when it holds one.
     */
    const held = heldToolOf(line,);
    if (held !== undefined) {
      tools.push(held,);
      continue;
    }
    /**
     The word this line starts with.
     */
    const word = firstWord(line,);
    if (word === HELD_WORD) {
      // It starts with the held word and is no held line, so it names a tool this run cannot name.
      unread.push(line,);
      continue;
    }
    if (TOOL_LINE_WORDS.includes(word,)) {
      answered ||= ANSWERED_WORDS.includes(word,);
      continue;
    }
    if (word !== SUMMARY_WORD)
      unread.push(line,);
  }
  if ((tools.length === 0) || answered) {
    return {
      kind: 'held',
      tools,
      unread,
    };
  }
  if (unread.length > 0) {
    // An unread line could be a tool that answered, so this night is a hold of those read and not the whole step's.
    return {
      kind: 'held',
      tools,
      unread,
    };
  }
  return {
    kind: 'nothing-was-looked-up',
    tools,
  };
}

//endregion Reading the report
