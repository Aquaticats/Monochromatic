/**
 What the check action adds to a round's rented machine, held to the sidecar's own task and to the snapshot it needs.

 The claim is that a round which changes a trait or a record the fuzz sidecar implements sees the sidecar red before it
 reports. Three things make that true, and each is a case here:

 - the words the machine runs are the sidecar's own `lint.types` target's compile, read out of
   `package/git-policy/cli.fuzz/BUILD`, so the machine compiles what the sidecar's task compiles;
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
 The sidecar's own committed `BUILD` file, which holds the target its compile is copied from.
 */
const sidecarBuild = readFileSync(
  resolve(
    worktreeRoot,
    'package',
    sidecarCrate,
    'BUILD',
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
 The words one target of the sidecar's committed `BUILD` runs: its runnable and its arguments.

 @param text - the file's text

 @param target - the target's name

 @returns the words the target runs

 @throws Error when the file holds no such target or its args is not a list

 @example
 ```ts
 targetWordsOf({ text: sidecarBuild, target: '_lint.types_step_0' }); // ['cargo', 'check', …]
 ```
 */
function targetWordsOf({
  text,
  target,
}: {
  readonly text: string;
  readonly target: string;
},): readonly string[] {
  const lines = text.split('\n',);
  const at = lines.findIndex(function names(line: string,): boolean {
    return line.trim() === `name="${target}",`;
  });
  if (at === (-1))
    throw new Error(`${target} has no target in the file this case read`,);
  const close = lines.findIndex(function ends(line: string, index: number,): boolean {
    return (index > at) && (line === ')');
  });
  const block = lines.slice(at, close === (-1) ? lines.length : close);
  const runnableLine = block.find(function hasRunnable(line: string,): boolean {
    return line.trim().startsWith('runnable=');
  });
  if (runnableLine === undefined)
    throw new Error(`the ${target} target has no runnable`);
  const runnable = runnableLine.split('"')[1] ?? '';
  const program = runnable === '//:cargo' ? 'cargo' : runnable === '//:node' ? 'node' : runnable;
  const argsLine = block.find(function hasArgs(line: string,): boolean {
    return line.trim().startsWith('args=');
  });
  if (argsLine === undefined)
    throw new Error(`the ${target} target has no args`);
  const rawArgs = argsLine.slice(argsLine.indexOf('args=') + 'args='.length).trim();
  const argsText = rawArgs.endsWith(',') ? rawArgs.slice(0, -1) : rawArgs;
  const args: unknown = JSON.parse(argsText);
  if (!Array.isArray(args))
    throw new Error(`the ${target} target's args is not a list`);
  return [program, ...(args as string[])];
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
          name: 'are the words of the sidecar\'s own lint.types compile target',
          fn: async () => {
            expect(SIDECAR_CHECK_WORDS,).toEqual(targetWordsOf({
              text: sidecarBuild,
              target: '_lint.types_step_0',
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
