/**
 Controls for what moved in the locks, the issue the daily update writes for a red package, publishing it without
 opening it twice, keeping it when `gh` fails, and the notification program.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cargoLockMoves,
  dailyUpdateGroups,
  issueMarker,
  MAXIMUM_MOVE_LINES,
  NOTIFIER_VARIABLE,
  notifierEnvironment,
  notifierProgram,
  pnpmImporterMoves,
  publishIssues,
  type RenderedIssue,
  renderIssue,
  runUpdateWithChecks,
  toolchainLockMoves,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

 @returns lock text
 */
function cargoLock(zbusVersion: string,): string {
  return [
    '[[package]]',
    'name = "zbus"',
    `version = "${zbusVersion}"`,
    'source = "registry+https://github.com/rust-lang/crates.io-index"',
    '',
    '[[package]]',
    'name = "serde"',
    'version = "1.0.200"',
    '',
  ].join('\n',);
}

/**
 A pnpm lock text with the importers of two packages.

 @param version - version of `typescript` the first importer locks

 @param otherVersion - version of `typescript` the second importer locks

 @returns lock text
 */
function pnpmLock({
  version,
  otherVersion,
}: {
  readonly version: string;
  readonly otherVersion: string;
},): string {
  return [
    'lockfileVersion: 9',
    '',
    'importers:',
    '',
    '  package/a/b:',
    '    devDependencies:',
    "      '@types/node':",
    "        specifier: 'catalog:'",
    '        version: 22.1.0',
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${version}`,
    '',
    '  package/a/bc:',
    '    devDependencies:',
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${otherVersion}`,
    '',
    'packages:',
    '',
  ].join('\n',);
}

/**
 A toolchain lock text with the given rust and zig versions.

 @param rust - rust version

 @param zig - zig version

 @returns lock text
 */
function toolchainLock({
  rust,
  zig,
}: {
  readonly rust: string;
  readonly zig: string;
},): string {
  return JSON.stringify({ tools: { rust: { version: rust, }, zig: { version: zig, }, bin: { version: '0.29.4', }, }, },);
}

/**

/**
 The one value of a list.

 @param values - the list

 @returns its first value
 */
function onlyFirst<Value,>(values: readonly Value[],): Value {
  const [first,] = values;
  if (first === undefined)
    throw new Error('the list is empty',);
  return first;
}

/**
 The issue of one red package.

 @param folder - the package

 @param moves - what moved

 @returns the issue
 */
function issueFor(
  folder: string,
  moves: Parameters<typeof renderIssue>[0]['moves'] = [],
): RenderedIssue {
  return renderIssue({
    check: 'rust-lint',
    package: folder,
    resultCommit: 'd61dc1934a',
    logLines: ['error[E0433]: failed to resolve',],
    updateCommits: ['d61dc1934a',],
    baselineCommit: 'c0ffee0001',
    moves,
  },);
}

