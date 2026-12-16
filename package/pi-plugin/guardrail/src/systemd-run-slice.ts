/**
 Reads a shell command for `systemd-run --user` calls that name no slice and either adds
 `--slice=agent.slice` to each one or refuses with text the agent can type instead.

 The polkit rule on this machine refuses a request that needs authorization only when the
 process asking stands inside the agent slice (`*\/agent.slice\/*`). `systemd-run --user`
 puts a new unit in `app.slice` unless the call names a slice, so a slice-less call leaves
 the slice the rule knows. This module edits the command at the one word that is the call's
 own program word, leaving every other byte as written.

 Some call shapes cannot be edited without doubt: a command the parser rejects, an option
 the shell computes at run time, an option outside the installed option table, and a call
 inside a shell string. Each of those is refused with an example the agent can type.

 @module
 */

import {
  analyzeShellCommand,
  rawCommandWordRuns,
  shellWordCarriesExpansion,
  type ShellCommandInfo,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { unwrapWrappers, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/command-wrapper-words.ts';
import { shellScriptPayloads, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/shell-script-payloads.ts';

//region Constants

/**
 The slice the polkit rule beside the driver knows, as `systemd-run --slice=` takes it.
 */
const SLICE_A_RUNS_UNIT_LANDS_IN: string = 'agent.slice';

/**
 The option word inserted after a slice-less `systemd-run --user` program word.
 */
const SLICE_WORD: string = `--slice=${SLICE_A_RUNS_UNIT_LANDS_IN}`;

/**
 The one example every refusal asks the agent to type.
 */
const EXAMPLE_CALL: string = `systemd-run --user ${SLICE_WORD} -- <command>`;

/**
 One option of `systemd-run` as systemd 262 reads it: its short letter, its long name, and
 whether it takes a required value.

 The rows are the `systemd-run` table the driver uses
 (`package/pi-shared/subagent-driver/src/options-the-system-manager-tools-accept.data.ts`),
 copied so this package needs no dependency on the driver.
 */
type SystemdRunOption = {
  /**
   Single-letter spelling, when the tool has one.
   */
  readonly short?: string;
  /**
   Long spelling without the leading dashes, when the tool has one.
   */
  readonly long?: string;
  /**
   Whether the option takes a required value.
   */
  readonly required: boolean;
};

/**
 The options `systemd-run` accepts in systemd 262, read from its own option table.
 */
const OPTIONS_OF_SYSTEMD_RUN: readonly SystemdRunOption[] = [
  { short: 'C', long: 'capsule', required: true, },
  { short: 'E', long: 'setenv', required: true, },
  { short: 'G', long: 'collect', required: false, },
  { short: 'P', long: 'pipe', required: false, },
  { short: 'h', long: 'help', required: false, },
  { short: 'R', long: 'same-root-dir', required: false, },
  { short: 'S', long: 'shell', required: false, },
  { short: 'T', long: 'pty-late', required: false, },
  { short: 'd', long: 'same-dir', required: false, },
  { short: 'p', long: 'property', required: true, },
  { short: 'q', long: 'quiet', required: false, },
  { short: 'r', long: 'remain-after-exit', required: false, },
  { short: 't', long: 'pty', required: false, },
  { short: 'u', long: 'unit', required: true, },
  { short: 'v', long: 'verbose', required: false, },
  { long: 'background', required: true, },
  { long: 'description', required: true, },
  { long: 'expand-environment', required: true, },
  { long: 'gid', required: true, },
  { short: 'H', long: 'host', required: true, },
  { long: 'ignore-failure', required: false, },
  { long: 'introspect-cli', required: false, },
  { long: 'job-mode', required: true, },
  { long: 'json', required: true, },
  { short: 'M', long: 'machine', required: true, },
  { long: 'nice', required: true, },
  { long: 'no-ask-password', required: false, },
  { long: 'no-block', required: false, },
  { long: 'no-pager', required: false, },
  { long: 'on-active', required: true, },
  { long: 'on-boot', required: true, },
  { long: 'on-calendar', required: true, },
  { long: 'on-clock-change', required: false, },
  { long: 'on-startup', required: true, },
  { long: 'on-timezone-change', required: false, },
  { long: 'on-unit-active', required: true, },
  { long: 'on-unit-inactive', required: true, },
  { long: 'output', required: true, },
  { long: 'path-property', required: true, },
  { long: 'root-directory', required: true, },
  { long: 'scope', required: false, },
  { long: 'send-sighup', required: false, },
  { long: 'service-type', required: true, },
  { long: 'slice', required: true, },
  { long: 'slice-inherit', required: false, },
  { long: 'socket-property', required: true, },
  { long: 'system', required: false, },
  { long: 'timer-property', required: true, },
  { long: 'tty', required: false, },
  { long: 'uid', required: true, },
  { long: 'user', required: false, },
  { long: 'version', required: false, },
  { long: 'wait', required: false, },
  { long: 'working-directory', required: true, },
];

/**
 Long options of `systemd-run`, by the name each is written as.
 */
const LONG_OPTIONS: ReadonlyMap<string, SystemdRunOption> = new Map(
  OPTIONS_OF_SYSTEMD_RUN
    .flatMap(function longEntry(option,) {
      return option.long === undefined ? [] : [[option.long, option,] as const];
    },),
);

/**
 Short options of `systemd-run`, by their single letter.
 */
const SHORT_OPTIONS: ReadonlyMap<string, SystemdRunOption> = new Map(
  OPTIONS_OF_SYSTEMD_RUN
    .flatMap(function shortEntry(option,) {
      return option.short === undefined ? [] : [[option.short, option,] as const];
    },),
);

/**
 Sentinel returned when the option table has no option of a written name.
 */
const NO_OPTION: unique symbol = Symbol('no option of the systemd-run table has this name',);

/**
 Sentinel returned when a command record does not carry a requested word's source.
 */
const NO_WORD_SOURCE: unique symbol = Symbol('the command record does not carry this word source',);

//endregion Constants

//region Types

/**
 What reading one shell command came to.
 */
export type SystemdRunSliceOutcome =
  | {
    /**
     The command as it stands, with no slice-less `systemd-run --user` call.
     */
    readonly kind: 'unchanged';
    /**
     The command text, unchanged.
     */
    readonly command: string;
  }
    | {
      /**
       The command with the slice word added to every slice-less `systemd-run --user` call.
       */
      readonly kind: 'rewritten';
      /**
       The changed command text.
       */
      readonly command: string;
    }
    | {
      /**
       A call this guard could not edit without doubt, refused with words the agent can act on.
       */
      readonly kind: 'refused';
      /**
       The refusal reason shown to the model and the user.
       */
      readonly reason: string;
    };

/**
 What one `systemd-run` call's own words mean for the slice rule.
 */
type CallReadOutcome =
  | { readonly kind: 'leave'; }
  | { readonly kind: 'needs-slice'; }
  | { readonly kind: 'unreadable'; readonly detail: string; };

/**
 One word's value and source spelling, with its end offset when the parser supplied one.
 */
type WordAt = {
  /**
   Value after quote removal.
   */
  readonly value: string;
  /**
   Original shell source spelling.
   */
  readonly sourceText: string;
  /**
   Offset just past the word's source spelling, when known.
   */
  readonly end?: number;
};

/**
 What one short option word came to while walking it.
 */
type ShortWordOutcome =
  | {
    /**
     The walk of the short word finished.
     */
    readonly kind: 'ok';
    /**
     Index of the next word after this short word and its value.
     */
    readonly nextIndex: number;
    /**
     Whether this word names where the unit sits.
     */
    readonly namesSlice: boolean;
    /**
     Whether this word asks the tool to print help and exit before any unit starts.
     */
    readonly printsAndExits?: boolean;
  }
  | {
    /**
     The short word expands or carries an unknown letter.
     */
    readonly kind: 'unreadable';
    /**
     What made it unreadable.
     */
    readonly detail: string;
  };

/**
 What inspecting one parsed command found.
 */
type CommandInspection =
  | { readonly kind: 'ok'; readonly insertions: readonly number[]; }
  | { readonly kind: 'refused'; readonly reason: string; };

//endregion Types

//region Word reads

/**
 Finds the option row one long option name resolves to, accepting the unique prefix
 systemd's option parser accepts.

 @param name - text after the two dashes and before any `=`

 @returns the option row, or {@link NO_OPTION}

 @example
 ```typescript
 optionOfLongName({ name: 'sli' });
 ```
 */
function optionOfLongName({ name, }: { readonly name: string; },): SystemdRunOption | typeof NO_OPTION {
  /**
   Exact option row, when the table has this name.
   */
  const exact = LONG_OPTIONS.get(name,);
  if (exact !== undefined)
    return exact;
  /**
   Every option row whose long name starts with the written name.
   */
  const prefixed = [...LONG_OPTIONS.entries(),]
    .filter(function startsWithName(entry,) {
      return entry[0].startsWith(name,);
    },);
  /**
   The only row the name can resolve to, when there is exactly one.
   */
  const only = prefixed.at(0,);
  return (prefixed.length === 1) && (only !== undefined)
    ? only[1]
    : NO_OPTION;
}

/**
 Reads the parsed word at one index of a command's word list, whose first word is its
 command name.

 @param info - parsed command record

 @param wordIndex - index in `[info.name, ...info.args]`

 @returns the word value, source spelling and optional source end, or {@link NO_WORD_SOURCE}

 @example
 ```typescript
 const word = parsedWordAt({ info, wordIndex: 0 });
 ```
 */
function parsedWordAt({
  info,
  wordIndex,
}: {
  readonly info: ShellCommandInfo;
  readonly wordIndex: number;
},): WordAt | typeof NO_WORD_SOURCE {
  if (wordIndex === 0) {
    /**
     Source spelling of the command word, when the analyzer supplied one.
     */
    const sourceText = info.nameSourceText;
    if (sourceText === undefined)
      return NO_WORD_SOURCE;
    return {
      value: info.name,
      sourceText,
      ...(info.nameSpan === undefined ? {} : { end: info.nameSpan.end, }),
    };
  }
  /**
   Argument position after the command word.
   */
  const argIndex = wordIndex - 1;
  /**
   Source spelling of that argument.
   */
  const source = info.argSources[argIndex];
  /**
   Source span of that argument.
   */
  const span = info.argSourceSpans[argIndex];
  if (source === undefined)
    return NO_WORD_SOURCE;
  return {
    value: source.value,
    sourceText: source.sourceText,
    ...(span === undefined ? {} : { end: span.end, }),
  };
}

/**
 Reads one raw word as a word whose value is also its source spelling, since the raw reader
 has already lost the quoting of a command the parser rejected.

 @param value - raw word value

 @returns word value, source spelling and no span

 @example
 ```typescript
 rawWordOf({ value: '--user' });
 ```
 */
function rawWordOf({ value, }: { readonly value: string; },): WordAt {
  return {
    value,
    sourceText: value,
  };
}

//endregion Word reads

//region Call reading

/**
 Reads one short option word, including any letters clustered in it and any attached or
 following required value.

 @param word - short option word starting with `-`

 @param sourceText - word's source spelling

 @param index - index of that word

 @returns the next index and whether the word names a slice, or why it cannot be read

 @example
 ```typescript
 readShortOptionWord({ word: '-qu', sourceText: '-qu', index: 1 });
 ```
 */
function readShortOptionWord({
  word,
  sourceText,
  index,
}: {
  readonly word: string;
  readonly sourceText: string;
  readonly index: number;
},): ShortWordOutcome {
  if (shellWordCarriesExpansion(sourceText,))
    return { kind: 'unreadable', detail: `the option \`${sourceText}\` expands at run time`, };
  /**
   Offset of the letter being read inside the short option word.
   */
  let letterOffset = 1;
  while (letterOffset < word.length) {
    /**
     Letter at the inspected offset.
     */
    const letter = word.charAt(letterOffset,);
    /**
     Option row this letter names.
     */
    const option = SHORT_OPTIONS.get(letter,);
    if (option === undefined)
      return { kind: 'unreadable', detail: `the short option \`-${letter}\` is not in the systemd-run option table this guard reads`, };
    /**
     Whether this letter names where the unit sits.
     */
    const namesSlice = (option.long === 'slice') || (option.long === 'slice-inherit');
    if (option.long === 'help')
      return { kind: 'ok', nextIndex: index + 1, namesSlice: false, printsAndExits: true, };
    if (option.required) {
      /**
       Whether the rest of this word carries the attached value.
       */
      const carriesAttachedValue = (letterOffset + 1) < word.length;
      return {
        kind: 'ok',
        nextIndex: carriesAttachedValue ? index + 1 : index + 2,
        namesSlice,
      };
    }
    if (namesSlice)
      return { kind: 'ok', nextIndex: index + 1, namesSlice: true, };
    letterOffset += 1;
  }
  return { kind: 'ok', nextIndex: index + 1, namesSlice: false, };
}

/**
 Reads one `systemd-run` call's words and says whether it needs the slice word.

 The walk reads options the way `systemd-run` does: options may stand in any order, `--`
 ends them, the first non-option word is the command word, and the last `--user` or
 `--system` wins. `--slice=` and `--slice-inherit` both say where the unit sits, so a
 call carrying either is left alone. A word whose spelling the shell computes at run time,
 or an option outside the table, is refused because it may change whether the call is
 `--user`, names a slice, or is already at its command word.

 @param words - words of the command, the command name first

 @param programIndex - index of the `systemd-run` program word in `words`

 @param wordAt - reader for one word value, source spelling and optional end offset

 @returns whether the call needs the slice, is left alone, or cannot be read without doubt

 @example
 ```typescript
 readSystemdRunCall({ words: ['systemd-run', '--user', '--', 'true'], programIndex: 0, wordAt });
 ```
 */
function readSystemdRunCall({
  words,
  programIndex,
  wordAt,
}: {
  readonly words: readonly string[];
  readonly programIndex: number;
  readonly wordAt: (index: number,) => WordAt | typeof NO_WORD_SOURCE;
},): CallReadOutcome {
  return (function walkOptions(): CallReadOutcome {
    /**
     The manager the call names so far; the last scope option wins, as it does in the tool.
     */
    let scope: 'user' | 'system' = 'system';
    /**
     Whether any option before the command word names where the unit sits.
     */
    let namesSlice = false;
    /**
     Whether an option asks the tool to print help or its version and exit before any unit starts.
     */
    let printsAndExits = false;
    /**
     Index of the next word to read.
     */
    let index = programIndex + 1;
    while (index < words.length) {
      /**
       Value of the word at the current index.
       */
      const word = words[index];
      if (word === undefined)
        break;
      if (word === '--')
        break;
      /**
       Value, source spelling and end offset of the word being read.
       */
      const at = wordAt(index,);
      if (at === NO_WORD_SOURCE)
        return { kind: 'unreadable', detail: 'a word of the call has no source spelling in the parsed command', };

      if (word === '-' || (!word.startsWith('-',))) {
        if (shellWordCarriesExpansion(at.sourceText,))
          return { kind: 'unreadable', detail: `the word \`${at.sourceText}\` expands at run time and may be an option or the command word`, };
        break;
      }

      if (word.startsWith('--',)) {
        /**
         Offset of the attached value, or -1 when none is attached.
         */
        const equals = word.indexOf('=', 2,);
        /**
         Long option name before any attached value.
         */
        const name = equals === -1 ? word.slice(2,) : word.slice(2, equals,);
        /**
         Option row the name resolves to.
         */
        const option = optionOfLongName({ name, },);
        if (option === NO_OPTION)
          return { kind: 'unreadable', detail: `the option \`${at.sourceText}\` is not in the systemd-run option table this guard reads`, };
        if ((option.long === 'help') || (option.long === 'version'))
          printsAndExits = true;
        if (option.long === 'user')
          scope = 'user';
        if (option.long === 'system')
          scope = 'system';
        if ((option.long === 'slice') || (option.long === 'slice-inherit')) {
          namesSlice = true;
          if (scope === 'user')
            return { kind: 'leave', };
        }
        index += (option.required && equals === -1) ? 2 : 1;
        continue;
      }

      /**
       What this short option word came to.
       */
      const shortWord = readShortOptionWord({
        word,
        sourceText: at.sourceText,
        index,
      },);
      if (shortWord.kind === 'unreadable')
        return shortWord;
      if (shortWord.printsAndExits === true)
        printsAndExits = true;
      if (shortWord.namesSlice) {
        namesSlice = true;
        if (scope === 'user')
          return { kind: 'leave', };
      }
      index = shortWord.nextIndex;
    }
    if ((scope !== 'user') || printsAndExits)
      return { kind: 'leave', };
    return namesSlice ? { kind: 'leave', } : { kind: 'needs-slice', };
  })();
}

//endregion Call reading

//region Refusal text

/**
 Builds the refusal for a call this guard could not edit without doubt.

 @param detail - which call shape stopped the guard

 @returns refusal naming what happened and the call to type instead

 @example
 ```typescript
 systemdRunSliceRefusal({ detail: 'the command does not parse' });
 ```
 */
function systemdRunSliceRefusal({ detail, }: { readonly detail: string; },): string {
  return [
    `Blocked: a \`systemd-run --user\` call in this command names no slice, and this guard could not place \`${SLICE_WORD}\` in it because ${detail}.`,
    `Write the slice into the call yourself, for example \`${EXAMPLE_CALL}\`.`,
    "A unit started with `systemd-run --user` and no `--slice` lands in `app.slice`, outside the agent slice the polkit rule on this machine knows, so a request from inside it that needs authorization can put a password dialog on the desktop.",
  ]
    .join(' ',);
}

//endregion Refusal text

//region Command inspection

/**
 Inspects one parsed command for `systemd-run` calls and nested shell script strings.

 @param command - the whole command text, for span validation

 @param info - one parsed command record

 @returns insertions for slice-less calls, or a refusal

 @example
 ```typescript
 inspectParsedCommand({ command, info });
 ```
 */
function inspectParsedCommand({
  command,
  info,
}: {
  readonly command: string;
  readonly info: ShellCommandInfo;
},): CommandInspection {
  /**
   Command words with every wrapper layer stripped.
   */
  const wrapped = unwrapWrappers({
    words: [
      info.name,
      ...info.args,
    ],
  },);
  /**
   Shell script strings this command hands to a shell or wrapper.
   */
  const nestedSources = [
    ...wrapped.payloads,
    ...shellScriptPayloads({ words: wrapped.words, },),
  ];
  for (const nestedSource of nestedSources) {
    /**
     What the nested script text needs.
     */
    const nested = systemdRunSliceRewrite({ command: nestedSource, },);
    if (nested.kind !== 'unchanged')
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({
          detail: 'the call stands inside a shell string this guard changes only when it is written out, not inside a string',
        },),
      };
  }

  /**
   Insertion offsets for this command's slice-less `systemd-run --user` calls.
   */
  const insertions: number[] = [];
  for (const [layerIndex, wrapperName,] of wrapped.wrapperNames.entries()) {
    if (wrapperName !== 'systemd-run')
      continue;
    /**
     Index in `[info.name, ...info.args]` of the systemd-run program word.
     */
    const programIndex = wrapped.wrapperWordIndexes[layerIndex];
    if (programIndex === undefined)
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word has no known position in the command', },),
      };
    /**
     Outcome of reading this call's options.
     */
    const outcome = readSystemdRunCall({
      words: [
        info.name,
        ...info.args,
      ],
      programIndex,
      wordAt: function wordAt(index,) {
        return parsedWordAt({
          info,
          wordIndex: index,
        },);
      },
    },);
    if (outcome.kind === 'unreadable')
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: outcome.detail, },),
      };
    if (outcome.kind === 'leave')
      continue;
    /**
     Word record of the systemd-run program word whose end the slice word follows.
     */
    const programWord = parsedWordAt({
      info,
      wordIndex: programIndex,
    },);
    if (programWord === NO_WORD_SOURCE || programWord.end === undefined)
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word has no source span in the parsed command', },),
      };
    /**
     Index in `info.args` of that program word, or -1 for the command name itself.
     */
    const argIndex = programIndex - 1;
    /**
     Start offset of the program word's source spelling.
     */
    const start = argIndex === -1
      ? info.nameSpan?.start
      : info.argSourceSpans[argIndex]?.start;
    if ((start === undefined) || (command.slice(start, programWord.end,) !== programWord.sourceText))
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word\'s source spelling does not match its place in the command', },),
      };
    insertions.push(programWord.end,);
  }
  return { kind: 'ok', insertions, };
}

