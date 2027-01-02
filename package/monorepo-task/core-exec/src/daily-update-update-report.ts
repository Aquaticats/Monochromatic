/**
 What a plain `chromapm update`'s report says about the tools it held, read from its status and its `held` lines.

 A plain `update` moves every tool it can look up, keeps the row the lock already holds for each tool it cannot, writes
 the lock when anything moved, and ends `3` (`package/chromapm/cli/README.md`, "A tool whose lookup fails is held" and
 "Exit codes"). Its report names each held tool on a line of its own, `held      <tool id>  <why the lookup failed>`, and
 its last line counts what moved and what was held. That last line has several forms and one of them says the lock "is
 already current" with a tool held, so this module reads the status and the `held` lines and never the summary: the
 status already says a tool was held, and the counts are words that change.

 One night looks like a night of many holds without being one: with no network the command keeps every entry whose
 request names one exact version without asking anything (`resolve_origin` in
 `package/chromapm/cli/src/toolchain/update_resolve.rs`), holds every tool whose request needs a lookup, and ends `3`
 with nothing resolved. That night is one event, the whole step's lookups failing, and not a hold of each tool. The tool
 lines alone tell it apart: every one of them then says `held` or `pinned` (a row the lock kept without a lookup), where a
 night that looked tools up and moved nothing prints `unchanged` for each tool that answered.

 The parses here are index scans, never regular expressions, as the repository's own rule asks.

 The report is read from the command's standard output, and never from its two streams together. That is where a report
 goes (`notices::report` in `package/chromapm/cli/src/notices.rs`), while the task runner the step starts writes what it
 says about the task around it on standard error: the echo of the command it runs and its sentence that the task ended
 with a status other than 0. Those are no lines of the report, so a night that ran its update through `mise` is read as
 whole. Reading the streams apart costs nothing to the guard: a line that reaches standard output and is neither a tool's
 line nor the summary is still named whole, so a newer task runner that printed its own words there would be counted as
 a line this update could not read rather than dropped in silence.

 @module
 */

//region Constants

/**
 The status a plain `chromapm update` ends with when it held at least one tool and moved the rest.

 The command owns this number: `package/chromapm/cli/src/constants.rs` declares
 `pub const THE_UPDATE_HELD_TOOLS_EXIT_CODE: i32 = 3;` and `package/chromapm/cli/README.md` ("Exit codes") says `3` is
 `update` holding at least one tool whose lookup failed. A TypeScript build cannot import a Rust constant, so the number
 is written once here, and `daily-update-update-report.unit.test.ts` reads both files and fails when either says another
 number.
 */
export const THE_UPDATE_HELD_TOOLS_EXIT_CODE = 3;

/**
 Answer of {@link heldToolOf} for a line that names no held tool.
 A `unique symbol`; callers narrow with `=== NO_HELD_TOOL`.
 */
export const NO_HELD_TOOL: unique symbol = Symbol('this line names nothing a lookup failed for',);

/**
 Answer of {@link installSaysThePlanIsAhead} for an output that is no refusal of the plan this run's holds left ahead of
 the lock.
 A `unique symbol`; callers narrow with `=== NOT_THE_HOLDS_ECHO`.
 */
export const NOT_THE_HOLDS_ECHO: unique symbol = Symbol('this failure stands on its own',);

/**
 Words a tool's own line starts with, from `format_update_report` in
 `package/chromapm/cli/src/toolchain/update/the_update_report.rs`: a tool the auto-sync installed, one that moved
 nothing, one the lock kept because its request names one exact version, one a named update left out, one that moved,
 one that arrived, one whose lookup failed, and one that was held.
 */
const TOOL_LINE_WORDS: ReadonlySet<string> = new Set([
  'added',
  'failed',
  'held',
  'kept',
  'pinned',
  'synced',
  'unchanged',
  'updated',
],);

/**
 Words whose line says a tool answered a lookup, which is what tells a night of holds apart from a night whose lookups
 all failed.
 */
const ANSWERED_WORDS: ReadonlySet<string> = new Set([
  'added',
  'synced',
  'unchanged',
  'updated',
],);

/**
 The word a held line starts with, the one line this module takes data from.
 */
const HELD_WORD = 'held';

