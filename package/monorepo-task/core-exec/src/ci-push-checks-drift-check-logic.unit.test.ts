/**
 The five drift checks of the one push-checks workflow: the programs each one runs, and the sentence that repairs what it
 finds.

 The replaced `advisory-core.yml` printed its remedy as an `::error::` annotation from the same shell step that ran the
 check. A new workflow file's step budget is two code lines and no shell construct, so the five checks and their remedies
 live here, and what is checked is that each one runs the commands the replaced step ran, in order.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkNamed,
  DRIFT_CHECKS,
  runDriftCheck,
  type DriftCommand,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 The status a program ends with when its comparison agrees.
 */
const OK_STATUS = 0;

/**
 The status a program ends with when it found a drift.
 */
const DRIFT_STATUS = 1;

/**
 The checkout the fixtures run in, which no command is ever started in: every case drives a stand-in.
 */
const CHECKOUT = '/checkout';

//endregion The words the fixtures use

await describe({
  name: 'the drift checks',
  children: [
    //region The list itself
    describe({
      name: 'DRIFT_CHECKS',
      children: [
        it({
          name: 'names the five checks the check chooser selected, each with the commands its replaced step ran and a remedy that names the task that repairs it',
          fn: async () => {
            expect(DRIFT_CHECKS.map(function nameOf(check,): string {
              return check.name;
            },),).toStrictEqual([
              'committed-file-outputs',
              'toolchain-plan-and-lock',
              'local-file-outputs',
              'pnpr-server-config',
              'sandbox-deps-manifest',
            ],);
            for (const check of DRIFT_CHECKS) {
              expect(check.commands.length,).toBeGreaterThan(0,);
              expect(check.remedy,).toContain('pants --no-pantsd',);
              for (const command of check.commands) expect(command.args.length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'runs file-enforcer over the committed outputs first, and over the local outputs and then the whole tree last',
          fn: async () => {
            /**
             The two file-enforcer checks, in the order the check chooser runs them.
             */
            const committed = checkNamed({ name: 'committed-file-outputs', },);
            const local = checkNamed({ name: 'local-file-outputs', },);
            expect(committed.commands,).toStrictEqual([{
              file: 'file-enforcer',
              args: ['check', '--outputs', 'committed',],
            },],);
            expect(local.commands,).toStrictEqual([
              {
                file: 'file-enforcer',
                args: ['check', '--outputs', 'local',],
              },
              {
                file: 'file-enforcer',
                args: ['check',],
              },
            ],);
          },
        },),
        it({
          name: 'compares the toolchain plan with the lock offline, and asks pnpr\'s own generator for its configuration',
          fn: async () => {
            expect(checkNamed({ name: 'toolchain-plan-and-lock', },).commands,).toStrictEqual([{
              file: 'chromapm',
              args: ['install', '--lockfile-only', '--frozen-lockfile',],
            },],);
            expect(checkNamed({ name: 'pnpr-server-config', },).commands,).toStrictEqual([{
              file: 'pants',
              args: ['--no-pantsd', 'export-codegen', '//package/config/pnpr:check.config',],
            },],);
          },
        },),
        it({
          name: 'compares sandbox-deps.json with the manifest built from pnpm-lock.yaml without a build, and names the task that writes the manifest',
          fn: async () => {
            /**
             The sandbox-deps drift check.
             */
            const check = checkNamed({ name: 'sandbox-deps-manifest', },);
            expect(check.commands,).toStrictEqual([{
              file: 'node',
              args: ['package/monorepo-task/pants-build/src/generate.ts', '--check',],
            },],);
            expect(check.remedy,).toContain('//package/monorepo-task/pants-build:write.sandbox-deps',);
          },
        },),
        it({
          name: 'refuses a name it does not carry, naming the ones it does',
          fn: async () => {
            /**
             What the lookup threw.
             */
            let caught: unknown;
            try {
              checkNamed({ name: 'a-check-that-does-not-exist', },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('committed-file-outputs',);
          },
        },),
      ],
    },),
    //endregion The list itself
    //region Running one check
    describe({
      name: runDriftCheck.name,
      children: [
        it({
          name: 'stops at the first command that finds a drift, so the second comparison never runs on a tree the first refused',
          fn: async () => {
            /**
             The commands the stand-in ran, in the order it ran them.
             */
            const ran: DriftCommand[] = [];
            /**
             The status the check answered.
             */
            const status = await runDriftCheck({
              check: checkNamed({ name: 'local-file-outputs', },),
              cwd: CHECKOUT,
              run: async function standIn(command,): Promise<number> {
                ran.push(command,);
                return DRIFT_STATUS;
              },
            },);
            expect(status,).toBe(DRIFT_STATUS,);
            expect(ran.length,).toBe(1,);
            expect(ran[0]?.args,).toStrictEqual(['check', '--outputs', 'local',],);
          },
        },),
        it({
          name: 'runs every command of a check that agrees, and answers zero',
          fn: async () => {
            /**
             The commands the stand-in ran, in the order it ran them.
             */
            const ran: DriftCommand[] = [];
            expect(await runDriftCheck({
              check: checkNamed({ name: 'local-file-outputs', },),
              cwd: CHECKOUT,
              run: async function standIn(command,): Promise<number> {
                ran.push(command,);
                return OK_STATUS;
              },
            },),).toBe(OK_STATUS,);
            expect(ran.length,).toBe(2,);
            expect(ran[1]?.args,).toStrictEqual(['check',],);
          },
        },),
      ],
    },),
    //endregion Running one check
  ],
},);
