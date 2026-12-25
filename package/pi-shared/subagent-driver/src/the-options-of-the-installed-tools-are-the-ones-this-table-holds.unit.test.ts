/**
 The option table the guard reads, held against the tools this machine has: every long name and every short letter is given to the
 real `systemctl` and `systemd-run` with a value attached and then `--version`, which reads the option and prints the version before
 any request is made, so no test here asks a service manager for anything.

 A tool that answers "doesn't allow an argument" takes no value there, and a tool that prints its version took the value: those are
 the two answers the table says a row is. A row the tool and the table disagree about fails here, which is how a systemd release whose
 options changed shows up, since a guard that guesses an option's value would read the next word as that value and could let a word
 like `--user` pass as one.

 A machine whose tools are not there fails here, and is passed over only when the run states that it knows, through the variable of
 `fail-or-skip-a-test-whose-need-is-absent-fixture.ts`. The guard itself refuses to arm a run there
 (`arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts`).

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  type OptionOfATool,
  type SystemManagerProgram,
} from '../dist/final/node/index.mjs';
import {
  SYSTEM_MANAGER_TOOLS_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from './fail-or-skip-a-test-whose-need-is-absent-fixture.ts';

//region Constants

/**
 The value handed to every option, which each tool reads as its own kind of argument and refuses where it is not one.

 The answers that are the value's own refusal are still answers: the tool read the option as one that takes a value.
 */
const A_VALUE = '1';

/**
 The message a tool prints for an option that takes no value, which is the answer a row with no value must get.
 */
const NO_ARGUMENT_SENTENCE = 'doesn\'t allow an argument';

/**
 The message a tool prints for the character after a letter that takes no value: the letter ended the cluster, and the rest of the
 word was read as another option.

 `systemctl -a1` answers `systemctl: unrecognized option '-1'` this way (`src/shared/options.c` at v262, where
 `short_option_offset` moves to the next character when an option takes no value).
 */
const THE_REST_IS_AN_OPTION = 'unrecognized option \'-1\'';

/**
 The letters whose own handler answers before the rest of the word is read, so the answer they give says nothing about whether they
 take a value.

 `-h` prints the help and leaves, and `systemctl -r` is `--recursive`, whose handler refuses on this account before parsing continues.
 Both are held here so that a letter which starts answering first in a later release shows up as this list changing.
 */
const LETTERS_THAT_ANSWER_FIRST: ReadonlySet<string> = new Set([
  'systemctl -h',
  'systemctl -r',
  'systemd-run -h',
],);

/**
 The tools this test probes, each beside the table the guard holds of it.
 */
const TOOLS_AND_THEIR_TABLES: readonly {
  readonly program: SystemManagerProgram;
  readonly options: readonly OptionOfATool[];
}[] = [
  { program: 'systemctl', options: OPTIONS_OF_SYSTEMCTL, },
  { program: 'systemd-run', options: OPTIONS_OF_SYSTEMD_RUN, },
];

//endregion Constants

//region Probing one option

/**
 Says whether a tool is there to be probed.

 @param program - the tool's name

 @returns whether `/usr/bin` holds a program of that name

 @example
 ```ts
 const there = isInstalled({ program: 'systemctl' });
 ```
 */
function isInstalled({ program, }: { readonly program: SystemManagerProgram },): boolean {
  /**
   What the tool answered `--version` with.
   */
  const run = spawnSync(`/usr/bin/${program}`, ['--version',], { encoding: 'utf8', },);
  return run.status === 0;
}

/**
 What a test of one tool needs: the tool.

 @param program - the tool's name

 @returns the lack of the tool, or nothing when `/usr/bin` holds it

 @example
 ```ts
 const { lack, } = probeTheTool({ program: 'systemctl', });
 ```
 */
function probeTheTool({ program, }: { readonly program: SystemManagerProgram },): NeedProbe {
  return isInstalled({ program, },)
    ? {}
    : {
      lack: {
        reason: `/usr/bin/${program} --version did not succeed, so this machine has no ${program} to probe`,
        variable: SYSTEM_MANAGER_TOOLS_ABSENT_VARIABLE,
      },
    };
}

/**
 Gives one option to the installed tool with a value attached, and reads what the tool made of it.

 `--version` stands after the option, so the tool prints it and leaves: an option the tool refuses stops it first, and the version it
 prints is the proof that the option took the value.

 @param program - the tool to ask

 @param word - the option as it is written, with the value attached

 @returns what the tool printed, its standard output before its standard error

 @example
 ```ts
 const answer = answerOfTheTool({ program: 'systemctl', word: '--user=1' });
 ```
 */
function answerOfTheTool({ program, word, }: {
  readonly program: SystemManagerProgram;
  readonly word: string;
},): string {
  /**
   What the tool printed.
   */
  const run = spawnSync(`/usr/bin/${program}`, ['--user', word, '--version',], { encoding: 'utf8', },);
  return `${run.stdout}${run.stderr}`;
}