/**
 The word every summary line starts with, `chromapm update:` or `chromapm outdated:`, from which this module reads
 nothing.
 */
const SUMMARY_WORD = 'chromapm';

/**
 Spaces the report's column layout puts after the word of a tool line, which a held line has and no other tool line has.
 */
const COLUMN_SPACES = 2;

/**
 The word the install step's refusal of a plan ahead of the lock begins with, quoted from
 `package/chromapm/cli/src/toolchain/sync/preparing_the_lock.rs`, which then names each entry it could not resolve as
 `  <tool id>: <why the lookup failed>`.
 */
const PLAN_AHEAD_REFUSAL = 'chromapm install could not resolve the plan entries the lock lacks';

/**
 A space.
 */
const SPACE = ' ';

/**
 A colon, which ends the tool id of an entry the install step's refusal names.
 */
const COLON = ':';

/**
 What a newline is written as inside the one line the install step prints its refusal on.
 */
const ESCAPED_NEWLINE = String.raw`\n`;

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
  /**
   What failed, when the tool was held because its install failed rather than because its lookup did. Absent for a
   held lookup.
   */
  readonly heldBy?: 'install';
};

/**
 What a command's report says about the tools it held.
 */
export type UpdateReportReading =
  /**
   The command did not end with the held status, so the caller judges it by its status as before.
   */
  | { readonly kind: 'not-held'; }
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

//region Reading one line

/**
 Position of the first character that is no space at or after `from`.

 @param text - the text to read

 @param from - position to start at

 @returns the position, or the text's length when only spaces follow

 @example
 ```ts
 endOfSpaces({ text: 'a   b', from: 1, },); // 4
 ```
 */
