/**
 The two windows this package bounds a worktree add by, held to the ones the Git policy wrapper defines, and the rule that decides
 which of the two holds.

 The owner's answer of 2026-11-29
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence") says the launcher reads "the rule the wrapper applies to every Git
 process it starts: 60 seconds of silence for a quick step, 300 for a bulk one", so the figures and the subcommands that separate
 the two kinds are the wrapper's, and a launcher that guessed its own would end an add the wrapper's rule keeps.

 These controls read the wrapper's own source and its README in this checkout and fail when any of the four would differ from what
 the driver holds. Reading the source is what a control can do without building the wrapper, and it fails loudly on a release that
 rewords or renumbers either window.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BULK_STEP_QUIET_SECONDS,
  QUICK_STEP_QUIET_SECONDS,
  QUICK_STEP_SUBCOMMANDS,
  QUIET_WINDOW_VARIABLE,
  classOfAGitRun,
  classWordsOf,
  quietWindowMillisecondsOf,
  quietWindowsOf,
} from '../dist/final/node/index.mjs';

//region The wrapper's own files

/**
 The folder of the Git policy wrapper, read from this control's own place in this checkout.
 */
const WRAPPER_FOLDER = fileURLToPath(new URL('../../../git-policy/cli/', import.meta.url,),);

/**
 The file of the wrapper that defines the two windows, the variable and the subcommands that separate the two kinds of step.
 */
const CHILD_CLASS_FILE = join(
  WRAPPER_FOLDER,
  'src/native/push/child_class.rs',
);

/**
 The wrapper's README, which states the two windows in the words a person reads.
 */
const WRAPPER_README = join(
  WRAPPER_FOLDER,
  'README.md',
);

/**
 Reads the whole of one of the wrapper's files.

 @param path - the file to read

 @returns its text

 @example
 ```ts
 const source = await fromTheWrapper(CHILD_CLASS_FILE);
 ```
 */
