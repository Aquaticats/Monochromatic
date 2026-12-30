/**
 The option table the guard reads, held against the tools this machine has: every long name and every short letter is given to the
 real `systemctl` and `systemd-run` with a value attached and then `--version`, which reads the option and prints the version before
 any request is made, so no test here asks a service manager for anything.

 A tool that answers "doesn't allow an argument" takes no value there, and a tool that prints its version took the value: those are
 the two answers the table says a row is. A row the tool and the table disagree about fails here, which is how a systemd release whose
 options changed shows up, since a guard that guesses an option's value would read the next word as that value and could let a word
 like `--user` pass as one.

 A tool older than the release the tables were read from does not know every row. It refuses a whole call that holds such an option,
 so no manager is reached however the guard read it, and there is no value to compare. What matters there is that this package's own
 calls hold no such option, which the last case of each tool asks. A tool of the tables' own release or a later one has to know
 every row.

 A machine whose tools are not there fails here, and is passed over only when the run states that it knows, through the variable of
 `fail-or-skip-a-test-whose-need-is-absent-fixture.ts`. The guard itself refuses to arm a run there
 (`arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts`).

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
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
  SYSTEMD_RELEASE_OF_THE_OPTION_TABLES,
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
 What a tool older than systemd 258 prints in the same place, which reads its options with the C library's `getopt_long`:
 `systemctl -a1` of systemd 255 answers `invalid option -- '1'` (captured 2026-12-24 on Ubuntu 24.04).
 */
const THE_REST_IS_AN_OPTION_TO_AN_OLDER_TOOL = 'invalid option -- \'1\'';

/**
 What `systemctl` adds to its refusal of `-.`, which is a row of its own table: the letter stands there to say how to name a unit
 that begins with a dash, so this refusal comes from a tool that knows the option.
 */
const THE_HINT_OF_THE_DOT_LETTER = 'to specify units starting with a dash';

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
 How the name of a source ends when its words are not calls of the package: a test, a fixture, and the tables themselves.
 */
const ENDINGS_OF_SOURCES_THAT_ARE_NO_CALL: readonly string[] = [
  '.unit.test.ts',
  'fixture.ts',
  '.data.ts',
];

/**
 How a word that sets up a unit begins, which a helper writes for `systemd-run` without naming the program.
 */
const WORDS_THAT_SET_UP_A_UNIT: readonly string[] = ['property', 'unit', 'slice', 'expand-environment',].flatMap(
  function quoted(name,) {
    return [`'--${name}'`, `'--${name}=`, `\`--${name}=`,];
  },
);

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
   What the tool printed. Without this variable a tool of systemd 263 refuses an experimental option such as `--introspect-cli`
   before it says whether the option takes a value.
   */
  const run = spawnSync(`/usr/bin/${program}`, ['--user', word, '--version',], {
    encoding: 'utf8',
    env: { ...process.env, SYSTEMD_EXPERIMENTAL: '1', },
  },);
  return `${run.stdout}${run.stderr}`;
}

/**
 What a tool made of one option: it took the value, it takes none, or it does not know the option.
 */
type ReadOfAnAnswer = 'value' | 'none' | 'unknown';

/**
 Reads what the tool's answer says about one option: the tool does not know it, refused an argument at all, or took the value and
 printed the version or refused the value itself.

 @param answer - what the tool printed

 @param name - the option as the row names it, without its dashes

 @param long - whether that name is the long one

 @returns what the tool made of the option

 @example
 ```ts
 const read = readOfTheAnswer({ answer: "unrecognized option '--pty-late=1'", name: 'pty-late', long: true });
 ```
 */
