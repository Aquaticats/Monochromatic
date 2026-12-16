/**
 What a rented gate call asks the real Git before it pushes: the checkout's tracked paths, and its refusal when the
 folder it is pointed at is no checkout.

 The call makes one archive of the worktree's tracked files and pushes it to the machine
 (`bin/native-rented-gate-snapshot.ts`). That step is the only one of the call that reads this workstation's own Git
 state, and it is the step that failed the gate after `0.6.1-alpha.64` in five cases: those cases drive the whole call
 from a tree a machine unpacked, which holds every tracked file and is no checkout, so `git ls-files --cached` answered
 `fatal: not a git repository` and the call refused before it printed anything
 (`doc/the-stand-in-programs-the-tests-write-2026-12-07.md`, "The five cases that needed a checkout").

 What:
  Two cases read the step where the answer is a real Git's, so no stand-in answers any of it: a fixture checkout's index
  names its one tracked file and not the file beside it, and a folder that is no checkout is refused with the words Git
  answered.

 Why:
  The five cases that drive the whole call no longer ask the real Git for this answer, because their own tree is no
  checkout on a machine, so a stand-in `git` names a path instead (`bin/stand-in-mvm-gate-call-for-tests.ts`). Without
  these cases nothing would read the real question any more, and a step that stopped naming the worktree's files would
  pass every control of this package.

 Why the refusal is a case of its own:
  it is the state a rented machine's tree is in, and the case pins the error class as well as the words, so a refusal
  that stopped naming Git's own message would be red here rather than in a gate's log.

 No machine, no provider and no container is reached: the fixture checkout is this case's own folder under the account's
 scratch, and Git runs there with no session place of this account (`bin/fixture-git-environment-for-tests.ts`).

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { fixtureGit } from './install-fixture-checkout-reads-for-tests.ts';
import { NativeGateError } from './native-gate-error.ts';
import { trackedNamesOf } from './native-rented-gate-snapshot.ts';

/**
 Scratch parent of every fixture of this file, which is never a checkout itself: a folder inside this repository would
 let Git find this repository above it, and the refusal case would read a checkout instead.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Milliseconds one case of this file is given, which is more than the two Git commands it runs cost.
 */
const caseBoundMilliseconds = 120_000;

/**
 One folder of this file's own, made under {@link scratchParent} and named for the case that reads it.

 @param name - what the folder holds, which names it for a person who finds it

 @returns the folder's path, removed when the case's scope ends

 @example
 ```ts
 await using folder = await folderOf({ name: 'tracked-paths' });
 ```
 */
async function folderOf({ name }: { readonly name: string; }): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder, whose name carries the case's own word so a person who finds it knows what it held.
   */
  const folder = await mkdtempDisposable(join(
    scratchParent,
    `${name}-`,
  ),);
  return {
    path: folder.path,
    async [Symbol.asyncDispose](): Promise<void> {
      await folder[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: trackedNamesOf.name,
      children: [
        it({
          name: 'names every path the checkout tracks, and nothing of a file none of them holds',
          fn: async () => {
            await using folder = await folderOf({ name: 'tracked-paths', },);
            await fixtureGit({
              directory: folder.path,
              args: [
                'init',
                '--quiet',
                '--initial-branch=main',
                '.',
              ],
            },);
            await writeFile(
              join(
                folder.path,
                'tracked.txt',
              ),
              'tracked\n',
            );
            await writeFile(
              join(
                folder.path,
                'untracked.txt',
              ),
              'untracked\n',
            );
            await fixtureGit({
              directory: folder.path,
              args: [
                'add',
                'tracked.txt',
              ],
            },);
            expect(await trackedNamesOf({ root: folder.path, },)).toEqual(['tracked.txt',],);
          },
          timeout: caseBoundMilliseconds,
        },),
        it({
          name: 'refuses, with the words Git answered, when the folder it is pointed at is no checkout',
          fn: async () => {
            await using folder = await folderOf({ name: 'no-checkout', },);
            await writeFile(
              join(
                folder.path,
                'a-file.txt',
              ),
              'a file\n',
            );
            /**
             What the step threw, which a case reads after catching it.
             */
            let caught: unknown;
            try {
              await trackedNamesOf({ root: folder.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(NativeGateError,);
            // Git's own words for a folder no repository reaches, which is the state a rented machine's tree is in: a
            // capture of `git -C <a folder under ~/temp/agent> ls-files --cached` on 2026-12-07 answered status 128 and
            // `fatal: not a git repository (or any parent up to mount point /)`.
            expect(String(caught,),).toContain('not a git repository',);
          },
          timeout: caseBoundMilliseconds,
        },),
      ],
    },),
  ],
},);
