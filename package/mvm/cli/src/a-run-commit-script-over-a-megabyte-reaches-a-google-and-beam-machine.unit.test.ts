/**
 Controls that a `run-commit` setup script and command script longer than a
 megabyte reach a Google Cloud machine and a Beam machine.

 Every case runs the built library against the provider stand-in in a child of
 its own, in a disposable home. The stand-in answers only when the whole script,
 including its last words, reached it: today's argument limit refuses the spawn
 before the stand-in runs.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  RUN_COMMIT_SETUP_MARKER,
} from '../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
} from './fixture.cli-harness.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import {
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  gcloudEnv,
  gcloudHostKeyEnv,
  prepareGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import {
  endedRunOffers,
} from './backend/gcloud/fixture.gcloud-ended-run.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Bytes of each script's filler; together with the lines around it, more than
 one megabyte, above the 131,072 bytes one argument may hold.
 */
const FILLER_BYTES = 1_100_000;

/**
 Unique end of the setup script the stand-in matches only after reading all of it.
 */
const SETUP_TAIL = 'MVM_HUGE_SETUP_TAIL';

/**
 Unique end of the command script the stand-in matches only after reading all of it.
 */
const COMMAND_TAIL = 'MVM_HUGE_COMMAND_TAIL';

/**
 Both scripts, each longer than a megabyte, built in the child from the names
 the parent exported.
 */
const CHILD_SCRIPT = `
import { writeFile } from 'node:fs/promises';
const mod = await import(process.env.MVM_PROBE_ENTRY);
const provider = process.env.MVM_PROBE_PROVIDER;
const setup = '# ' + 's'.repeat(${String(FILLER_BYTES,)}) + '\\n: ' + mod.RUN_COMMIT_SETUP_MARKER + '\\n: ${SETUP_TAIL}\\n';
const command = '# ' + 'c'.repeat(${String(FILLER_BYTES,)}) + '\\n: ${COMMAND_TAIL}\\n';
const basePort = provider === 'beam' ? mod.beamRunCommitPort : mod.createGcloudRunCommitPort();
const port = {
  ...basePort,
  guestScriptsOf() {
    return { commandScript: command, setupScript: setup, script: command };
  },
};
try {
  const outcome = await mod.runCommitWithPorts({
    args: { keepNoDisk: true, quietReport: true, words: ['true'] },
    attemptsFor: () => [{ create: {}, port, provider }],
    records: mod.createProviderRecordStore({ dir: process.env.MVM_PROBE_RECORDS }),
    root: process.env.MVM_PROBE_WORK,
    validateName: basePort.validateName,
  });
  await writeFile(process.env.MVM_PROBE_RESULT, JSON.stringify({ exitCode: outcome.exitCode }));
}
catch (error) {
  await writeFile(process.env.MVM_PROBE_RESULT, JSON.stringify({ error: String(error) }));
}
`;

//region One provider run

/**
 Runs one provider against its stand-in with scripts over a megabyte.

 @param provider - `beam` or `gcloud`

 @returns the child's answer and both streams
 */
async function runWithHugeScripts(provider: 'beam' | 'gcloud',): Promise<{
  readonly childExitCode: number;
  readonly result: { readonly error?: string; readonly exitCode?: number; };
  readonly stderr: string;
  readonly stdout: string;
}> {
  await using sandbox = await createSandbox({},);
  const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
  const records = join(sandbox.home, 'provider-records',);
  await mkdir(records, { recursive: true, },);
  await writeFile(join(records, GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,), '',);
  const replies = [{
    contains: SETUP_TAIL,
    exit_code: 0,
    stderr: '',
    stdout: 'SETUP_REACHED\n',
  }, {
    contains: COMMAND_TAIL,
    exit_code: 7,
    stderr: '',
    stdout: 'COMMAND_REACHED\n',
  },];
  const baseEnv = provider === 'beam'
    ? beamEnv({
      state: await prepareBeamWorld({
        machines: {},
        sandbox,
        scenario: { execContainsReplies: replies, },
      },),
    },)
    : {
      ...gcloudEnv({
        state: await prepareGcloudWorld({
          sandbox,
          world: {
            ...endedRunOffers(),
            sshContainsReplies: replies,
          },
        },),
      },),
      ...await gcloudHostKeyEnv({ sandbox, },),
      [GCLOUD_PROJECT_ENV]: 'stand-in-project',
      [GCLOUD_ZONES_ENV]: 'northamerica-northeast1-a',
    };
  const resultPath = join(sandbox.home, 'result.json',);
  const child = spawn(
    process.execPath,
    ['--input-type=module-typescript', '-e', CHILD_SCRIPT,],
    {
      cwd: fixture.work,
      env: checkedSandboxEnvironment({
        env: {
          ...baseEnv,
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          MVM_PROBE_ENTRY: join(import.meta.dirname, '../dist/final/node/index.mjs',),
          MVM_PROBE_PROVIDER: provider,
          MVM_PROBE_RECORDS: records,
          MVM_PROBE_RESULT: resultPath,
          MVM_PROBE_WORK: fixture.work,
          PATH: `${sandbox.bin}:/usr/bin`,
        },
        home: sandbox.home,
      },),
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  const stdout: Buffer[] = [];
  const stderr: Buffer[] = [];
  child.stdout?.on('data', (chunk: Buffer,) => {
    stdout.push(chunk,);
  },);
  child.stderr?.on('data', (chunk: Buffer,) => {
    stderr.push(chunk,);
  },);
  const closed: unknown[] = await once(child, 'close',);
  const result = await (async function readResult(): Promise<{
    readonly error?: string;
    readonly exitCode?: number;
  }> {
    try {
      return JSON.parse(await readFile(resultPath, 'utf8',),) as {
        readonly error?: string;
        readonly exitCode?: number;
      };
    }
    catch (error: unknown) {
      return { error: String(error), };
    }
  })();
  return {
    childExitCode: ((typeof closed[0]) === 'number') ? closed[0] : 1,
    result,
    stderr: Buffer.concat(stderr,).toString('utf8',),
    stdout: Buffer.concat(stdout,).toString('utf8',),
  };
}

//endregion One provider run

await describe({
  name: 'a run-commit script over a megabyte reaches the machine',
  concurrency: 1,
  children: [
    it({
      name: 'at Google Cloud runs a setup script and a command script each over a megabyte',
      fn: async () => {
        const ran = await runWithHugeScripts('gcloud',);
        expect(ran.result.error,).toBeUndefined();
        expect(ran.result.exitCode,).toBe(7,);
        expect(ran.stdout,).toContain('SETUP_REACHED',);
        expect(ran.stdout,).toContain('COMMAND_REACHED',);
        expect(ran.stderr,).not.toContain('E2BIG',);
      },
      timeout: 120_000,
    },),
    it({
      name: 'at Beam runs a setup script and a command script each over a megabyte',
      fn: async () => {
        const ran = await runWithHugeScripts('beam',);
        expect(ran.result.error,).toBeUndefined();
        expect(ran.result.exitCode,).toBe(7,);
        expect(ran.stdout,).toContain('SETUP_REACHED',);
        expect(ran.stdout,).toContain('COMMAND_REACHED',);
        expect(ran.stderr,).not.toContain('E2BIG',);
      },
      timeout: 120_000,
    },),
  ],
},);
