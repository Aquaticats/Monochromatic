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
  type ShellCommandInfo,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { unwrapWrappers, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/command-wrapper-words.ts';
import { shellScriptPayloads, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/shell-script-payloads.ts';
import {
  NO_WORD_SOURCE,
  readSystemdRunCall,
  type WordAt,
} from './systemd-run-call-reading.ts';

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
 What inspecting one parsed command found.
 */
type CommandInspection =
  | {
    /**
     The command needs the slice word inserted at each offset listed.
     */
    readonly kind: 'ok';
    /**
     Insertion offsets, one per slice-less call.
     */
    readonly insertions: readonly number[];
  }
    | {
    /**
     The command holds a call this guard could not edit without doubt.
     */
      readonly kind: 'refused';
    /**
     The refusal reason shown to the model and the user.
     */
      readonly reason: string;
    };

//endregion Types

//region Word reads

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
      ...(info.nameSpan === undefined ? {} : { end: info.nameSpan
        .end, }),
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
    .join(
    ' ',
    );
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
    if (nested.kind !== 'unchanged') {
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({
          detail: 'the call stands inside a shell string this guard changes only when it is written out, not inside a string',
        },),
      };
    }
  }

  /**
   Insertion offsets for this command's slice-less `systemd-run --user` calls.
   */
  const insertions: number[] = [];
  for (const [layerIndex, wrapperName,] of wrapped.wrapperNames
    .entries()) {
    if (wrapperName !== 'systemd-run')
      continue;
    /**
     Index in `[info.name, ...info.args]` of the systemd-run program word.
     */
    const programIndex = wrapped.wrapperWordIndexes[layerIndex];
    if (programIndex === undefined) {
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word has no known position in the command', },),
      };
    }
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
    if (outcome.kind === 'unreadable') {
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: outcome.detail, },),
      };
    }
    if (outcome.kind === 'leave')
      continue;
    /**
     Word record of the systemd-run program word whose end the slice word follows.
     */
    const programWord = parsedWordAt({
      info,
      wordIndex: programIndex,
    },);
    if ((programWord === NO_WORD_SOURCE) || (programWord.end === undefined)) {
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word has no source span in the parsed command', },),
      };
    }
    /**
     Index in `info.args` of that program word, or -1 for the command name itself.
     */
    const argIndex = programIndex - 1;
    /**
     Start offset of the program word's source spelling.
     */
    const start = argIndex === (-1)
      ? info.nameSpan
        ?.start
      : info.argSourceSpans[argIndex]
        ?.start;
    if ((start === undefined) || (command.slice(
      start,
      programWord.end,
    ) !== programWord.sourceText)) {
      return {
        kind: 'refused',
        reason: systemdRunSliceRefusal({ detail: 'the systemd-run word\'s source spelling does not match its place in the command', },),
      };
    }
    insertions.push(programWord.end,);
  }
  return {
    kind: 'ok',
    insertions,
  };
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
    for (const [layerIndex, wrapperName,] of wrapped.wrapperNames
      .entries()) {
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
  return {
    kind: 'unchanged',
    command,
  };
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
      return {
        kind: 'refused',
        reason: inspection.reason,
      };
    insertions.push(...inspection.insertions,);
  }
  if (insertions.length === 0)
    return {
      kind: 'unchanged',
      command,
    };

  /**
   Unique insertion offsets from right to left, so each offset stays valid as the text grows.
   */
  const ordered = [...new Set(insertions,),].toSorted(function descending(
    a,
    b,
  ) {
    return b - a;
  },);
  return (function insertEach(): SystemdRunSliceOutcome {
    /**
     Changed command text, built by inserting each word into the original string.
     */
    let rewritten = command;
    for (const offset of ordered)
      rewritten = `${rewritten.slice(
        0,
        offset,
      )} ${SLICE_WORD}${rewritten.slice(offset,)}`;
    return {
      kind: 'rewritten',
      command: rewritten,
    };
  })();
}

//endregion Command inspection

export {
  EXAMPLE_CALL,
  SLICE_A_RUNS_UNIT_LANDS_IN,
  SLICE_WORD,
};
