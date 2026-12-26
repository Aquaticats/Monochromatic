/**
 Controls that guest disk flushes happen only where a kept template needs them:
 Beam's snapshot keeps unflushed files, so Beam scripts carry no flush; Google
 Cloud's kept boot disk flushes only when the run keeps a template; a run that
 keeps no new template flushes nothing. The scripts are checked by their text
 for each port and by the stand-in sync's call count.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  beamRunCommitPort,
  commandScriptForPortOf,
  gcloudRunCommitPort,
  GUEST_EARLY_WRITEBACK_BYTES,
  keepingNoNewTemplate,
  setupScriptForPortOf,
} from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Minimal plan fields the setup and command scripts read.
 */
const PLAN = {
  preparation: [],
  source: {
    commit: 'a'.repeat(40,),
    remoteUrl: 'https://example.invalid/owner/repo.git',
  },
  commandWords: ['true',],
} as const;

//endregion Fixtures

await describe({
  name: 'run-commit flushes a guest disk only before a kept template save',
  children: [
    it({
      name: 'writes no sync or early-writeback line for Beam, whose snapshot keeps unflushed files',
      fn: async () => {
        for (const templatePresent of [false, true,]) {
          /**
           Setup script of a Beam run.
           */
          const setup = setupScriptForPortOf({
            plan: PLAN,
            port: beamRunCommitPort,
            templatePresent,
          },);
          /**
           Command script of a Beam run.
           */
          const command = commandScriptForPortOf({
            plan: PLAN,
            port: beamRunCommitPort,
            templatePresent,
          },);
          expect(setup,).not.toContain('dirty_background_bytes',);
          expect(setup.split('\n',),).not.toContain('sync',);
          expect(command,).not.toContain('sync || true',);
        }
      },
    },),
    it({
      name: 'keeps the flush and early writeback at Google only when the run keeps its disk template',
      fn: async () => {
        /**
         Google port that keeps a new template.
         */
        const setupNew = setupScriptForPortOf({
          plan: PLAN,
          port: gcloudRunCommitPort,
          templatePresent: false,
        },);
        /**
         Google setup that lowers the background writeback threshold early.
         */
        expect(setupNew,).toContain(String(GUEST_EARLY_WRITEBACK_BYTES,),);
        expect(setupNew,).toContain('dirty_background_bytes',);
        expect(setupNew.split('\n',),).not.toContain('sync',);
        expect(commandScriptForPortOf({
          plan: PLAN,
          port: gcloudRunCommitPort,
          templatePresent: false,
        },),).toContain('sync || true',);
        expect(commandScriptForPortOf({
          plan: PLAN,
          port: gcloudRunCommitPort,
          templatePresent: true,
        },),).toContain('sync || true',);
        /**
         Google port for a container-kind job that keeps no new template.
         */
        const keepsNoNew = keepingNoNewTemplate(gcloudRunCommitPort,);
        /**
         Setup script for a run that keeps no new template.
         */
        const setupDropped = setupScriptForPortOf({
          plan: PLAN,
          port: keepsNoNew,
          templatePresent: false,
        },);
        expect(setupDropped,).not.toContain('dirty_background_bytes',);
        expect(setupDropped.split('\n',),).not.toContain('sync',);
        expect(commandScriptForPortOf({
          plan: PLAN,
          port: keepsNoNew,
          templatePresent: false,
        },),).not.toContain('sync || true',);
        expect(commandScriptForPortOf({
          plan: PLAN,
          port: keepsNoNew,
          templatePresent: true,
        },),).toContain('sync || true',);
      },
    },),
    it({
      name: 'calls the stand-in sync once for a Google command script and never for a Beam one',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-commit-flush-',),);
        /**
         Stand-in sync recording its calls.
         */
        const standIn = await installGuestSyncStandIn({ home: home.path, });
        /**
         Checkout folder the command script enters.
         */
        const repositoryDir = join(
          home.path,
          'repository',
        );
        await mkdir(repositoryDir,);
        /**
         Environment a command script runs with.
         */
        const env = {
          HOME: home.path,
          PATH: `${standIn.directory}:${process.env.PATH ?? ''}`,
        };
        /**
         Runs one command phase script with the host shell.
         */
        function runCommand(script: string,): void {
          /**
           Result of running the script.
           */
          const ran = spawnSync(
            'sh',
            ['-c', script,],
            {
              encoding: 'utf8',
              env,
              timeout: 30_000,
            },
          );
          expect(ran.status,).toBe(0,);
        }
        runCommand(commandScriptForPortOf({
          plan: {
            ...PLAN,
            gitConfigPath: join(home.path, 'gitconfig',),
            home: home.path,
            repositoryDir,
          },
          port: beamRunCommitPort,
          templatePresent: true,
        },),);
        /**
         Number of sync calls a Beam command made.
         */
        let beamCalls = 0;
        try {
          beamCalls = (await readFile(standIn.callsFile, 'utf8',)).split('\n',).filter(Boolean).length;
        }
        catch (error: unknown) {
          expect(error,).toBeInstanceOf(Error,);
          beamCalls = 0;
        }
        expect(beamCalls,).toBe(0,);
        runCommand(commandScriptForPortOf({
          plan: {
            ...PLAN,
            gitConfigPath: join(home.path, 'gitconfig',),
            home: home.path,
            repositoryDir,
          },
          port: gcloudRunCommitPort,
          templatePresent: true,
        },),);
        expect((await readFile(standIn.callsFile, 'utf8',)).split('\n',).filter(Boolean),).toHaveLength(1,);
      },
    },),
  ],
},);