/**
 Inspects a command the parser rejected from its raw word runs, refusing any call that
 names no slice or cannot be read without doubt.

 @param command - the unparsable command text

 @returns unchanged when no raw run names a slice-less `systemd-run --user` call, otherwise a refusal

 @example
 ```typescript
 inspectUnparsableCommand({ command: 'systemd-run --user x "unterminated' });
 ```
 */
function inspectUnparsableCommand({ command, }: { readonly command: string; },): SystemdRunSliceOutcome {
  for (const run of rawCommandWordRuns({ source: command, },)) {
    /**
     Wrapper layers and program words the raw run reveals.
     */
    const wrapped = unwrapWrappers({ words: run, },);
    for (const [layerIndex, wrapperName,] of wrapped.wrapperNames.entries()) {
      if (wrapperName !== 'systemd-run')
        continue;
      /**
       Index of the systemd-run program word in the raw run.
       */
      const programIndex = wrapped.wrapperWordIndexes[layerIndex];
      if (programIndex === undefined) {
        return {
          kind: 'refused',
          reason: systemdRunSliceRefusal({ detail: 'the command does not parse and the systemd-run word has no known position', },),
        };
      }
      /**
       Outcome of reading this raw call's options.
       */
      const outcome = readSystemdRunCall({
        words: run,
        programIndex,
        wordAt: function wordAt(index,) {
          /**
           Raw word at one index.
           */
          const value = run[index];
          return value === undefined ? NO_WORD_SOURCE : rawWordOf({ value, },);
        },
      },);
      if (outcome.kind === 'leave')
        continue;
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({
          detail: outcome.kind === 'unreadable'
            ? `the command does not parse and ${outcome.detail}`
            : 'the command does not parse, so the guard cannot tell where to place the option',
        },),
      };
    }
  }
  return { kind: 'unchanged', command, };
}

