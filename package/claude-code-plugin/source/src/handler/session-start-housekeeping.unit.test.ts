import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  access,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { dirname,join } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type {
  SessionStartInput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  NO_STDOUT,
} from '../runtime/handler-runtime.ts';
import {
  DAILY_UPDATE_STATUS_ENTRY,
  readDailyUpdateNotice,
} from './session-start-daily-update-notice.ts';
import {
  cleanRootSentinelArtifacts,
  LEGACY_SANDBOX_ROOT,
  NO_USER_IDENTIFIER,
  performHousekeeping,
  ROOT_SENTINEL_ARTIFACTS,
  SANDBOX_ROOT_TEMPLATE,
  sandboxRootDir,
  sandboxRootPaths,
  sessionStartHousekeepingWriter,
} from './session-start-housekeeping.ts';

/**
 Temporary workspace handle that removes itself at the end of an `await using`
 scope.
 */
type TempWorkspace = {
  /** Absolute path to the temporary workspace root. */
  readonly path: string;
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates an isolated temporary workspace for a housekeeping test.
 
 @returns disposable temporary workspace handle
 */
async function makeWorkspace(): Promise<TempWorkspace> {
  const path = await mkdtemp(join(scratchRoot(), 'session-start-housekeeping-',),);

  return {
    path,
    [Symbol.asyncDispose]: async function cleanup() {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Returns whether a path currently exists.
 
 @param path - absolute path to check
 
 @returns true when `access` succeeds, false when it fails
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: cleanRootSentinelArtifacts.name,
      children: [
        it({
          name: 'removes root zero-byte sentinel files, including read-only files',
          fn: async () => {
            await using workspace = await makeWorkspace();
            await Promise.all(
              ROOT_SENTINEL_ARTIFACTS.map(
                function writeSentinel(artifact,): Promise<void> {
                  return writeFile(
                    join(workspace.path, artifact,),
                    '',
                    { mode: 0o444, },
                  );
                },
              ),
            );
            await writeFile(join(workspace.path, 'ordinary-file',), '',);

            await cleanRootSentinelArtifacts(workspace.path,);

            const sentinelExists = await Promise.all(
              ROOT_SENTINEL_ARTIFACTS.map(
                function checkSentinel(artifact,): Promise<boolean> {
                  return pathExists(join(workspace.path, artifact,),);
                },
              ),
            );
            expect(sentinelExists,).toEqual(
              ROOT_SENTINEL_ARTIFACTS.map(function expectedMissing() {
                return false;
              },),
            );
            expect(
              await pathExists(join(workspace.path, 'ordinary-file',),),
            ).toBe(
              true,
            );
          },
        },),
        it({
          name: 'keeps non-empty root files with sentinel names',
          fn: async () => {
            await using workspace = await makeWorkspace();
            const headPath = join(workspace.path, 'HEAD',);
            await writeFile(headPath, 'ref: refs/heads/main\n',);

            await cleanRootSentinelArtifacts(workspace.path,);

            expect(await readFile(headPath, 'utf8',),).toBe('ref: refs/heads/main\n',);
          },
        },),
        it({
          name: 'keeps directories and symlinks with sentinel names',
          skip: process.platform === 'win32'
            ? 'Windows symlink permissions differ from the supported hook environment'
            : false,
          fn: async () => {
            await using workspace = await makeWorkspace();
            const targetPath = join(workspace.path, 'target',);
            const symlinkPath = join(workspace.path, 'config',);
            await mkdir(join(workspace.path, 'HEAD',),);
            await writeFile(targetPath, '',);
            await symlink(targetPath, symlinkPath,);

            await cleanRootSentinelArtifacts(workspace.path,);

            expect((await lstat(join(workspace.path, 'HEAD',),)).isDirectory(),).toBe(
              true,
            );
            expect((await lstat(symlinkPath,)).isSymbolicLink(),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: sandboxRootDir.name,
      children: [
        it({
          name: 'names the per-user sandbox root with the given uid',
          fn: async () => {
            /**
             UID unlike this host's, so a hardcoded value cannot pass by accident.
             */
            const uid = 4_321;
            expect(sandboxRootDir(uid,),)
              .toBe(`/tmp/${SANDBOX_ROOT_TEMPLATE}${String(uid,)}`,);
          },
        },),
        it({
          name: 'suffixes the directory with the uid rather than a fixed number',
          fn: async () => {
            expect(sandboxRootDir(1_000,),)
              .not
              .toBe(sandboxRootDir(1_001,),);
          },
        },),
      ],
    },),

    describe({
      name: sandboxRootPaths.name,
      children: [
        it({
          name: 'lists the legacy root and the per-user root under the given parent',
          fn: async () => {
            /**
             Fixed UID for the derivation.
             */
            const uid = 4_321;
            expect(sandboxRootPaths({
              sandboxParentDirectory: '/scratch',
              uid,
            },),)
              .toEqual([
                `/scratch/${LEGACY_SANDBOX_ROOT}`,
                `/scratch/${SANDBOX_ROOT_TEMPLATE}${String(uid,)}`,
              ],);
          },
        },),
        it({
          name: 'lists only the legacy root when the runtime exposes no uid',
          fn: async () => {
            expect(sandboxRootPaths({
              sandboxParentDirectory: '/scratch',
              uid: NO_USER_IDENTIFIER,
            },),)
              .toEqual([`/scratch/${LEGACY_SANDBOX_ROOT}`,],);
          },
        },),
      ],
    },),

    describe({
      name: performHousekeeping.name,
      children: [
        it({
          name: 'creates the sandbox root named after the injected uid',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             UID the hook must serve, unlike the one a hardcoded name assumed.
             */
            const uid = 4_321;
            /**
             Disposable stand-in for `/tmp`.
             */
            const sandboxParent = join(workspace.path, 'sandbox-parent',);

            await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-sandbox-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              },
              sandboxParentDirectory: sandboxParent,
              uid,
            },);

            /**
             Per-user root the hook must have created for that UID.
             */
            const userSandboxRoot = join(
              sandboxParent,
              `${SANDBOX_ROOT_TEMPLATE}${String(uid,)}`,
            );
            /**
             Legacy root the hook always creates.
             */
            const legacySandboxRoot = join(
              sandboxParent,
              LEGACY_SANDBOX_ROOT,
            );
            expect(await pathExists(userSandboxRoot,),)
              .toBe(true,);
            expect(await pathExists(legacySandboxRoot,),)
              .toBe(true,);
          },
        },),
        it({
          name: 'creates no per-user root when the runtime exposes no uid',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             Disposable stand-in for `/tmp`.
             */
            const sandboxParent = join(workspace.path, 'sandbox-parent-no-uid',);

            await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-no-uid-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              },
              sandboxParentDirectory: sandboxParent,
              uid: NO_USER_IDENTIFIER,
            },);

            /**
             Directories the hook created under the disposable parent.
             */
            const created = await readdir(sandboxParent,);
            expect(created,)
              .toEqual([LEGACY_SANDBOX_ROOT,],);
          },
        },),
        it({
          name: 'hands the session the daily update sentence the reader gave',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             A sentence standing in for the daily update's own, which the daily update package tests produce.
             */
            const sentence = 'The daily update timer is off: this sentence is a stand-in.';
            /**
             What the handler says for a broken daily update.
             */
            const output = await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-notice-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              },
              sandboxParentDirectory: join(workspace.path, 'sandbox-parent-notice',),
              uid: NO_USER_IDENTIFIER,
              readNotice: async function readNotice() {
                return sentence;
              },
            },);
            expect(output.notice,)
              .toBe(sentence,);
          },
        },),
        it({
          name: 'hands the session the one warning line the local generated files reader gave',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             A line standing in for the one a failed file-enforcer write gives.
             */
            const line = 'Local generated files in this checkout may be older than their sources: this line is a stand-in.';
            /**
             What the handler says when the local files could not be brought up to date.
             */
            const output = await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-local-files-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              },
              sandboxParentDirectory: join(workspace.path, 'sandbox-parent-local-files',),
              uid: NO_USER_IDENTIFIER,
              readNotice: async function readNothing() {
                return '';
              },
              refreshLocalFiles: async function answerWithLine() {
                return line;
              },
            },);
            expect(output.warning,)
              .toBe(line,);
            expect(output.notice,)
              .toBe('',);
          },
        },),
        it({
          name: 'says nothing when the daily update is healthy',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             What the handler says for a healthy daily update.
             */
            const output = await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-quiet-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              },
              sandboxParentDirectory: join(workspace.path, 'sandbox-parent-quiet',),
              uid: NO_USER_IDENTIFIER,
              readNotice: async function readNothing() {
                return '';
              },
            },);
            expect(output.notice,)
              .toBe('',);
            expect(sessionStartHousekeepingWriter(output,),)
              .toBe(NO_STDOUT,);
          },
        },),
        it({
          name: 'runs root sentinel cleanup during session start housekeeping',
          fn: async () => {
            await using workspace = await makeWorkspace();
            const headPath = join(workspace.path, 'HEAD',);
            await writeFile(headPath, '',);

            await performHousekeeping({
              event: {
                session_id: 'session-start-housekeeping-test',
                transcript_path: join(workspace.path, 'transcript.jsonl',),
                cwd: workspace.path,
                permission_mode: 'default',
                hook_event_name: 'SessionStart',
                source: 'startup',
                model: 'test-model',
              } satisfies SessionStartInput,
              sandboxParentDirectory: join(workspace.path, 'sandbox-parent-cleanup',),
              uid: NO_USER_IDENTIFIER,
              readNotice: async function readNothing() {
                return '';
              },
            },);

            expect(await pathExists(headPath,),).toBe(false,);
          },
        },),
      ],
    },),

    //region The one sentence a session reads

    describe({
      name: sessionStartHousekeepingWriter.name,
      children: [
        it({
          name: 'serializes a sentence as the hook response a session reads',
          fn: async () => {
            /**
             A sentence standing in for the daily update's own.
             */
            const sentence = 'The daily update is not landing: this sentence is a stand-in.';
            /**
             The bytes the hook writes for it, which the host parses strictly.
             */
            const written = sessionStartHousekeepingWriter({ notice: sentence, warning: '', },);
            expect(written,)
              .not.toBe(NO_STDOUT,);
            /**
             The parsed response, as Claude Code reads it.
             */
            const response = JSON.parse(String(written,),) as {
              readonly hookSpecificOutput: {
                readonly hookEventName: string;
                readonly additionalContext: string;
              };
            };
            expect(response.hookSpecificOutput.hookEventName,)
              .toBe('SessionStart',);
            expect(response.hookSpecificOutput.additionalContext,)
              .toBe(sentence,);
          },
        },),
        it({
          name: 'serializes the local generated files warning as the system message the person reads',
          fn: async () => {
            /**
             A line standing in for the one a failed file-enforcer write gives.
             */
            const line = 'Local generated files in this checkout may be older than their sources: this line is a stand-in.';
            /**
             The bytes the hook writes for a warning with no daily update sentence.
             */
            const written = sessionStartHousekeepingWriter({ notice: '', warning: line, },);
            expect(written,)
              .not.toBe(NO_STDOUT,);
            /**
             The parsed response, as Claude Code reads it.
             */
            const response = JSON.parse(String(written,),) as {
              readonly systemMessage?: string;
              readonly hookSpecificOutput?: unknown;
            };
            expect(response.systemMessage,)
              .toBe(line,);
            expect(response.hookSpecificOutput,)
              .toBeUndefined();
          },
        },),
        it({
          name: 'keeps the daily update sentence in context beside the warning the person reads',
          fn: async () => {
            /**
             A sentence standing in for the daily update's own.
             */
            const sentence = 'The daily update timer is off: this sentence is a stand-in.';
            /**
             A line standing in for the one a failed file-enforcer write gives.
             */
            const line = 'Local generated files in this checkout may be older than their sources: this line is a stand-in.';
            /**
             The bytes the hook writes when both are there.
             */
            const written = sessionStartHousekeepingWriter({ notice: sentence, warning: line, },);
            /**
             The parsed response, as Claude Code reads it.
             */
            const response = JSON.parse(String(written,),) as {
              readonly systemMessage?: string;
              readonly hookSpecificOutput?: {
                readonly hookEventName?: string;
                readonly additionalContext?: string;
              };
            };
            expect(response.systemMessage,)
              .toBe(line,);
            expect(response.hookSpecificOutput?.hookEventName,)
              .toBe('SessionStart',);
            expect(response.hookSpecificOutput?.additionalContext,)
              .toBe(sentence,);
          },
        },),
        it({
          name: 'writes no bytes at all when there is nothing to say',
          fn: async () => {
            expect(sessionStartHousekeepingWriter({ notice: '', warning: '', },),)
              .toBe(NO_STDOUT,);
          },
        },),
      ],
    },),

    describe({
      name: readDailyUpdateNotice.name,
      children: [
        it({
          name: 'runs the workspace entry with the workspace as its repository, and relays what it printed',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The status entry's path inside this workspace, created empty: the reader only checks that it is there.
             */
            const entry = join(
              workspace.path,
              DAILY_UPDATE_STATUS_ENTRY,
            );
            await mkdir(dirname(entry,), { recursive: true, },);
            await writeFile(entry, '',);
            /**
             The invocations the reader made.
             */
            const invocations: string[] = [];
            /**
             What the reader said.
             */
            const notice = await readDailyUpdateNotice({
              start: workspace.path,
              run: async function runEntry({ entry: entryPath, workspace: workspaceRoot, },) {
                invocations.push(`${entryPath} --repository ${workspaceRoot}`,);
                return {
                  ok: true,
                  stdout: 'The daily update timer is off: this sentence is a stand-in.\n',
                };
              },
            },);
            expect(notice,)
              .toBe('The daily update timer is off: this sentence is a stand-in.',);
            expect(invocations,)
              .toEqual([`${entry} --repository ${workspace.path}`,],);
          },
        },),
        it({
          name: 'says nothing in a workspace that holds no status entry',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             Whether the runner was asked anything, which it must not be.
             */
            const asked: string[] = [];
            /**
             What the reader said about a workspace of another repository.
             */
            const notice = await readDailyUpdateNotice({
              start: workspace.path,
              run: async function runEntry({ entry, },) {
                asked.push(entry,);
                return {
                  ok: true,
                  stdout: 'this sentence must not reach the session',
                };
              },
            },);
            expect(notice,)
              .toBe('',);
            expect(asked,)
              .toEqual([],);
          },
        },),
        it({
          name: 'names what it could not read, and calls no fault, when the entry fails',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The status entry's path inside this workspace, created empty.
             */
            const entry = join(
              workspace.path,
              DAILY_UPDATE_STATUS_ENTRY,
            );
            await mkdir(dirname(entry,), { recursive: true, },);
            await writeFile(entry, '',);
            /**
             What the reader said about a run that failed.
             */
            const notice = await readDailyUpdateNotice({
              start: workspace.path,
              run: async function runEntry() {
                return {
                  ok: false,
                  stderr: 'Error: Unknown file extension ".ts"\n    at ModuleJob.run',
                };
              },
            },);
            expect(notice,)
              .toContain("could not be read",);
            expect(notice,)
              .toContain('Unknown file extension',);
            expect(notice,)
              .not.toContain('ModuleJob.run',);
            expect(notice,)
              .toContain('not counted as a fault',);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