export function endOfSpaces({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The text from `from` on, split at every space, so the empty parts at its start count the spaces.
   */
  const parts = text.slice(from,)
    .split(SPACE,);
  /**
   Position of the first part that is no space.
   */
  const first = parts.findIndex(function isNoSpace(part,) {
    return part !== '';
  },);
  return (first === (-1)) ? text.length : from + first;
}

/**
 Position of the first space at or after `from`.

 @param text - the text to read

 @param from - position to start at

 @returns the position, or the text's length when no space follows

 @example
 ```ts
 endOfWord({ text: 'a   b', from: 0, },); // 1
 ```
 */
export function endOfWord({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The text from `from` on, split at every space, so its first part is the word and its length is how far the word
   reaches.
   */
  const first = text.slice(from,)
    .split(SPACE,)
    .at(0,)
    ?? '';
  return from + first.length;
}

/**
 The word one line of the report starts with.

 @param line - one line of the command's report

 @returns the word, empty for an empty line

 @example
 ```ts
 firstWord('unchanged bin',); // 'unchanged'
 ```
 */
export function firstWord(line: string,): string {
  return line.slice(
    0,
    endOfWord({
      text: line,
      from: 0,
    },),
  );
}

/**
 Reads one held line.

 @param line - one line of the command's report

 @returns the tool and its reason, or {@link NO_HELD_TOOL} when the line is no held line

 @example
 ```ts
 heldToolOf('held      node  no row for that archive',); // { id: 'node', reason: 'no row for that archive' }
 ```
 */
export function heldToolOf(line: string,): HeldTool | typeof NO_HELD_TOOL {
  if (!line.startsWith(HELD_WORD,))
    return NO_HELD_TOOL;
  /**
   Position of the tool id, after the padding the report's columns put after the word.
   */
  const idAt = endOfSpaces({
    text: line,
    from: HELD_WORD.length,
  },);
  // A held line's word stands in a column of its own, so fewer spaces are a line of some other shape.
  if ((idAt - HELD_WORD.length) < COLUMN_SPACES)
    return NO_HELD_TOOL;
  /**
   Position just past the tool id.
   */
  const idEnd = endOfWord({
    text: line,
    from: idAt,
  },);
  /**
   Position of the reason, after the two spaces between it and the id.
   */
  const reasonAt = endOfSpaces({
    text: line,
    from: idEnd,
  },);
  if ((reasonAt - idEnd) < COLUMN_SPACES)
    return NO_HELD_TOOL;
  /**
   The reason, which runs to the end of the line.
   */
  const reason = line.slice(reasonAt,);
  if (reason === '')
    return NO_HELD_TOOL;
  return {
    id: line.slice(
      idAt,
      idEnd,
    ),
    reason,
  };
}

//endregion Reading one line

//region Reading a whole report

/**
 Reads what a command's report says about the tools it held.

 @param exitCode - the status the command ended with

 @param outputScan - the longer part of its standard output, which holds every line of the report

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
   The word of every line that names a tool, which says whether any tool answered a lookup.
   */
  const toolWords: string[] = [];
  for (const line of lines) {
    /**
     The tool this line holds, when it holds one.
     */
    const held = heldToolOf(line,);
    if (held !== NO_HELD_TOOL) {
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
    if (word === SUMMARY_WORD)
      continue;
    if (!TOOL_LINE_WORDS.has(word,)) {
      unread.push(line,);
      continue;
    }
    toolWords.push(word,);
  }
  /**
   Whether a tool answered a lookup, which a night whose lookups all failed never says.
   */
  const answered = toolWords.some(function isAnswered(word,) {
    return ANSWERED_WORDS.has(word,);
  },);
  if ((tools.length === 0) || answered
    || (unread.length > 0)) {
    // A line the run could not read could be a tool that answered, so the night is a hold of those read and not the whole
    // step's.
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

/**
 The held tools an install step's refusal names, when the refusal is the echo of this step's hold.

 The refusal is `preparing_the_lock.rs`'s sentence followed by one line per entry it could not resolve, `  <tool id>:
 <why the lookup failed>`; the command escapes those line ends inside the one line it prints, so both a newline and an
 escaped one start an entry.

 @param output - what the install step printed

 @param held - the tools this step held

 @returns the held tools the refusal names, or {@link NOT_THE_HOLDS_ECHO} when it names none of them or is another
   failure

 @example
 ```ts
 const tools = installSaysThePlanIsAhead({ output, held, },);
 ```
 */
export function installSaysThePlanIsAhead({
  output,
  held,
}: {
  readonly output: string;
  readonly held: readonly HeldTool[];
},): readonly HeldTool[] | typeof NOT_THE_HOLDS_ECHO {
  /**
   Position of the refusal's sentence, or nothing when the output holds none.
   */
  const at = output.indexOf(PLAN_AHEAD_REFUSAL,);
  if (at === (-1))
    return NOT_THE_HOLDS_ECHO;
  /**
   The ids the refusal names, one per line after its sentence.
   */
  const named = new Set(
    namedEntryIds(output.slice(at,),),
  );
  /**
   The held tools among them, in the order this step held them.
   */
  const echoed = held.filter(function isNamed(tool,) {
    return named.has(tool.id,);
  },);
  // Entries this step did not hold mean the refusal is about something else, and the step says so as it did before.
  if ((echoed.length === 0) || (named.size !== echoed.length))
    return NOT_THE_HOLDS_ECHO;
  return echoed;
}

/**
 The tool ids one refusal names.

 @param text - the refusal, from its first sentence on

 @returns the ids, in the order the refusal names them

 @example
 ```ts
 namedEntryIds('nothing:\\n  node: no row\\nfix'); // ['node']
 ```
 */
function namedEntryIds(text: string,): readonly string[] {
  /**
   The refusal with the line ends the command escaped written as the line ends they stand for.
   */
  const lines = text.split(ESCAPED_NEWLINE,)
    .join('\n',)
    .split('\n',);
  /**
   The ids found so far.
   */
  const ids: string[] = [];
  // An entry is a line of its own, indented by two spaces, and names its tool id before a colon.
  for (const line of lines) {
    /**
     Position of the tool id, after the indentation.
     */
    const idAt = endOfSpaces({
      text: line,
      from: 0,
    },);
    /**
     Position of the colon that ends the tool id.
     */
    const colonAt = line.indexOf(
      COLON,
      idAt,
    );
    if ((colonAt === (-1)) || (colonAt === idAt))
      continue;
    /**
     The id, empty when the entry holds a space before its colon, which no tool id does.
     */
    const id = line.slice(
      idAt,
      colonAt,
    );
    if (!id.includes(SPACE,))
      ids.push(id,);
  }
  return ids;
}

//endregion Reading a whole report
