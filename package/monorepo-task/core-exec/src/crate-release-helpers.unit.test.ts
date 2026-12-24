/**
 Exercises the rules the crate publish step programs apply, from the built bundle: the sparse index path, the version a
 manifest requires, the wait for a release to appear, and the version line each smoke kind accepts.

 The registry file of `package/crate-release/cli` names a smoke kind per crate, so the last suite holds every name it uses
 to the kinds the programs know.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';

import {
  askUntilListed,
  gitPolicySmokeArguments,
  indexPath,
  requiredVersion,
  SMOKE_KINDS,
  versionLineFault,
  WAIT_ATTEMPTS,
  WAIT_PAUSE_MILLISECONDS,
} from '../dist/final/node/testing-crate-release.mjs';

/**
 Pause of the timed wait, long enough to tell apart from the run of the code around it.
 */
const TIMED_PAUSE_MILLISECONDS = 40;

/**
 Asks of the timed wait, so the measured pauses add up.
 */
const TIMED_ATTEMPTS = 3;

/**
 How much sooner than asked a timer may fire on a runner, per pause.
 */
const TIMER_TOLERANCE_MILLISECONDS = 2;

/**
 The publish registry, whose `githubRelease` objects name the smoke kinds in use.
 */
const registry = JSON.parse(await readFile(
  new URL(
    '../../../crate-release/cli/releasable-crates.json',
    import.meta.url,
  ),
  'utf8',
),) as Readonly<Record<string, { readonly githubRelease?: { readonly smoke?: string; }; }>>;