/**
 Reads what the tool's answer says about the option's value: the tool refused the value, refused an argument at all, or took the
 value and printed the version.

 @param answer - what the tool printed

 @returns whether the tool treated the option as one that takes a value

 @example
 ```ts
 const read = readOfTheAnswer({ answer: 'systemd 262 (262.2-1-arch)\n' });
 ```
 */
function readOfTheAnswer({ answer, }: { readonly answer: string },): boolean {
  return !(answer.includes(NO_ARGUMENT_SENTENCE,) || answer.includes(THE_REST_IS_AN_OPTION,));
}

/**
 Writes a row's name the way the probe is remembered, so a letter that answers first is named in one place.

 @param program - the tool probed

 @param row - the row probed

 @param long - whether the row's long name is probed

 @returns the row as `systemctl -h` or `systemctl --user`, or nothing when the row has no name of that kind

 @example
 ```ts
 const key = keyOf({ program: 'systemctl', row: { short: 'h', long: 'help', arity: 'none' }, long: false });
 ```
 */
function keyOf({ program, row, long, }: {
  readonly program: SystemManagerProgram;
  readonly row: OptionOfATool;
  readonly long: boolean;
},): { readonly key: string } | { readonly none: true } {
  /**
   The checked name this row is written with.
   */
  const checked = wordOf({ row, long, },);
  if ('none' in checked) {
    return checked;
  }
  // The value is not part of the row's name, so a key of its own is written from the name alone.
  return { key: `${program} ${long ? `--${row.long ?? ''}` : `-${row.short ?? ''}`}`, };
}

/**
 The word one row is probed with: a long name with the value attached, or a letter with the value attached.

 @param row - the row to probe

 @param long - whether the row's long name is probed rather than its short letter

 @returns the word, or nothing when the row has no name of that kind

 @example
 ```ts
 const word = wordOf({ row: { long: 'user', arity: 'none' }, long: true });
 ```
 */
function wordOf({ row, long, }: {
  readonly row: OptionOfATool;
  readonly long: boolean;
},): { readonly word: string } | { readonly none: true } {
  /**
   The name this row is written with.
   */
  const name = long ? row.long : row.short;
  if (name === undefined) {
    return { none: true, };
  }
  return { word: long ? `--${name}=${A_VALUE}` : `-${name}${A_VALUE}`, };
}

//endregion Probing one option

await describe({
  name: '',
  children: [
    describe({
      name: 'the options of the installed tools',
      children: TOOLS_AND_THEIR_TABLES.flatMap(function rowsOfOneTool(tool,) {
        return [
          it({
            name: `${tool.program} is here to be probed`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              expect(isInstalled({ program: tool.program, },),).toBe(true,);
            }, },),
          },),
          it({
            name: `every long name ${tool.program} reads takes the value this table says it takes`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              /**
               The rows whose long name the tool and this table read differently.
               */
              const disagreements = tool.options.filter(function oneLongName(row,) {
                /**
                 The word this row is probed with.
                 */
                const checked = wordOf({ row, long: true, },);
                if ('none' in checked) {
                  return false;
                }
                /**
                 Whether the tool treated the option as one that takes a value.
                 */
                const tookAValue = readOfTheAnswer({ answer: answerOfTheTool({ program: tool.program, word: checked.word, },), },);
                return tookAValue !== (row.arity !== 'none');
              },).map(function nameTheRow(row,) {
                return row.long ?? '';
              },);
              expect(disagreements,).toStrictEqual([],);
            }, },),
          },),
          it({
            name: `every short letter ${tool.program} reads takes the value this table says it takes`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              /**
               The letters whose own handler answered first, so that the table can be held to the list of them.
               */
              const answeredFirst: string[] = [];
              /**
               The rows whose short letter the tool and this table read differently.
               */
              const disagreements = tool.options.filter(function oneLetter(row,) {
                /**
                 The word this row is probed with.
                 */
                const checked = wordOf({ row, long: false, },);
                if ('none' in checked) {
                  return false;
                }
                /**
                 The row as a reader of the list of letters above names it.
                 */
                const named = keyOf({ program: tool.program, row, long: false, },);
                if (('key' in named) && LETTERS_THAT_ANSWER_FIRST.has(named.key,)) {
                  answeredFirst.push(named.key,);
                  // A letter whose own handler answers says nothing about a value, so this test compares no row with it.
                  return false;
                }
                /**
                 Whether the tool treated the letter as one that takes a value.
                 */
                const tookAValue = readOfTheAnswer({ answer: answerOfTheTool({ program: tool.program, word: checked.word, },), },);
                return tookAValue !== (row.arity !== 'none');
              },).map(function nameTheRow(row,) {
                return row.short ?? '';
              },);
              expect(disagreements,).toStrictEqual([],);
              // Every letter the list excuses is still a letter this table holds, so a stale excuse shows up here.
              expect(answeredFirst.toSorted(),).toStrictEqual(
                [...LETTERS_THAT_ANSWER_FIRST,].filter(function ofThisTool(key,) {
                  return key.startsWith(`${tool.program} `,);
                },).toSorted(),
              );
            }, },),
          },),
        ];
      },),
    },),
  ],
},);