function readOfTheAnswer({ answer, name, long, }: {
  readonly answer: string;
  readonly name: string;
  readonly long: boolean;
},): ReadOfAnAnswer {
  if ([THE_REST_IS_AN_OPTION, THE_REST_IS_AN_OPTION_TO_AN_OLDER_TOOL, NO_ARGUMENT_SENTENCE,].some(function isSaid(sentence,) {
    return answer.includes(sentence,);
  },)) {
    return 'none';
  }
  if (answer.includes(THE_HINT_OF_THE_DOT_LETTER,)) {
    return 'value';
  }
  /**
   How each generation of the tools names an option it does not know. An older one repeats the attached value after a long name.
   */
  const unknownSentences = long
    ? [`unrecognized option '--${name}'`, `unrecognized option '--${name}=`,]
    : [`unrecognized option '-${name}'`, `invalid option -- '${name}'`,];
  return unknownSentences.some(function isSaid(sentence,) {
    return answer.includes(sentence,);
  },)
    ? 'unknown'
    : 'value';
}

/**
 Probes every row of one tool that has a name of one kind.

 @param tool - the tool and its table

 @param long - whether the long names are probed rather than the letters

 @returns each probed row's name beside what the tool made of it and what the table says

 @example
 ```ts
 const probed = probedRows({ tool: { program: 'systemctl', options: OPTIONS_OF_SYSTEMCTL }, long: true });
 ```
 */
function probedRows({ tool, long, }: {
  readonly tool: (typeof TOOLS_AND_THEIR_TABLES)[number];
  readonly long: boolean;
},): readonly { readonly name: string; readonly read: ReadOfAnAnswer; readonly tableSaysValue: boolean }[] {
  return tool.options.flatMap(function oneRow(row,) {
    /**
     The word this row is probed with.
     */
    const checked = wordOf({ row, long, },);
    if ('none' in checked) {
      return [];
    }
    /**
     The name of this kind, which the word was just written from.
     */
    const name = (long ? row.long : row.short) ?? '';
    return [{
      name,
      read: readOfTheAnswer({ answer: answerOfTheTool({ program: tool.program, word: checked.word, },), name, long, },),
      tableSaysValue: row.arity !== 'none',
    },];
  },);
}

/**
 The release of the installed tool, read from the first line of its `--version`, such as `systemd 255 (255.4-1ubuntu8)`.

 @param program - the tool to ask

 @returns that release's number

 @throws Error when the first line names none

 @example
 ```ts
 const release = releaseOf({ program: 'systemctl' });
 ```
 */
function releaseOf({ program, }: { readonly program: SystemManagerProgram },): number {
  /**
   What the tool answered `--version` with.
   */
  const { stdout, } = spawnSync(`/usr/bin/${program}`, ['--version',], { encoding: 'utf8', },);
  /**
   The name systemd gives itself and the number after it.
   */
  const [name, release,] = stdout.split(' ', 2,);
  if ((name !== 'systemd') || (release === undefined) || Number.isNaN(Number(release,),)) {
    throw new Error(`/usr/bin/${program} --version named no systemd release: ${stdout}`,);
  }
  return Number(release,);
}

/**
 Whether a source writes words for one of the tools: it names the tool in a quoted word, or, for `systemd-run`, it writes a word that
 sets up a unit and does not name `systemctl`. A file that writes words for neither, such as a call of `gh`, is left out, so its
 options are not read as options of the tool.

 @param program - the tool

 @param text - what the source holds

 @returns whether its words are read as words for that tool

 @example
 ```ts
 const writes = writesWordsFor({ program: 'systemctl', text: "command: 'systemctl'," });
 ```
 */
function writesWordsFor({ program, text, }: { readonly program: SystemManagerProgram; readonly text: string },): boolean {
  return text.includes(`'${program}'`,)
    || ((program === 'systemd-run') && (!text.includes('\'systemctl\'',)) && WORDS_THAT_SET_UP_A_UNIT.some(function holds(word,) {
      return text.includes(word,);
    },));
}

/**
 The words of this package's own sources that write one of some long options: the name in a quoted word, alone or with its value.

 @param names - the long names to look for, without their dashes

 @returns each name a source writes, beside that source's file name

 @example
 ```ts
 const written = await writtenByThePackage({ program: 'systemd-run', names: ['pty-late'] });
 ```
 */
