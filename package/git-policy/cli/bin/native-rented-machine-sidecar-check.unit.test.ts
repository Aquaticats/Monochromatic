/**
 What the check action adds to a round's rented machine, held to the sidecar's own task and to the snapshot it needs.

 The claim is that a round which changes a trait or a record the fuzz sidecar implements sees the sidecar red before it
 reports. Three things make that true, and each is a case here:

 - the words the machine runs are the sidecar's own `lint:types` task's compile, read out of
   `package/git-policy/cli.fuzz/mise.toml`, so the machine compiles what the sidecar's task compiles;
 - the check action's script runs those words and no other action's does, so a round's check is what sees the sidecar;
 - the snapshot the machine unpacks carries the sidecar's manifest, lock and sources, without which that compile could
   not start.

 A task that stops naming the sidecar fails the case below instead of passing a round that never compiled it, which is
 how the sidecar stayed uncompilable from 2026-12-02 to 2026-12-04 with every check green.
 */
import {
  existsSync,
  readFileSync,
} from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  actionScriptOf,
  cargoWordsOf,
  RENTED_SIDECAR_DIR,
  SIDECAR_CHECK_WORDS,
  sidecarCheckLinesOf,
  type RentedAction,
} from './native-rented-machine-command.ts';
import {
  rentedSnapshotEntries,
  sidecarCrate,
  sidecarEntriesOf,
  snapshotEntryNames,
} from './native-rented-machine-worktree-snapshot.ts';

//region The files these cases read

/**
 This package's own folder, which every path here is relative to.
 */
const packageRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 The worktree this package sits in, which the snapshot's entries are named below.
 */
const worktreeRoot = resolve(
  packageRoot,
  '..',
  '..',
  '..',
);

/**
 The sidecar's own `mise.toml`, which holds the task its compile is copied from.
 */
const sidecarMiseToml = readFileSync(
  resolve(
    worktreeRoot,
    'package',
    sidecarCrate,
    'mise.toml',
  ),
  'utf8',
);

/**
 The sidecar's own manifest, which names the crate it links.
 */
const sidecarManifest = readFileSync(
  resolve(
    worktreeRoot,
    'package',
    sidecarCrate,
    'Cargo.toml',
  ),
  'utf8',
);

/**
 The sidecar's own entries, which its compile and its generator controls read.
 */
const sidecarEntries = sidecarEntriesOf({ root: worktreeRoot, },);

//endregion The files these cases read

//region Reading one task's first run line

/**
 The lines of one task's block in a `mise.toml`.

 @param text - the file's text

 @param task - the task's name, as the table header spells it

 @returns the block's lines, from the header to the line before the next table

 @throws Error when the file holds no such table

 @example
 ```ts
 taskBlockLinesOf({ text: miseToml, task: 'lint:types' }); // ['[tasks."lint:types"]', 'description = …', 'run = [']
 ```
 */
function taskBlockLinesOf({
  task,
  text,
}: {
  readonly task: string;
  readonly text: string;
},): readonly string[] {
  /**
   The header this repository writes for a task whose name holds a colon.
   */
  const header = `[tasks."${task}"]`;
  /**
   Every line of the file.
   */
  const lines = text.split('\n',);
  /**
   Where this task's block begins.
   */
  const start = lines.indexOf(header,);
  if (start === (-1))
    throw new Error(`${task} has no table in the file this case read`,);
  /**
   Where the next table begins, or `-1` when this is the last one.
   */
  const next = lines.findIndex(function beginsALaterTable(line, index,) {
    return (index > start) && line.startsWith('[',);
  },);
  /**
   Where this task's block ends, which is the end of the file when no table follows it.
   */
  const end = next === (-1) ? lines.length : next;
  return lines.slice(
    start,
    end,
  );
}

/**
 The words of the first command in a task whose `run` is an array of commands.

 @param block - the task's own lines

 @returns the first command's words, split at its own spaces

 @throws Error when the block holds no array `run = [` or its first entry is not one basic string

 @example
 ```ts
 firstRunWordsOf({ block: taskBlockLinesOf({ text: sidecarMiseToml, task: 'lint:types' }) }); // ['cargo', 'check', …]
 ```
 */