/**
 Rewrites one shell command so every `systemd-run --user` call that names no slice carries
 `--slice=agent.slice`, leaving calls that name a slice or do not name `--user` untouched.

 @param command - shell command from the `bash` tool input

 @returns the unchanged command, the rewritten command, or a refusal telling the agent what to type

 @example
 ```typescript
 systemdRunSliceRewrite({ command: 'systemd-run --user --scope -- true' });
 // { kind: 'rewritten', command: 'systemd-run --slice=agent.slice --user --scope -- true' }
 ```
 */
export function systemdRunSliceRewrite({ command, }: { readonly command: string; },): SystemdRunSliceOutcome {
  /**
   Parsed analysis of the command.
   */
  const analysis = analyzeShellCommand(command,);
  if (!analysis.parsed)
    return inspectUnparsableCommand({ command, },);

  /**
   Every end offset at which the slice word is inserted.
   */
  const insertions: number[] = [];
  for (const info of analysis.commands) {
    /**
     What this one parsed command needs.
     */
    const inspection = inspectParsedCommand({
      command,
      info,
    },);
    if (inspection.kind === 'refused')
      return { kind: 'refused', reason: inspection.reason, };
    insertions.push(...inspection.insertions,);
  }
  if (insertions.length === 0)
    return { kind: 'unchanged', command, };

  /**
   Unique insertion offsets from right to left, so each offset stays valid as the text grows.
   */
  const ordered = [...new Set(insertions,),].toSorted(function descending(a, b,) {
    return b - a;
  },);
  /**
   Changed command text, built by inserting each word into the original string.
   */
  let rewritten = command;
  for (const offset of ordered)
    rewritten = `${rewritten.slice(0, offset,)} ${SLICE_WORD}${rewritten.slice(offset,)}`;
  return { kind: 'rewritten', command: rewritten, };
}

//endregion Command inspection

export {
  EXAMPLE_CALL,
  SLICE_A_RUNS_UNIT_LANDS_IN,
  SLICE_WORD,
};
