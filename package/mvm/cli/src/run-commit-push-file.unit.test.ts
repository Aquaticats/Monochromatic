/**
 Controls for `mvm run-commit --push` against the Beam and Google Cloud
 stand-ins: the file is pushed after setup and before the command, the command
 reads its bytes, and the pushed path is removed before the template is kept.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  existsSync,
} from 'node:fs';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RUN_COMMIT_REPOSITORY_DIR,
  RUN_COMMIT_SETUP_MARKER,
} from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import { it, } from './fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  prepareStandInGuest,
} from './backend/gcloud/fixture.gcloud-guest-files.ts';
import {
  ENDED_RUN_NAME,
  endedRunOffers,
  prepareEndedRun,
} from './backend/gcloud/fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
} from './backend/gcloud/fixture.gcloud-world.ts';

/**
 Position of the first call holding every text, or -1 when none does.

 @param calls - every call of a run, one line each

 @param texts - words the call must hold

 @returns its position
 */
function positionOfHolding(calls: readonly string[], texts: readonly string[],): number {
  return calls.findIndex(function holdsAll(call,) {
    return texts.every(function held(text,) {
      return call.includes(text,);
    },);
  },);
}

/**
 Environment a run-commit child needs to reach a stand-in and the host's Git.

 @param base - stand-in environment
 */
function cliEnvironment(base: Record<string, string>,): Record<string, string> {
  return {
    ...base,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `/usr/bin:${base.PATH ?? ''}`,
  };
}

await describe({
  name: 'run-commit --push puts a file on the machine before its command',
  concurrency: 1,
  children: [
    it({
      name: 'on Beam pushes after setup, runs the command, and removes the pushed path before keeping the template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        await writeFile(join(fixture.work, 'payload.txt',), 'beam pushed bytes\n',);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {},
        },);
        const result = await runCli({
          args: [
            'run-commit',
            '--commit',
            fixture.commit,
            '--push',
            'payload.txt',
            '--',
            'echo after-push',
          ],
          backendWords: ['--backend', 'beam',],
          cwd: fixture.work,
          env: cliEnvironment(beamEnv({ state, },),),
          sandbox: { ...sandbox, },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).not.toContain('--push',);
        const calls = (await beamCalls({ state, },)).map(function lineOf(call,) {
          return call.join(' ',);
        },);
        const setup = positionOfHolding(calls, ['vm exec', RUN_COMMIT_SETUP_MARKER,],);
        const push = positionOfHolding(calls, ['vm exec', 'cat > "$1"', 'payload.txt',],);
        const command = positionOfHolding(calls, ['vm exec', 'echo after-push',],);
        const cleanup = positionOfHolding(calls, ['rm --recursive --force', 'payload.txt',],);
        const template = positionOfHolding(calls, ['vm template create',],);
        expect(setup,).toBeGreaterThanOrEqual(0,);
        expect(push,).toBeGreaterThan(setup,);
        expect(command,).toBeGreaterThan(push,);
        expect(cleanup,).toBeGreaterThan(command,);
        expect(template,).toBeGreaterThan(cleanup,);
      },
    },),
    it({
      name: 'on Google Cloud writes the bytes the command reads and removes the pushed path before destroying the machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const payload = Buffer.from('gcloud pushed bytes\n',);
        const localPath = join(sandbox.home, 'local-payload.txt',);
        await writeFile(localPath, payload,);
        await using guest = await prepareStandInGuest({
          folder: join(sandbox.state, 'guest',),
          repository: RUN_COMMIT_REPOSITORY_DIR,
        },);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            guestFolder: guest.folder,
            project: 'blue-example-project',
          },
        },);
        const result = await runCli({
          args: [
            'run-commit',
            '--name',
            ENDED_RUN_NAME,
            '--push',
            `${localPath}=payload.txt`,
            '--',
            'sha256sum payload.txt',
          ],
          backendWords: ['--backend', 'gcloud',],
          cwd: prepared.work,
          env: prepared.env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(
          createHash('sha256',)
            .update(payload,)
            .digest('hex',),
        );
        const pushedPath = join(
          guest.folder,
          'root',
          'mvm-run-commit',
          'repository',
          'payload.txt',
        );
        expect(existsSync(pushedPath,),).toBe(false,);
        const calls = (await gcloudCalls({ state: prepared.state, },)).map(function lineOf(words,) {
          return words.join(' ',);
        },);
        const push = positionOfHolding(calls, ['compute scp', 'payload.txt',],);
        const command = positionOfHolding(calls, ['mvm-detached-runner', 'sha256sum payload.txt',],);
        const cleanup = positionOfHolding(calls, ['rm --recursive --force', 'payload.txt',],);
        const destroy = positionOfHolding(calls, ['compute instances delete',],);
        expect(push,).toBeGreaterThanOrEqual(0,);
        expect(command,).toBeGreaterThan(push,);
        expect(cleanup,).toBeGreaterThan(command,);
        expect(destroy,).toBeGreaterThan(cleanup,);
      },
    },),
    it({
      name: 'on Google Cloud gives a pushed file to the account when --as-normal-user is asked',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const localPath = join(sandbox.home, 'local-payload.txt',);
        await writeFile(localPath, 'owned bytes\n',);
        const chownLog = join(sandbox.state, 'chown-args.txt',);
        await using guest = await prepareStandInGuest({
          folder: join(sandbox.state, 'guest',),
          repository: RUN_COMMIT_REPOSITORY_DIR,
          programs: {
            chown: `printf '%s\\n' "$*" >> '${chownLog}'`,
          },
        },);
        const guestRoot = join(guest.folder, 'root',);
        const guestLocalBin = join(guestRoot, '.local', 'bin',);
        await chmod(guestRoot, 0o700,);
        await mkdir(guestLocalBin, { recursive: true, },);
        await writeFile(
          join(guestLocalBin, 'runuser',),
          [
            '#!/bin/sh',
            'while [ "$1" != "--" ]; do shift; done',
            'shift',
            'exec "$@"',
            '',
          ].join('\n',),
          { mode: 0o755, },
        );
        await chmod(guestRoot, 0o000,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            guestFolder: guest.folder,
            project: 'blue-example-project',
          },
        },);
        const result = await runCli({
          args: [
            'run-commit',
            '--name',
            ENDED_RUN_NAME,
            '--as-normal-user',
            '--push',
            `${localPath}=payload.txt`,
            '--',
            'true',
          ],
          backendWords: ['--backend', 'gcloud',],
          cwd: prepared.work,
          env: prepared.env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const chowned = await readFile(chownLog, 'utf8',);
        expect(chowned,).toContain('ubuntu:ubuntu',);
        expect(chowned,).toContain(`${RUN_COMMIT_REPOSITORY_DIR}/payload.txt`,);
      },
    },),
  ],
},);