async function writtenByThePackage({ program, names, }: {
  readonly program: SystemManagerProgram;
  readonly names: readonly string[];
},): Promise<readonly string[]> {
  /**
   The package's own sources whose words are calls of it.
   */
  const files = (await readdir(import.meta.dirname,)).filter(function isACallersSource(file,) {
    return file.endsWith('.ts',) && (!ENDINGS_OF_SOURCES_THAT_ARE_NO_CALL.some(function endsSo(ending,) {
      return file.endsWith(ending,);
    },));
  },);
  /**
   What each of them holds.
   */
  const texts = await Promise.all(files.map(async function readSource(file,) {
    return { file, text: await readFile(join(import.meta.dirname, file,), 'utf8',), };
  },),);
  return texts.filter(function isACallerOfTheTool({ text, },) {
    return writesWordsFor({ program, text, },);
  },).flatMap(function namesWrittenIn({ file, text, },) {
    return names.filter(function isWritten(name,) {
      return [`'--${name}'`, `'--${name}=`, `\`--${name}=`,].some(function holds(word,) {
        return text.includes(word,);
      },);
    },).map(function besideItsFile(name,) {
      return `--${name} in ${file}`;
    },);
  },);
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
            name: `every long name ${tool.program} knows takes the value this table says it takes`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              /**
               The rows whose long name the tool and this table read differently.
               */
              const disagreements = probedRows({ tool, long: true, },).filter(function differs({ read, tableSaysValue, },) {
                return (read !== 'unknown') && ((read === 'value') !== tableSaysValue);
              },).map(function nameOfTheRow({ name, },) {
                return name;
              },);
              expect(disagreements,).toStrictEqual([],);
            }, },),
          },),
          it({
            name: `every short letter ${tool.program} knows takes the value this table says it takes`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              /**
               Every row with a letter, probed.
               */
              const probed = probedRows({ tool, long: false, },);
              /**
               The letters whose own handler answered first, so that the table can be held to the list of them.
               */
              const answeredFirst = probed.map(function asTheListNamesIt({ name, },) {
                return `${tool.program} -${name}`;
              },).filter(function answersFirst(key,) {
                return LETTERS_THAT_ANSWER_FIRST.has(key,);
              },);
              /**
               The rows whose short letter the tool and this table read differently. A letter whose own handler answers says nothing
               about a value, so no row of the list is compared.
               */
              const disagreements = probed.filter(function differs({ name, read, tableSaysValue, },) {
                return (!LETTERS_THAT_ANSWER_FIRST.has(`${tool.program} -${name}`,))
                  && (read !== 'unknown')
                  && ((read === 'value') !== tableSaysValue);
              },).map(function nameOfTheRow({ name, },) {
                return name;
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
          it({
            name: `${tool.program} knows every option this package writes, and at the tables' own release every row of its table`,
            ...testWithItsNeeds({ ...probeTheTool({ program: tool.program, },), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
              /**
               The long names of the table the tool does not know.
               */
              const unknownLong = probedRows({ tool, long: true, },).filter(function isUnknown({ read, },) {
                return read === 'unknown';
              },).map(function nameOfTheRow({ name, },) {
                return name;
              },);
              // A positive control for the search: every call of this package to either tool names the account's manager.
              expect(await writtenByThePackage({ program: tool.program, names: ['user',], },),).not.toStrictEqual([],);
              expect(await writtenByThePackage({ program: tool.program, names: unknownLong, },),).toStrictEqual([],);
              if (releaseOf({ program: tool.program, },) >= SYSTEMD_RELEASE_OF_THE_OPTION_TABLES) {
                expect([
                  ...unknownLong,
                  ...probedRows({ tool, long: false, },).filter(function isUnknown({ read, },) {
                    return read === 'unknown';
                  },).map(function nameOfTheRow({ name, },) {
                    return name;
                  },),
                ],).toStrictEqual([],);
              }
            }, },),
          },),
        ];
      },),
    },),
  ],
},);