function firstRunWordsOf({ block, }: { readonly block: readonly string[]; },): readonly string[] {
  /**
   Where the array opens.
   */
  const open = block.findIndex(function isTheArray(line: string,): boolean {
    return line.trim() === 'run = [';
  },);
  if (open === (-1))
    throw new Error('the task\'s run is not an array of commands',);
  /**
   The first entry of the array, which this case takes to be the compile.
   */
  const first = block[open + 1]?.trim();
  if (first === undefined)
    throw new Error('the task\'s run array holds no command',);
  /**
   The entry's double-quoted basic string, which JSON reads the way TOML reads the same escapes.
   */
  const written = first.endsWith(',',)
    ? first.slice(
      0,
      -1,
    )
    : first;
  if (!(written.startsWith('"',) && written.endsWith('"',)))
    throw new Error(`the task's first command is not one double-quoted string: ${written}`);
  /**
   What that string holds.
   */
  const unquoted: unknown = JSON.parse(written,);
  if ((typeof unquoted) !== 'string')
    throw new Error(`the task's first command did not read as one string: ${written}`);
  return unquoted.split(' ',);
}

//endregion Reading one task's first run line

await describe({
  name: '',
  children: [
    //region The words are the sidecar's own task's words

    describe({
      name: 'the words the machine runs',
      children: [
        it({
          name: 'are the first command of the sidecar\'s own lint:types task',
          fn: async () => {
            expect(SIDECAR_CHECK_WORDS,).toEqual(firstRunWordsOf({
              block: taskBlockLinesOf({
                task: 'lint:types',
                text: sidecarMiseToml,
              },),
            },),);
          },
        },),
      ],
    },),

    //endregion The words are the sidecar's own task's words

    //region The check action runs them, and no other action does

    describe({
      name: 'the check action\'s script',
      children: [
        it({
          name: 'runs the sidecar\'s compile, in the sidecar\'s own folder and after its fetch',
          fn: async () => {
            /**
             The script a machine runs for one check call.
             */
            const script = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
            },);
            for (const line of sidecarCheckLinesOf())
              expect(script,).toContain(line,);
            expect(sidecarCheckLinesOf()[0],).toBe(`cd '${RENTED_SIDECAR_DIR}'`,);
          },
        },),
        it({
          name: 'is the only action\'s script that names the sidecar',
          fn: async () => {
            /**
             The three actions that must not compile a second crate.
             */
            const others: readonly RentedAction[] = [
              'clippy',
              'test',
              'test-binary',
            ];
            for (const action of others) {
              /**
               The script a machine runs for that action.
               */
              const script = actionScriptOf({
                words: cargoWordsOf({ action, },),
                archivePath: '/mnt/shared/subject.tar.gz',
                action,
              },);
              expect(script,).not.toContain(RENTED_SIDECAR_DIR,);
            }
          },
        },),
      ],
    },),

    //endregion The check action runs them, and no other action does

    //region The machine is given the sidecar's sources

    describe({
      name: 'the rented machine\'s snapshot',
      children: [
        it({
          name: 'names the sidecar\'s manifest, lock, sources, targets, example and seeds',
          fn: async () => {
            expect(snapshotEntryNames({
              root: worktreeRoot,
              entries: sidecarEntries,
            },),).toEqual([
              'package/git-policy/cli.fuzz/Cargo.lock',
              'package/git-policy/cli.fuzz/Cargo.toml',
              'package/git-policy/cli.fuzz/examples',
              'package/git-policy/cli.fuzz/fuzz_targets',
              'package/git-policy/cli.fuzz/seed',
              'package/git-policy/cli.fuzz/src',
            ],);
            for (const name of snapshotEntryNames({
              root: worktreeRoot,
              entries: sidecarEntries,
            },)) {
              if (!existsSync(resolve(
                worktreeRoot,
                name,
              )))
                throw new Error(`the snapshot names ${name}, which this worktree does not hold`);
            }
          },
        },),
        it({
          name: 'is where a check call\'s entries come from',
          fn: async () => {
            /**
             The entries one call to this package pushes.
             */
            const entries = await rentedSnapshotEntries({ root: worktreeRoot, },);
            expect(snapshotEntryNames({
              root: worktreeRoot,
              entries,
            },),).toContain('package/git-policy/cli.fuzz/Cargo.toml',);
          },
        },),
      ],
    },),

    //endregion The machine is given the sidecar's sources

    //region The sidecar compiles this crate and not a copy of it

    describe({
      name: 'the sidecar\'s manifest',
      children: [
        it({
          name: 'links this crate by its own path',
          fn: async () => {
            expect(sidecarManifest,).toContain('monochromatic-git-policy-cli = { path = "../cli"',);
          },
        },),
      ],
    },),

    //endregion The sidecar compiles this crate and not a copy of it
  ],
},);