await describe({
  name: '',
  children: [
    describe({
      name: indexPath.name,
      children: [
        ['a', '1/a',],
        ['ab', '2/ab',],
        ['abc', '3/a/abc',],
        ['forbidden-strings', 'fo/rb/forbidden-strings',],
        ['Forbidden-Regex', 'fo/rb/forbidden-regex',],
      ].map(function pathCase([crate, path,],) {
        return it({
          name: `files ${String(crate,)} at ${String(path,)}`,
          fn: async () => {
            expect(indexPath(String(crate,),),).toBe(path,);
          },
        },);
      },),
    },),
    describe({
      name: requiredVersion.name,
      children: [
        it({
          name: 'reads an exact requirement of a path dependency without its equals sign',
          fn: async () => {
            expect(requiredVersion({
              manifest: 'a = "1"\nforbidden-strings = { path = "../../forbidden-strings/cli", version = "=0.7.0" }',
              dependency: 'forbidden-strings',
            },),).toBe('0.7.0',);
          },
        },),
        it({
          name: 'answers nothing when no line names the crate with a version, and is not misled by a longer name',
          fn: async () => {
            expect(requiredVersion({
              manifest: 'forbidden-strings-core = { version = "=1.0.0" }\nforbidden-strings = { path = "../a" }',
              dependency: 'forbidden-strings',
            },),).toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: askUntilListed.name,
      children: [
        it({
          name: 'asks again after a pause until the version is listed, and waits that pause on a real timer',
          fn: async () => {
            const asked: number[] = [];
            const start = performance.now();
            const listed = await askUntilListed({
              attempts: TIMED_ATTEMPTS + 1,
              listed: async function thirdTime() {
                asked.push(performance.now(),);
                return asked.length > TIMED_ATTEMPTS;
              },
              pause: async function pause() {
                await new Promise<void>(function wait(resolve,) {
                  setTimeout(
                    resolve,
                    TIMED_PAUSE_MILLISECONDS,
                  );
                },);
              },
              waiting: function waiting() {
                // The count of asks is what this test reads.
              },
            },);
            expect(listed,).toBe(true,);
            expect(asked,).toHaveLength(TIMED_ATTEMPTS + 1,);
            expect(performance.now() - start,).toBeGreaterThanOrEqual(
              TIMED_ATTEMPTS * (TIMED_PAUSE_MILLISECONDS - TIMER_TOLERANCE_MILLISECONDS),
            );
          },
        },),
        it({
          name: 'gives up after the attempts, telling each unsuccessful ask',
          fn: async () => {
            const told: number[] = [];
            const listed = await askUntilListed({
              attempts: TIMED_ATTEMPTS,
              listed: async function never() {
                return false;
              },
              pause: async function none() {
                // No wait: the bound is what this test reads.
              },
              waiting: function waiting(attempt: number,) {
                told.push(attempt,);
              },
            },);
            expect(listed,).toBe(false,);
            expect(told,).toEqual(Array.from(
              { length: TIMED_ATTEMPTS, },
              function counted(_unused, index,) {
                return index + 1;
              },
            ),);
          },
        },),
        it({
          name: 'keeps the half hour the Git wrapper waited for the scanner release',
          fn: async () => {
            const halfAnHourInMilliseconds = 30 * 60 * 1000;
            expect(WAIT_ATTEMPTS * WAIT_PAUSE_MILLISECONDS,).toBe(halfAnHourInMilliseconds,);
          },
        },),
      ],
    },),
    describe({
      name: versionLineFault.name,
      children: [
        it({
          name: 'accepts exactly the version line, and names what was wanted otherwise',
          fn: async () => {
            const request = {
              kind: 'version-line',
              bin: 'a',
              version: '1.0.0',
            } as const;
            expect(versionLineFault({
              ...request,
              line: 'a 1.0.0',
            },),).toBeUndefined();
            expect(versionLineFault({
              ...request,
              line: 'a 1.0.0-alpha.1',
            },),).toBe('a 1.0.0',);
          },
        },),
        it({
          name: 'accepts a line that goes on to name the shadowed tools, and refuses one that stops at the version',
          fn: async () => {
            const request = {
              kind: 'version-then-shadowed-tools',
              bin: 'a',
              version: '1.0.0',
            } as const;
            expect(versionLineFault({
              ...request,
              line: 'a 1.0.0, a shadow of rg',
            },),).toBeUndefined();
            expect(versionLineFault({
              ...request,
              line: 'a 1.0.0',
            },),).toContain('a shadow of',);
          },
        },),
        it({
          name: 'accepts a JSON line that names the version, and refuses another version or another line',
          fn: async () => {
            const request = {
              kind: 'version-json-line',
              bin: 'file-enforcer',
              version: '1.0.0',
            } as const;
            expect(versionLineFault({
              ...request,
              line: '{"type":"version","version":"file-enforcer 1.0.0"}',
            },),).toBeUndefined();
            expect(versionLineFault({
              ...request,
              line: '{"type":"version","version":"file-enforcer 1.0.0-alpha.1"}',
            },),).not.toBeUndefined();
            expect(versionLineFault({
              ...request,
              line: 'file-enforcer 1.0.0"',
            },),).not.toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: gitPolicySmokeArguments.name,
      children: [
        it({
          name: 'asks cargo for release_smoke of the container tests with the binary and its version',
          fn: async () => {
            expect(gitPolicySmokeArguments({
              binary: 'b',
              version: 'v',
            },),).toEqual([
              'run',
              '--locked',
              '--quiet',
              '--manifest-path',
              'package/git-policy/cli.container-tests/Cargo.toml',
              '--bin',
              'release_smoke',
              '--',
              '--binary',
              'b',
              '--version',
              'v',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'smoke kinds of the publish registry',
      children: [
        it({
          name: 'are all kinds the step programs know',
          fn: async () => {
            const named = Object.values(registry,).flatMap(function smokeOf(entry,) {
              return entry.githubRelease?.smoke === undefined ? [] : [entry.githubRelease.smoke,];
            },);
            // The control: the registry names at least one kind, so an empty answer cannot pass for agreement.
            expect(named.length,).toBeGreaterThan(0,);
            expect(named.filter(function unknown(name,) {
              return !(SMOKE_KINDS as readonly string[]).includes(name,);
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
