/**
 The package links of a landing's checks worktree: a wrapper report that queues only Cargo's build-state filling while pnpm
 relinked the worktree itself lets the checks run, and a relink line whose record id cannot be read is still refused.

 The report lines are built from the installed wrapper's producer sources, cited beside each constant, and match what
 `monochromatic-git-policy-cli` 0.6.1-alpha.119 printed for a detached worktree add in a throwaway repository whose pnpm relinked
 inline while Cargo's prewarm stayed queued.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  ensurePackageLinksOfChecksWorktree,
  type GitRunner,
  type RunCommand,
} from '../dist/final/node/index.mjs';

/**
 A throwaway checks worktree holding a lockfile and a `node_modules` folder.

 @returns the worktree folder and its disposer

 @example
 ```ts
 await using worktree = await makeChecksWorktree();
 ```
 */
async function makeChecksWorktree(): Promise<{
  readonly folder: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder of this test's own.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'pi-checks-worktree-',
  ),);
  await mkdir(join(
    folder,
    'node_modules',
  ),);
  await writeFile(
    join(
      folder,
      'pnpm-lock.yaml',
    ),
    'lockfileVersion: \'9.0\'\n',
  );
  return {
    folder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Builds the report line the installed wrapper prints when its add relinked pnpm itself and queued Cargo's filling instead.

 The wording is copied from the producer's source: the queued render line in
 `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_report.rs`, pnpm's
 inline success `pnpm relinked node_modules` in `package_repair_pnpm.rs`, and Cargo's queued detail in
 `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_cargo_hand_over.rs`.
 It matched a real 0.6.1-alpha.119 worktree add capture.

 @param worktree - the checks worktree the line names
 @param queueFolder - the wrapper's work queue folder the line names

 @returns the report line, including the Cargo warning that names no relink record

 @example
 ```ts
 const output = wrapperRelinkedInlineThenQueuedCargo({ worktree: '/w', queueFolder: '/repo/.git/monochromatic-git-policy-cli/work', });
 ```
 */
function wrapperRelinkedInlineThenQueuedCargo({
  worktree,
  queueFolder,
}: {
  readonly worktree: string;
  readonly queueFolder: string;
}): string {
  return `monochromatic-git-policy-cli: the package-manager state of ${worktree} has work queued: pnpm relinked node_modules in 0.0 s; Cargo kept dependency builds and wrote the record that fills 1 build directory, and the cleaning of the 1 build state the copy carried, moved aside before this command answered so that no build trusts it, which it could not hand to the commit service (The commit service could not be set up, so this commit was not made: the commit service of this worktree was started and sent no greeting within 10 seconds, so this command was not served.); the worktree's first build compiles what it needs itself, and the record waits in \`${queueFolder}/{pending,claimed,done,failed}\` and the service's journal until a service runs for this repository, queued in 0.0 s.\n`;
}

/**
 A Git runner that fails the test if asked: a line that already settled the links needs no queue lookup.

 @returns a Git runner that answers nothing and fails when called

 @example
 ```ts
 await ensurePackageLinksOfChecksWorktree({ ..., git: gitNeverAsked(), });
 ```
 */
function gitNeverAsked(): GitRunner {
  return async function refused() {
    throw new Error('the checks worktree links were already settled without a queue lookup',);
  };
}

/**
 A command runner that counts the commands it is asked to run.

 @returns the runner and how many calls it received

 @example
 ```ts
 const run = countingRun();
 ```
 */
function countingRun(): {
  readonly run: RunCommand;
  readonly calls: () => number;
} {
  /**
   The counted calls kept in one object so no function-root `let` is needed.
   */
  const counted = { calls: 0, };
  return {
    run: async function runCounted() {
      counted.calls += 1;
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    },
    calls: function count() {
      return counted.calls;
    },
  };
}

/**
 A Git runner whose `rev-parse` names the common Git directory the test prepared.

 @param common - the common Git directory it answers

 @returns a Git runner answering every question with that directory
 */
function gitAnsweringCommonDirectory(common: string,): GitRunner {
  return async function answered() {
    return {
      status: 0,
      stdout: `${common}\n`,
      stderr: '',
    };
  };
}

/**
 A command runner that records each command and answers with the configured status and output.

 @param request - the status and streams to answer with

 @returns the runner and its recorded calls
 */
function recordingRun({
  status = 0,
  stdout = '',
  stderr = '',
}: {
  readonly status?: number;
  readonly stdout?: string;
  readonly stderr?: string;
} = {},): {
  readonly run: RunCommand;
  readonly calls: () => readonly string[];
} {
  /**
   The recorded calls kept in one object so no function-root `let` is needed.
   */
  const recorded = { calls: [] as string[], };
  return {
    run: async function runRecorded(request,) {
      recorded.calls.push(`${request.command} ${request.words.join(' ')}`,);
      return {
        status,
        stdout,
        stderr,
      };
    },
    calls: function count() {
      return recorded.calls;
    },
  };
}

/**
 Writes one failed relink record under the queue's failed folder.

 @param request - the common Git directory, the record id and the failed record's text
 */
async function writeFailedRelinkRecord({
  common,
  id,
  text,
}: {
  readonly common: string;
  readonly id: string;
  readonly text: string;
},): Promise<void> {
  /**
   The queue's failed folder.
   */
  const failed = join(common, 'monochromatic-git-policy-cli', 'work', 'failed',);
  await mkdir(failed, { recursive: true, },);
  await writeFile(join(failed, id,), text,);
}

/**
 The wrapper's worktree-add line that names one queued relink record.

 @param worktree - the checks worktree the line names
 @param common - the common Git directory holding the queue
 @param id - the relink record id

 @returns the line
 */
function wrapperQueuedRelinkLine({
  worktree,
  common,
  id,
}: {
  readonly worktree: string;
  readonly common: string;
  readonly id: string;
},): string {
  return `monochromatic-git-policy-cli: the package-manager state of ${worktree} has work queued: pnpm will try to relink the copied node_modules here, because the commit service runs it after this command returns; its record ${id} shows its progress in the queue's states, \`${join(common, 'monochromatic-git-policy-cli', 'work')}/{pending,claimed,done,failed}\`, and the service's journal, queued in 0.0 s.\n`;
}

await describe({
  name: '',
  children: [
    describe({
      name: ensurePackageLinksOfChecksWorktree.name,
      children: [
        it({
          name: 'lets the checks run when wrapper 0.6.1-alpha.119 relinked pnpm itself and queued only Cargo, with has work queued but no relink record id',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             The wrapper's queue folder the line names.
             */
            const queueFolder = join(
              worktree.folder,
              '.git',
              'monochromatic-git-policy-cli',
              'work',
            );
            /**
             What the command runner was asked to do.
             */
            const commands = countingRun();
            await ensurePackageLinksOfChecksWorktree({
              worktree: worktree.folder,
              addedOutput: wrapperRelinkedInlineThenQueuedCargo({
                worktree: worktree.folder,
                queueFolder,
              },),
              checkoutFolder: worktree.folder,
              git: gitNeverAsked(),
              run: commands.run,
              timeoutMilliseconds: 60_000,
            },);
            expect(commands.calls(),).toBe(0,);
          },
        },),
        it({
          name: 'refuses a relink line that promises the commit service runs it when no record id can be read',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             A wrapper line whose pnpm detail promises a queued relink but carries no record id.
             */
            const output = `monochromatic-git-policy-cli: the package-manager state of ${worktree.folder} has work queued: pnpm will try to relink the copied node_modules here, because the commit service runs it after this command returns; its progress shows in the queue's states, \`${join(worktree.folder, '.git', 'monochromatic-git-policy-cli', 'work')}/{pending,claimed,done,failed}\`, and the service's journal, queued in 0.0 s.\n`;
            /**
             What the check threw.
             */
            let caught: unknown;
            try {
              await ensurePackageLinksOfChecksWorktree({
                worktree: worktree.folder,
                addedOutput: output,
                checkoutFolder: worktree.folder,
                git: gitNeverAsked(),
                run: countingRun().run,
                timeoutMilliseconds: 60_000,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('the worktree add queued package relinking, but no relink record id could be read from its output',);
          },
        },),
        it({
          name: 'waits for the relink record the wrapper handed to the commit service',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             The repository's common Git directory and its queue.
             */
            const common = join(
              worktree.folder,
              '.git',
            );
            /**
             One record id, as the wrapper names and files it.
             */
            const recordId = `relink-${'a'.repeat(40,)}`;
            await mkdir(join(
              common,
              'monochromatic-git-policy-cli',
              'work',
              'done',
            ), {
              recursive: true,
            },);
            await writeFile(
              join(
                common,
                'monochromatic-git-policy-cli',
                'work',
                'done',
                recordId,
              ),
              '{}\n',
            );
            /**
             What the command runner was asked to do.
             */
            const commands = countingRun();
            await ensurePackageLinksOfChecksWorktree({
              worktree: worktree.folder,
              addedOutput: `monochromatic-git-policy-cli: the package-manager state of ${worktree.folder} has work queued: pnpm will try to relink the copied node_modules here, because the commit service runs it after this command returns; its record ${recordId} shows its progress in the queue's states, \`${join(common, 'monochromatic-git-policy-cli', 'work')}/{pending,claimed,done,failed}\`, and the service's journal, queued in 0.0 s.\n`,
              checkoutFolder: worktree.folder,
              git: gitAnsweringCommonDirectory(common,),
              run: commands.run,
              timeoutMilliseconds: 60_000,
            },);
            expect(commands.calls(),).toBe(0,);
          },
        },),
        it({
          name: 'runs one online pnpm install in the checks worktree when the relink record failed for missing offline metadata',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             The repository's common Git directory and its queue.
             */
            const common = join(worktree.folder, '.git',);
            /**
             One record id, as the wrapper names and files it.
             */
            const recordId = `relink-${'b'.repeat(40)}`;
            await writeFailedRelinkRecord({
              common,
              id: recordId,
              text: `${JSON.stringify({
                kind: 'relink',
                lastFailure: 'ERR_PNPM_META_FETCH_FAIL: ERR_PNPM_NO_OFFLINE_META: Failed to resolve @napi-rs/tar-freebsd-x64 in package mirror',
              })}\n`,
            },);
            /**
             What the command runner was asked to do.
             */
            const commands = recordingRun();
            await ensurePackageLinksOfChecksWorktree({
              worktree: worktree.folder,
              addedOutput: wrapperQueuedRelinkLine({
                worktree: worktree.folder,
                common,
                id: recordId,
              },),
              checkoutFolder: worktree.folder,
              git: gitAnsweringCommonDirectory(common,),
              run: commands.run,
              timeoutMilliseconds: 60_000,
            },);
            expect(commands.calls(),).toEqual(['pnpm install --frozen-lockfile',],);
          },
        },),
        it({
          name: 'refuses a failed relink record for another cause without running pnpm',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             The repository's common Git directory and its queue.
             */
            const common = join(worktree.folder, '.git',);
            /**
             One record id, as the wrapper names and files it.
             */
            const recordId = `relink-${'c'.repeat(40)}`;
            await writeFailedRelinkRecord({
              common,
              id: recordId,
              text: `${JSON.stringify({ kind: 'relink', lastFailure: 'pnpm: exit status 1', })}\n`,
            },);
            /**
             What the command runner was asked to do.
             */
            const commands = recordingRun();
            /**
             What the check threw.
             */
            let caught: unknown;
            try {
              await ensurePackageLinksOfChecksWorktree({
                worktree: worktree.folder,
                addedOutput: wrapperQueuedRelinkLine({
                  worktree: worktree.folder,
                  common,
                  id: recordId,
                },),
                checkoutFolder: worktree.folder,
                git: gitAnsweringCommonDirectory(common,),
                run: commands.run,
                timeoutMilliseconds: 60_000,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('settled the checks worktree\'s relink record',);
            expect(commands.calls(),).toEqual([],);
          },
        },),
        it({
          name: 'names the failed online install when the checks still cannot run',
          fn: async () => {
            await using worktree = await makeChecksWorktree();
            /**
             The repository's common Git directory and its queue.
             */
            const common = join(worktree.folder, '.git',);
            /**
             One record id, as the wrapper names and files it.
             */
            const recordId = `relink-${'d'.repeat(40)}`;
            await writeFailedRelinkRecord({
              common,
              id: recordId,
              text: `${JSON.stringify({
                kind: 'relink',
                lastFailure: 'ERR_PNPM_META_FETCH_FAIL: ERR_PNPM_NO_OFFLINE_META: Failed to resolve a package in package mirror',
              })}\n`,
            },);
            /**
             What the command runner answered.
             */
            const commands = recordingRun({
              status: 1,
              stderr: 'the online install refused\n',
            },);
            /**
             What the check threw.
             */
            let caught: unknown;
            try {
              await ensurePackageLinksOfChecksWorktree({
                worktree: worktree.folder,
                addedOutput: wrapperQueuedRelinkLine({
                  worktree: worktree.folder,
                  common,
                  id: recordId,
                },),
                checkoutFolder: worktree.folder,
                git: gitAnsweringCommonDirectory(common,),
                run: commands.run,
                timeoutMilliseconds: 60_000,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('pnpm install --frozen-lockfile could not relink the checks worktree',);
            expect((caught as Error).message,).toContain('the online install refused',);
            expect(commands.calls(),).toEqual(['pnpm install --frozen-lockfile',],);
          },
        },),
      ],
    },),
  ],
},);