async function fromTheWrapper(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Reads the whole seconds a Rust file gives a `Duration` constant.

 @param source - the file's text

 @param name - the constant's name, which the wrapper's own code uses

 @returns the seconds

 @throws Error when the file declares no such constant, or gives it no whole number of seconds, which is a wrapper this control
 cannot read

 @example
 ```ts
 const seconds = secondsOf({ source, name: 'PLUMBING_QUIET_WINDOW' });
 ```
 */
function secondsOf({
  source,
  name,
}: {
  readonly source: string;
  readonly name: string;
},): number {
  /**
   The words before the figure of that constant's own declaration.
   */
  const head = `pub const ${name}: Duration = Duration::from_secs(`;
  /**
   Where that declaration begins.
   */
  const at = source.indexOf(head,);
  if (at === (-1)) {
    throw new Error(`the wrapper's own source declares no ${name} constant`,);
  }
  /**
   The figure the declaration holds, with the `);` that closes it.
   */
  const declared = source.slice(at + head.length,);
  /**
   How many digits the figure has, counted so the figure can be sliced out of the declaration.
   */
  const digits = declared.slice(
    0,
    countOfLeadingDigits({ text: declared, },),
  );
  if ((digits === '') || (!declared.startsWith(');', digits.length,))) {
    throw new Error(`the wrapper's own ${name} constant holds no whole number of seconds`,);
  }
  return Number(digits,);
}

/**
 Counts the digits a text starts with.

 @param text - the text to read

 @returns how many digits it starts with, which is none when it starts with anything else

 @example
 ```ts
 const digits = countOfLeadingDigits({ text: '600);' });
 ```
 */
function countOfLeadingDigits({ text, }: { readonly text: string },): number {
  for (let end = 0;; end += 1) {
    /**
     The character at that place, which is empty text once the text has ended.
     */
    const character = text[end] ?? '';
    if ((character < '0') || (character > '9')) {
      return end;
    }
  }
}

/**
 Reads the subcommands a Rust file names in one constant's array.

 @param source - the file's text

 @param name - the constant's name

 @returns the subcommands

 @throws Error when the file declares no such array, which is a wrapper this control cannot read

 @example
 ```ts
 const names = namesOf({ source, name: 'PLUMBING_SUBCOMMANDS' });
 ```
 */
function namesOf({
  source,
  name,
}: {
  readonly source: string;
  readonly name: string;
},): readonly string[] {
  /**
   The array's own text, which is the declaration searched for followed by the names it holds.
   */
  const head = `pub const ${name}: &[&str] = &[`;
  /**
   Where that array begins.
   */
  const at = source.indexOf(head,);
  if (at === (-1)) {
    throw new Error(`the wrapper's own source declares no ${name} array`,);
  }
  /**
   The array's own text, up to the `];` that closes it.
   */
  const body = source.slice(at + head.length,)
    .split('];',)[0] ?? '';
  /**
   The names between the quotes the array writes them in.
   */
  const names: string[] = [];
  /**
   Where the reader is in the array's text.
   */
  let scanning = 0;
  while (scanning < body.length) {
    // A quoted name is one the array holds, and the comments around them hold none.
    /**
     Where the next quoted name begins.
     */
    const opens = body.indexOf('"', scanning,);
    if (opens === (-1)) {
      break;
    }
    /**
     Where it ends.
     */
    const closes = body.indexOf('"', opens + 1,);
    if (closes === (-1)) {
      break;
    }
    names.push(body.slice(
      opens + 1,
      closes,
    ),);
    scanning = closes + 1;
  }
  return names;
}

//endregion The wrapper's own files

await describe({
  name: '',
  children: [
    describe({
      name: 'the wrapper, as it stands in this checkout',
      concurrency: 1,
      children: [
        it({
          name: 'still names the variable the launcher reads its windows from',
          fn: async () => {
            /**
             The wrapper's own definition file.
             */
            const source = await fromTheWrapper(CHILD_CLASS_FILE,);
            expect(source,).toContain(`pub const CHILD_WAIT_VARIABLE: &str = "${QUIET_WINDOW_VARIABLE}";`,);
          },
        },),
        it({
          name: 'still gives a quick query step the window the launcher holds',
          fn: async () => {
            /**
             The wrapper's own definition file.
             */
            const source = await fromTheWrapper(CHILD_CLASS_FILE,);
            expect(secondsOf({
              source,
              name: 'PLUMBING_QUIET_WINDOW',
            },),).toBe(QUICK_STEP_QUIET_SECONDS,);
          },
        },),
        it({
          name: 'still gives a bulk step the window the launcher holds',
          fn: async () => {
            /**
             The wrapper's own definition file.
             */
            const source = await fromTheWrapper(CHILD_CLASS_FILE,);
            expect(secondsOf({
              source,
              name: 'OBJECT_QUIET_WINDOW',
            },),).toBe(BULK_STEP_QUIET_SECONDS,);
          },
        },),
        it({
          name: 'still counts the same subcommands as a quick query step',
          fn: async () => {
            /**
             The wrapper's own definition file.
             */
            const source = await fromTheWrapper(CHILD_CLASS_FILE,);
            expect([...namesOf({
              source,
              name: 'PLUMBING_SUBCOMMANDS',
            },),].toSorted(),).toEqual([...QUICK_STEP_SUBCOMMANDS,].toSorted(),);
          },
        },),
        it({
          name: 'still states both windows in its README, in the words the launcher quotes',
          fn: async () => {
            /**
             The wrapper's README.
             */
            const readme = await fromTheWrapper(WRAPPER_README,);
            expect(readme,).toContain(`default \`${String(QUICK_STEP_QUIET_SECONDS,)}\` for a quick query step and \`${String(BULK_STEP_QUIET_SECONDS,)}\` for a bulk step`,);
          },
        },),
      ],
    },),
    describe({
      name: quietWindowsOf.name,
      children: [
        it({
          name: 'takes the wrapper\'s own two figures when the variable names none',
          fn: async () => {
            expect(quietWindowsOf({ environment: {}, },),).toEqual({
              quickMilliseconds: QUICK_STEP_QUIET_SECONDS * 1_000,
              bulkMilliseconds: BULK_STEP_QUIET_SECONDS * 1_000,
            },);
          },
        },),
        it({
          name: 'gives both kinds of step one window when the variable names a positive whole number of seconds',
          fn: async () => {
            expect(quietWindowsOf({ environment: { [QUIET_WINDOW_VARIABLE]: '600', }, },),).toEqual({
              quickMilliseconds: 600_000,
              bulkMilliseconds: 600_000,
            },);
          },
        },),
        ...['0', '', '-5', '1.5', 'ten', '99999999999999999999',].map(function aValueTheWrapperIgnores(value,) {
          return it({
            name: `keeps the wrapper's own figures for "${value}", which the wrapper reads the same way`,
            fn: async () => {
              expect(quietWindowsOf({ environment: { [QUIET_WINDOW_VARIABLE]: value, }, },),).toEqual(
                quietWindowsOf({ environment: {}, },),
              );
            },
          },);
        },),
      ],
    },),
    describe({
      name: classOfAGitRun.name,
      children: [
        it({
          name: 'gives a query the wrapper lists the shorter window',
          fn: async () => {
            expect(classOfAGitRun({ subcommand: 'ls-tree', },),).toBe('quick-query',);
          },
        },),
        it({
          name: 'gives every other run, and a run that names no subcommand, the longer window',
          fn: async () => {
            expect(classOfAGitRun({ subcommand: 'ls-files', },),).toBe('bulk',);
            expect(classOfAGitRun({},),).toBe('bulk',);
          },
        },),
        it({
          name: 'says a kind of step in the wrapper\'s own words',
          fn: async () => {
            expect(classWordsOf({ stepClass: 'bulk', },),).toBe('a bulk step',);
            expect(classWordsOf({ stepClass: 'quick-query', },),).toBe('a quick query step',);
          },
        },),
        it({
          name: 'picks the window that holds for a step',
          fn: async () => {
            expect(quietWindowMillisecondsOf({
              stepClass: 'quick-query',
              windows: quietWindowsOf({ environment: {}, },),
            },),).toBe(QUICK_STEP_QUIET_SECONDS * 1_000,);
            expect(quietWindowMillisecondsOf({
              stepClass: 'bulk',
              windows: quietWindowsOf({ environment: {}, },),
            },),).toBe(BULK_STEP_QUIET_SECONDS * 1_000,);
          },
        },),
      ],
    },),
  ],
},);
