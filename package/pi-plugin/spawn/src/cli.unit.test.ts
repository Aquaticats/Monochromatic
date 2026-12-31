import { spawnSync, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DEFAULT_MAX_SPAWN_DEPTH,
  MAX_SPAWN_DEPTH_ENV,
  SPAWN_COUNTERS,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

import {
  SESSION_NOT_FOUND_WARNING,
  spawnsDir,
  writePidMapping,
} from '../dist/final/node/index.mjs';
import { tempDir, } from './test-support.ts';

/**
 Number of polling attempts used while waiting for detached fake terminal-exec output.
 */
const DETACHED_WRITE_ATTEMPTS = 50;

/**
 Milliseconds between detached fake terminal-exec output checks.
 */
const DETACHED_WRITE_DELAY_MS = 10;

/**
 Source CLI path used for fallback smoke coverage.
 */
const SOURCE_CLI_PATH = fileURLToPath(new URL(
  'cli.ts',
  import.meta.url,
),);

/**
 Command installed by pnpm after this package builds.
 */
const BUILT_CLI_PATH = fileURLToPath(new URL(
  '../dist/final/node/cli.mjs',
  import.meta.url,
),);

/**
 Directory name used for fake executables in CLI tests.
 */
const FAKE_BIN_DIRNAME = 'bin';

/**
 File name used for fake terminal-exec executable in CLI tests.
 */
const FAKE_TERMINAL_EXEC_NAME = 'terminal-exec';

/**
 Environment variable carrying fake terminal-exec launch record path.
 */
const FAKE_TERMINAL_RECORD_PATH_ENV = 'SPAWN_PI_FAKE_TERMINAL_RECORD_PATH';

/**
 Non-nullish sentinel written when fake terminal-exec receives no spawn identifier.
 */
const FAKE_TERMINAL_SPAWN_ID_ABSENT = '<absent>';

/**
 Executable permission bits for fake terminal-exec.
 */
const EXECUTABLE_PERMISSION = 0o755;

/**
 Captured fake terminal-exec launch record.
 */
type FakeTerminalRecord = {
  /**
   Arguments passed to terminal-exec.
   */
  readonly argv: readonly string[];
  /**
   Working directory observed by fake terminal-exec.
   */
  readonly cwd: string;
  /**
   Spawn identifier inherited by terminal-exec, or sentinel text in unlinked mode.
   */
  readonly spawnId: string;
  /** Counter the launched Pi inherits. */
  readonly piDepth: string;
  /** Counter inherited from an independent Claude chain. */
  readonly claudeDepth: string;
};

/**
 Writes fake terminal-exec executable that records its launch payload.
 
 @param binDir - directory receiving fake executable.
 
 @returns path to fake terminal-exec executable.
 
 @example
 ```typescript
 const fakeTerminal = writeFakeTerminalExec('/tmp/bin');
 ```
 */
function writeFakeTerminalExec(binDir: string,): string {
  mkdirSync(
    binDir,
    { recursive: true, },
  );

  /**
   Fake terminal-exec executable path.
   */
  const fakeTerminalPath = join(
    binDir,
    FAKE_TERMINAL_EXEC_NAME,
  );

  writeFileSync(
    fakeTerminalPath,
    [
      '#!/usr/bin/env node',
      "import { renameSync, writeFileSync } from 'node:fs';",
      // The reader takes the record as soon as it exists, so it gets its name only once it is whole.
      `const recordPath = process.env.${FAKE_TERMINAL_RECORD_PATH_ENV};`,
      "const unfinishedPath = recordPath + '.unfinished';",
      'writeFileSync(',
      '  unfinishedPath,',
      '  JSON.stringify({',
      '    argv: process.argv.slice(2),',
      '    cwd: process.cwd(),',
      `    piDepth: process.env.${SPAWN_COUNTERS.pi},`,
      `    claudeDepth: process.env.${SPAWN_COUNTERS.claude},`,
      `    spawnId: process.env.PI_SPAWN_ID ?? '${FAKE_TERMINAL_SPAWN_ID_ABSENT}',`,
      '  }),',
      ');',
      'renameSync(unfinishedPath, recordPath);',
      '',
    ].join('\n',),
  );
  chmodSync(
    fakeTerminalPath,
    EXECUTABLE_PERMISSION,
  );

  return fakeTerminalPath;
}

/**
 Waits for detached fake terminal-exec to write its launch record.
 
 @param recordPath - JSON record path expected from fake terminal-exec.
 
 @returns parsed launch record.
 
 @throws when fake terminal-exec does not write record before polling ends.
 
 @example
 ```typescript
 const record = await readDetachedRecord('/tmp/record.json');
 ```
 */
async function readDetachedRecord(recordPath: string,): Promise<FakeTerminalRecord> {
  for (let attempt = 0; attempt < DETACHED_WRITE_ATTEMPTS; attempt += 1) {
    if (existsSync(recordPath,)) {
      /**
       Raw JSON written by fake terminal-exec.
       */
      const raw = readFileSync(
        recordPath,
        'utf8',
      );
      /**
       Parsed fake terminal-exec launch record.
       */
      const record = JSON.parse(raw,) as FakeTerminalRecord;
      return record;
    }

    // oxlint-disable-next-line eslint/no-await-in-loop -- Sequential polling observes detached child state after each delay; parallel waits would not check the filesystem between attempts.
    await wait(DETACHED_WRITE_DELAY_MS,);
  }

  throw new Error('fake terminal-exec did not write launch record',);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'child launch and unlinked fallback',
      children: [
        it({
          name: 'retracts a linked record and prints no ID when terminal-exec is missing',
          fn: async () => {
            await using dir = await tempDir({ prefix: 'spawn-pi-launch-failure-', },);
            /**
             Supply an isolated Pi mapping, with no terminal command on PATH.
             */
            const env = {
              HOME: dir.path,
              PATH: '',
              PI_CODING_AGENT_DIR: dir.path,
            };
            await writePidMapping({
              env,
              pid: process.pid,
              mapping: {
                sessionId: 'caller',
                sessionFile: 'fixture.jsonl',
                cwd: dir.path,
                extensionPath: 'fixture-extension',
              },
            },);
            /**
             Use the built executable with real discovery and the failure from Node.
             */
            const result = spawnSync(process.execPath, [BUILT_CLI_PATH, 'launch fixture',], {
              env,
              cwd: dir.path,
              encoding: 'utf8',
            },);
            expect(result.status,).toBe(1,);
            expect(result.stdout,).toBe('',);
            expect(result.stderr,).toContain('could not start terminal-exec',);
            expect(result.stderr,).toContain('unclaimed spawn state file was removed',);
            expect(result.stderr,).not.toContain('Unhandled',);
            expect(
              await readdir(spawnsDir(env,),),
            ).toEqual([],);
          },
        },),
        it({
          name: 'refuses an exhausted Pi chain before trying an unlinked terminal',
          fn: async () => {
            await using dir = await tempDir({ prefix: 'spawn-pi-depth-limit-', },);
            /**
             Refusing at the limit must precede discovery and all state writes.
             */
            const env = {
              HOME: dir.path,
              PATH: '',
              PI_CODING_AGENT_DIR: dir.path,
              [SPAWN_COUNTERS.pi]: String(DEFAULT_MAX_SPAWN_DEPTH,),
            };
            /**
             A missing launcher would produce a different diagnostic if the guard were late.
             */
            const result = spawnSync(process.execPath, [BUILT_CLI_PATH, 'nested fixture',], {
              env,
              cwd: dir.path,
              encoding: 'utf8',
            },);
            expect(result.status,).toBe(1,);
            expect(result.stdout,).toBe('',);
            expect(result.stderr,).toContain(MAX_SPAWN_DEPTH_ENV,);
            expect(result.stderr,).not.toContain(SESSION_NOT_FOUND_WARNING,);
            expect(result.stderr,).not.toContain('terminal-exec',);
            expect(
              existsSync(spawnsDir(env,),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'warns and launches child Pi without result forwarding when no parent mapping exists',
          fn: async function testUnlinkedFallback() {
            await using dir = await tempDir({ prefix: 'spawn-pi-cli-fallback-', },);

            /**
             Fake executable directory prepended to PATH.
             */
            const fakeBinDir = join(
              dir.path,
              FAKE_BIN_DIRNAME,
            );
            /**
             Captured fake terminal-exec launch record path.
             */
            const recordPath = join(
              dir.path,
              'terminal-record.json',
            );

            writeFakeTerminalExec(fakeBinDir,);

            /**
             Source CLI result when no PID mapping directory exists.
             */
            const result = spawnSync(
              'node',
              [
                SOURCE_CLI_PATH,
                '--cwd',
                dir.path,
                '--extra-arguments',
                '--thinking high',
                'fallback prompt',
              ],
              {
                encoding: 'utf8',
                env: {
                  ...process.env,
                  PATH: `${fakeBinDir}:${process.env.PATH ?? ''}`,
                  PI_CODING_AGENT_DIR: dir.path,
                  PI_SPAWN_ID: 'an-unrelated-ancestor',
                  [SPAWN_COUNTERS.pi]: '0',
                  [SPAWN_COUNTERS.claude]: String(DEFAULT_MAX_SPAWN_DEPTH,),
                  [MAX_SPAWN_DEPTH_ENV]: String(DEFAULT_MAX_SPAWN_DEPTH,),
                  [FAKE_TERMINAL_RECORD_PATH_ENV]: recordPath,
                },
              },
            );

            expect(result.status,).toBe(0,);
            expect(result.stderr,).toContain(SESSION_NOT_FOUND_WARNING,);
            expect(result.stdout.trim(),).toBe('{"resultForwarding":false}',);

            /**
             Launch record written by detached fake terminal-exec.
             */
            const record = await readDetachedRecord(recordPath,);

            expect(record.cwd,).toBe(dir.path,);
            expect(record.piDepth,).toBe('1',);
            expect(record.claudeDepth,).toBe(String(DEFAULT_MAX_SPAWN_DEPTH,),);
            expect(record.spawnId,).toBe(FAKE_TERMINAL_SPAWN_ID_ABSENT,);
            expect(record.argv,).toEqual([
              '--title=spawn-pi unlinked',
              '--',
              'pi',
              '--thinking',
              'high',
              'fallback prompt',
            ],);
          },
        },),
      ],
    },),
  ],
},);