await describe({
  name: 'what the daily update writes about a red package',
  children: [
    describe({
      name: 'lock moves',
      children: [
        it({
          name: `${cargoLockMoves.name} lists moved, added and removed crates and leaves unchanged ones out`,
          fn: async () => {
            const before = `${cargoLock('5.19.0',)}\n[[package]]\nname = "gone"\nversion = "0.1.0"\n`;
            const after = `${cargoLock('6.2.1',)}\n[[package]]\nname = "fresh"\nversion = "2.0.0"\n`;
            expect(cargoLockMoves({ before, after, },),).toEqual([
              { name: 'fresh', from: '', to: '2.0.0', },
              { name: 'gone', from: '0.1.0', to: '', },
              { name: 'zbus', from: '5.19.0', to: '6.2.1', },
            ],);
          },
        },),
        it({
          name: `${cargoLockMoves.name} reports only the version of a crate locked twice that moved`,
          fn: async () => {
            const lock = (second: string,) =>
              `[[package]]\nname = "syn"\nversion = "1.0.1"\n\n[[package]]\nname = "syn"\nversion = "${second}"\n`;
            expect(cargoLockMoves({ before: lock('2.0.1',), after: lock('2.0.2',), },),).toEqual([
              { name: 'syn', from: '2.0.1', to: '2.0.2', },
            ],);
          },
        },),
        it({
          name: `${pnpmImporterMoves.name} reads only the importer asked for, not one whose path starts the same`,
          fn: async () => {
            const before = pnpmLock({ version: '5.9.0', otherVersion: '5.9.0', },);
            const after = pnpmLock({ version: '6.0.1', otherVersion: '7.0.0', },);
            expect(pnpmImporterMoves({ before, after, importer: 'package/a/b', },),).toEqual([
              { name: 'typescript', from: '5.9.0', to: '6.0.1', },
            ],);
            expect(pnpmImporterMoves({ before, after, importer: 'package/a/bc', },),).toEqual([
              { name: 'typescript', from: '5.9.0', to: '7.0.0', },
            ],);
            expect(pnpmImporterMoves({ before, after, importer: 'package/none', },),).toEqual([],);
          },
        },),
        it({
          name: `${toolchainLockMoves.name} lists the tools whose locked version moved`,
          fn: async () => {
            const before = toolchainLock({ rust: 'nightly-2026-11-01', zig: '0.15.2', },);
            const after = toolchainLock({ rust: 'nightly-2026-11-07', zig: '0.15.2', },);
            expect(toolchainLockMoves({ before, after, },),).toEqual([
              { name: 'rust', from: 'nightly-2026-11-01', to: 'nightly-2026-11-07', },
            ],);
            expect(toolchainLockMoves({ before: '', after, },),).toEqual([],);
            expect(toolchainLockMoves({ before: 'not json', after, },),).toEqual([],);
          },
        },),
    describe({
      name: renderIssue.name,
      children: [
        it({
          name: 'says the update commit, what moved, what the job said and how to run the check again on GitHub',
          fn: async () => {
            const issue = issueFor('package/a/b', [
              { source: 'package/a/b/Cargo.lock', moves: [{ name: 'zbus', from: '5.19.0', to: '6.2.1', },], },
            ],);
            expect(issue.title,).toBe('package/a/b: the GitHub check rust-lint fails after the daily update',);
            for (const text of ['d61dc1934a', 'c0ffee0001', '`zbus` 5.19.0 to 6.2.1', 'E0433',])
              expect(issue.body,).toContain(text,);
            expect(issue.body,).toContain('gh workflow run push-checks.yml --ref main --field checks=rust-lint',);
            expect(issue.body.includes('\n\n\n',),).toBe(false,);
          },
        },),
        it({
          name: 'caps the moves it lists and says how many it left out',
          fn: async () => {
            const many = Array.from({ length: MAXIMUM_MOVE_LINES + 7, }, (_, index,) => ({
              name: `crate${String(index,).padStart(3, '0',)}`,
              from: '1.0.0',
              to: '1.0.1',
            }),);
            const issue = issueFor('package/a/b', [{ source: 'package/a/b/Cargo.lock', moves: many, },],);
            expect(issue.body.split('\n',).filter((line,) => line.startsWith('- `crate',),).length,).toBe(MAXIMUM_MOVE_LINES,);
            expect(issue.body,).toContain('and 7 more',);
          },
        },),
        it({
          name: 'builds a marker that one package never shares with another whose path starts the same',
          fn: async () => {
            const one = issueMarker({ package: 'package/a/b', task: 'rust-lint', cause: 'x', },);
            const other = issueMarker({ package: 'package/a/bc', task: 'rust-lint', cause: 'x', },);
            expect(one.includes(other,),).toBe(false,);
            expect(other.includes(one,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: publishIssues.name,
      children: [
        it({
          name: 'creates an issue with the triage label and sends the body on standard input, never on the command line',
          fn: async () => {
            const issue = issueFor('package/a/b',);
            const calls: { readonly args: readonly string[]; readonly stdin: string; }[] = [];
            const outcomes = await publishIssues({
              gh: (request,) => {
                calls.push(request,);
                return Promise.resolve(answerLikeAnEmptyTracker(request,),);
              },
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('created',);
            expect(outcomes[0]?.issueNumber,).toBe(501,);
            expect(calls.map((call,) => call.args.slice(0, 2,).join(' ',),),).toEqual(['issue list', 'issue create',],);
            const create = onlyFirst(calls.slice(1,),);
            expect(create.args,).toContain('--label',);
            expect(create.args,).toContain('needs-triage',);
            expect(create.args,).toContain('--title',);
            expect(create.args.join(' ',),).not.toContain(issue.body,);
            expect(create.stdin,).toBe(issue.body,);
          },
        },),
        it({
          name: 'comments on an open issue for the same package and cause instead of opening another',
          fn: async () => {
            const issue = issueFor('package/a/b',);
            const calls: { readonly args: readonly string[]; readonly stdin: string; }[] = [];
            const outcomes = await publishIssues({
              gh: (request,) => {
                calls.push(request,);
                return Promise.resolve(
                  request.args[1] === 'list'
                    ? {
                      exitCode: 0,
                      stdout: JSON.stringify([{ number: 42, body: `an earlier report\n${issue.marker}`, },],),
                      stderr: '',
                    }
                    : answerLikeAnEmptyTracker(request,),
                );
              },
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('commented',);
            expect(outcomes[0]?.issueNumber,).toBe(42,);
            expect(calls.some((call,) => call.args[1] === 'create',),).toBe(false,);
            const comment = onlyFirst(calls.filter((call,) => call.args[1] === 'comment',),);
            expect(comment.args[2],).toBe('42',);
            expect(comment.stdin,).toBe(issue.comment,);
          },
        },),
        it({
          name: 'does not mistake an open issue of a package whose path starts the same for the same package',
          fn: async () => {
            const issue = issueFor('package/a/b',);
            const neighbor = issueMarker({ package: 'package/a/bc', task: 'lint:clippy', cause: 'E0433', },);
            const outcomes = await publishIssues({
              gh: (request,) =>
                Promise.resolve(
                  request.args[1] === 'list'
                    ? { exitCode: 0, stdout: JSON.stringify([{ number: 7, body: neighbor, },],), stderr: '', }
                    : answerLikeAnEmptyTracker(request,),
                ),
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('created',);
          },
        },),
        it({
          name: 'turns a second finding with the same marker in one run into a comment on the issue the first created',
          fn: async () => {
            const issue = issueFor('package/a/b',);
            const outcomes = await publishIssues({
              gh: (request,) => Promise.resolve(answerLikeAnEmptyTracker(request,),),
              issues: [issue, issue,],
            },);
            expect(outcomes.map((outcome,) => [outcome.action, outcome.issueNumber,],),).toEqual([
              ['created', 501,],
              ['commented', 501,],
            ],);
          },
        },),
        it({
          name: 'reports every issue as failed with the reason when listing fails, and when gh cannot even start',
          fn: async () => {
            const issue = issueFor('package/a/b',);
            const offline = await publishIssues({
              gh: () => Promise.resolve({ exitCode: 1, stdout: '', stderr: 'error connecting to api.github.com', },),
              issues: [issue,],
            },);
            expect(offline[0]?.action,).toBe('failed',);
            expect(offline[0]?.reason,).toContain('error connecting to api.github.com',);
            const missing = await publishIssues({
              gh: () => Promise.reject(new Error('spawn gh ENOENT',),),
              issues: [issue,],
            },);
            expect(missing[0]?.action,).toBe('failed',);
            expect(missing[0]?.reason,).toContain('spawn gh ENOENT',);
          },
        },),
        it({
          name: 'keeps going after one issue fails to be created and reports that one as failed',
          fn: async () => {
            const first = issueFor('package/a/b',);
            const second = issueFor('package/c/d',);
            let creates = 0;
            const outcomes = await publishIssues({
              gh: (request,) => {
                if (request.args[1] === 'create') {
                  creates += 1;
                  if (creates === 1)
                    return Promise.resolve({ exitCode: 1, stdout: '', stderr: 'HTTP 502', },);
                }
                return Promise.resolve(answerLikeAnEmptyTracker(request,),);
              },
              issues: [first, second,],
            },);
            expect(outcomes.map((outcome,) => outcome.action,),).toEqual(['failed', 'created',],);
          },
        },),
        it({
          name: 'asks gh for nothing when there is nothing to publish',
          fn: async () => {
            let called = false;
            const outcomes = await publishIssues({
              gh: () => {
                called = true;
                return Promise.resolve({ exitCode: 0, stdout: '', stderr: '', },);
              },
              issues: [],
            },);
            expect(outcomes,).toEqual([],);
            expect(called,).toBe(false,);
          },
        },),
      ],
    },),
    it({
      name: 'retries a pending issue at the next run, even when that run moves nothing, and forgets it once created',
      fn: async () => {
        const { effects, checkEffects, world, } = fixture({
          tracked: { 'chromapm.lock.json': '{}', },
          pending: [issueFor('package/a/b',),],
        },);
        await runUpdateWithChecks({
          effects,
          checkEffects,
          groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
        },);
        expect(world.ghCalls.filter((call,) => call.args[1] === 'create',).length,).toBe(1,);
        expect(world.pending,).toEqual([],);
      },
    },),
    describe({
      name: notifierProgram.name,
      children: [
        it({
          name: 'runs the configured program when the environment names one, and notify-send otherwise',
          fn: async () => {
            expect(NOTIFIER_VARIABLE,).toBe('MONOCHROMATIC_DAILY_UPDATE_NOTIFIER',);
            expect(notifierProgram({ environment: {}, },),).toBe('notify-send',);
            expect(notifierProgram({ environment: { [NOTIFIER_VARIABLE]: '', }, },),).toBe('notify-send',);
            expect(notifierProgram({ environment: { [NOTIFIER_VARIABLE]: '/stand-in/notifier', }, },),).toBe(
              '/stand-in/notifier',
            );
          },
        },),
      ],
    },),
    describe({
      name: notifierEnvironment.name,
      children: [
        it({
          name: 'never invents a session bus address: an unset one stays unset, a set one is passed on unchanged',
          fn: async () => {
            expect('DBUS_SESSION_BUS_ADDRESS' in notifierEnvironment({ environment: { PATH: '/bin', }, },),).toBe(false,);
            expect(
              notifierEnvironment({ environment: { DBUS_SESSION_BUS_ADDRESS: 'unix:path=/nowhere', }, },).DBUS_SESSION_BUS_ADDRESS,
            ).toBe('unix:path=/nowhere',);
          },
  ],
},);
