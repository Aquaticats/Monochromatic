import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cratesIoIndexBase,
  cratesIoRegistryName,
  failureExitCode,
  indexLooks,
  millisecondsPerSecond,
  secondsPerYank,
  yankLimitTimeEnd,
  yankLimitTimeStart,
  yankWaitLimitSeconds,
  yankWaitMarginSeconds,
} from './constants.ts';
import { indexPathOf, } from './detect-publish-state-names.ts';
import { indexLine, } from './fixture/crates-io-index-stand-in.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { yankOlderVersions, } from './yank-older-versions.ts';
import {
  buildYankArguments,
  pauseOfYankRefusal,
  type YankOptions,
} from './yank-one-version.ts';

/**
 Options of the fixture yank: `base` 0.3.0 is out, and `user` builds on it.
 */
const options: YankOptions = {
  root: '/repo',
  crateName: 'base',
  version: '0.3.0',
  userAgent: 'agent',
  maxTimeSeconds: 30,
  pollIntervalSeconds: 60,
  olderVersions: {
    yanked: true,
    dependents: ['user'],
  },
};

/**
 The time of the fixture's clock.
 */
const clock = Date.parse('2026-12-25T20:00:00Z');

/**
 Index of `base` with two older versions on offer and one yanked.
 */
const twoOlder = [
  indexLine({ version: '0.1.0', yanked: true }),
  indexLine({ version: '0.1.1' }),
  indexLine({ version: '0.2.0' }),
  indexLine({ version: '0.3.0' }),
].join('\n');

/**
 Index of `user`, which moved to the released version already.
 */
const movedUser = indexLine({ version: '1.0.0', needs: { base: '=0.3.0' } });

/**
 What curl leaves behind for a crate the index does not hold (captured with curl 8 on 2026-12-25).
 */
const notInIndex: ProgramResult = {
  status: 22,
  stdout: '',
  stderr: 'curl: (22) The requested URL returned error: 404\n',
};

/**
 A finished call that succeeded.

 @param stdout - what it printed
 @returns the result
 */
function printed(stdout = ''): ProgramResult {
  return { status: 0, stdout, stderr: '' };
}

/**
 What `cargo yank` leaves behind when crates.io refuses it for too many yanks, in the words of cargo's
 `crates/crates-io/lib.rs` and of `src/util/errors/json.rs` of crates.io.

 @param seconds - seconds from the fixture's clock to the time crates.io names
 @returns the result
 */
function tooManyYanks(seconds: number): ProgramResult {
  return {
    status: 101,
    stdout: '',
    stderr: `error: failed to yank from the registry at https://crates.io

Caused by:
  the remote server responded with an error (status 429 Too Many Requests): You have yanked or unyanked too many versions in a short period of time. ${yankLimitTimeStart}${new Date(clock + (seconds * millisecondsPerSecond)).toUTCString()}${yankLimitTimeEnd}https://crates.io/docs/rate-limits for more details.
`,
  };
}

/**
 What it leaves behind when the cache in front of crates.io refuses it with an empty body.
 */
const tooManyYanksWithoutATime: ProgramResult = {
  status: 101,
  stdout: '',
  stderr: 'error: failed to yank from the registry at https://crates.io\n\nCaused by:\n  failed to get a 200 OK response, got 429\n  headers:\n  \tvia: 1.1 varnish\n  body:\n',
};

/**
 What it leaves behind without a login, in cargo's words.
 */
const notLoggedIn: ProgramResult = {
  status: 101,
  stdout: '',
  stderr: 'error: no token found, please run `cargo login`\n',
};

/**
 Run a yank against scripted programs. Nothing here can reach crates.io: the runner answers every call itself, and a call
 it has no answer for throws.

 @param indexes - answers about each crate's index, in order; the last one repeats
 @param yanks - answers of cargo, in order; a yank past them succeeds
 @param yankOptions - options in place of the fixture's
 @returns exit status, the yank calls, the sleeps in seconds and the printed lines
 */
async function record({
  indexes = {},
  yanks = [],
  yankOptions = options,
}: {
  readonly indexes?: Readonly<Record<string, readonly ProgramResult[]>>;
  readonly yanks?: readonly ProgramResult[];
  readonly yankOptions?: YankOptions;
} = {}) {
  const answers = new Map<string, ProgramResult[]>(Object.entries({
    base: [printed(twoOlder)],
    user: [printed(movedUser)],
    ...indexes,
  })
    .map(function queued([crate, list]): [string, ProgramResult[]] {
      return [`${cratesIoIndexBase}/${indexPathOf(crate)}`, [...list]];
    }));
  const left = [...yanks];
  const yanked: ProgramCall[] = [];
  const sleeps: number[] = [];
  const lines: string[] = [];
  const status = await yankOlderVersions({
    options: yankOptions,
    run: async function run(call) {
      if (call.program === 'cargo') {
        yanked.push(call);
        return left.shift() ?? printed();
      }
      const queue = answers.get(call.args.at(-1) ?? '');
      const answer = (queue !== undefined) && (queue.length > 1) ? queue.shift() : queue?.[0];
      if ((call.program !== 'curl') || (answer === undefined))
        throw new Error(`The stand-in has no answer for: ${call.program} ${call.args.join(' ')}`);
      return answer;
    },
    sleep: async function sleep(milliseconds) {
      sleeps.push(milliseconds / millisecondsPerSecond);
    },
    print: function print(line) {
      lines.push(line);
    },
    now: function now() {
      return clock;
    },
  });
  return { status, yanked, sleeps, lines };
}

/**
 The version each yank call names.

 @param calls - calls of cargo
 @returns the versions in call order
 */
function versionsIn(calls: readonly ProgramCall[]): readonly string[] {
  return calls.map(function versionOf({ args }) {
    return args[args.indexOf('--version') + 1] ?? 'no version';
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: buildYankArguments.name,
      children: [
        it({
          name: 'names crates.io, the version and the crate, each as one argument',
          fn: async () => {
            expect(buildYankArguments({ crateName: 'base', version: '0.1.0' }))
              .toEqual(['yank', '--registry', cratesIoRegistryName, '--version', '0.1.0', 'base']);
          },
        }),
      ],
    }),
    describe({
      name: pauseOfYankRefusal.name,
      children: [
        it({
          name: 'waits until the time crates.io names, and a margin for the two clocks',
          fn: async () => {
            const seconds = 42;
            expect(pauseOfYankRefusal({ stderr: tooManyYanks(seconds).stderr, now: clock }))
              .toEqual({ found: true, value: seconds + yankWaitMarginSeconds });
          },
        }),
        it({
          name: 'waits the margin alone when the named time is past',
          fn: async () => {
            expect(pauseOfYankRefusal({ stderr: tooManyYanks(-30).stderr, now: clock }))
              .toEqual({ found: true, value: yankWaitMarginSeconds });
          },
        }),
        it({
          name: 'waits for one yank to come back when the refusal names no time',
          fn: async () => {
            expect(pauseOfYankRefusal({ stderr: tooManyYanksWithoutATime.stderr, now: clock }))
              .toEqual({ found: true, value: secondsPerYank + yankWaitMarginSeconds });
          },
        }),
        it({
          name: 'is no pause for a refusal about something else',
          fn: async () => {
            expect(pauseOfYankRefusal({ stderr: notLoggedIn.stderr, now: clock }).found).toBe(false);
          },
        }),
      ],
    }),
    describe({
      name: yankOlderVersions.name,
      children: [
        it({
          name: 'yanks every older version still on offer, the oldest first, from the repository root, and says each',
          fn: async () => {
            const result = await record();
            expect(result.status).toBe(0);
            expect(result.yanked).toEqual(['0.1.1', '0.2.0'].map(function callFor(version) {
              return { program: 'cargo', args: buildYankArguments({ crateName: 'base', version }), cwd: '/repo' };
            }));
            expect(result.lines).toEqual(['yanked base 0.1.1', 'yanked base 0.2.0']);
          },
        }),
        it({
          name: 'yanks nothing and asks nothing when the older versions stay, and says why',
          fn: async () => {
            const result = await record({ indexes: { base: [] }, yankOptions: { ...options, olderVersions: { yanked: false, reason: 'the registry says so' } } });
            expect(result.status).toBe(0);
            expect(result.yanked).toEqual([]);
            expect(result.lines).toEqual(['older versions of base stay on crates.io: the registry says so']);
          },
        }),
        it({
          name: 'says so when nothing older is on offer',
          fn: async () => {
            const result = await record({ indexes: { base: [printed(indexLine({ version: '0.3.0' }))] } });
            expect(result.status).toBe(0);
            expect(result.yanked).toEqual([]);
            expect(result.lines).toEqual(['crates.io offers no older version of base to yank']);
          },
        }),
        it({
          name: 'leaves the newest stable version on offer for a release candidate, says so, and yanks the rest',
          fn: async () => {
            const index = printed([
              indexLine({ version: '0.1.1' }),
              indexLine({ version: '0.2.0' }),
              indexLine({ version: '0.3.0-rc.1' }),
              indexLine({ version: '0.3.0-rc.2' }),
            ].join('\n'));
            const result = await record({ indexes: { base: [index] }, yankOptions: { ...options, version: '0.3.0-rc.2' } });
            expect(result.status).toBe(0);
            expect(versionsIn(result.yanked)).toEqual(['0.1.1', '0.3.0-rc.1']);
            expect(result.lines[0]).toContain('base 0.2.0 stays on offer');
          },
        }),
        it({
          name: 'waits until the index lists the released version, and yanks only then',
          fn: async () => {
            const stale = printed(indexLine({ version: '0.2.0' }));
            const result = await record({ indexes: { base: [stale, { status: 28, stdout: '', stderr: 'curl: (28) timed out' }, printed(twoOlder)] } });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([options.pollIntervalSeconds, options.pollIntervalSeconds]);
            expect(result.lines[0]).toContain('does not list base 0.3.0');
            expect(result.lines[1]).toContain('timed out');
            expect(versionsIn(result.yanked)).toEqual(['0.1.1', '0.2.0']);
          },
        }),
        ...([
          ['never lists the released version', printed(indexLine({ version: '0.2.0' })), indexLooks - 1],
          ['cannot be read', printed('<html>'), indexLooks - 1],
          ['lists the released version as yanked', printed([indexLine({ version: '0.2.0' }), indexLine({ version: '0.3.0', yanked: true })].join('\n')), 0],
        ] as const).map(function yanksNothing([what, answer, waits]) {
          return it({
            name: `yanks nothing and fails when the index ${what}`,
            fn: async () => {
              const result = await record({ indexes: { base: [answer] } });
              expect(result.status).toBe(failureExitCode);
              expect(result.yanked).toEqual([]);
              expect(result.sleeps).toHaveLength(waits);
              expect(result.lines.at(-1)).toContain('YANK FAILED: base 0.3.0 is published and no older version was yanked');
            },
          });
        }),
        it({
          name: 'waits out both refusals for too many yanks and asks for the same version again',
          fn: async () => {
            const seconds = 20;
            const result = await record({ yanks: [tooManyYanks(seconds), tooManyYanksWithoutATime] });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([seconds + yankWaitMarginSeconds, secondsPerYank + yankWaitMarginSeconds]);
            expect(versionsIn(result.yanked)).toEqual(['0.1.1', '0.1.1', '0.1.1', '0.2.0']);
          },
        }),
        it({
          name: 'gives up once the yanks together would wait longer than they may',
          fn: async () => {
            const half = (yankWaitLimitSeconds / 2) - yankWaitMarginSeconds;
            const result = await record({ yanks: [tooManyYanks(half), printed(), tooManyYanks(half), tooManyYanks(half)] });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([yankWaitLimitSeconds / 2, yankWaitLimitSeconds / 2]);
            expect(result.lines.at(-1)).toContain('crates.io still offers 0.2.0');
          },
        }),
        it({
          name: 'stops at the first yank cargo cannot make, names what is left, and says how to log in',
          fn: async () => {
            const result = await record({ yanks: [notLoggedIn] });
            expect(result.status).toBe(failureExitCode);
            expect(versionsIn(result.yanked)).toEqual(['0.1.1']);
            expect(result.lines[0]).toContain('no token found');
            expect(result.lines.at(-1)).toContain('base 0.3.0 is published, and crates.io still offers 0.1.1, 0.2.0');
            expect(result.lines.at(-1)).toContain('cargo login');
          },
        }),
        it({
          name: 'says how cargo ended when it said nothing',
          fn: async () => {
            const result = await record({ yanks: [{ status: 101, stdout: '', stderr: '' }] });
            expect(result.lines[0]).toBe('could not yank base 0.1.1: cargo exited with status 101');
          },
        }),
        it({
          name: 'names a crate whose newest version still pins a version that is yanked now or was before',
          fn: async () => {
            for (const pinned of ['0.2.0', '0.1.0']) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- two runs of one fixture, each read before the next.
              const result = await record({ indexes: { user: [printed(indexLine({ version: '1.0.0', needs: { base: `=${pinned}` } }))] } });
              expect(result.status).toBe(0);
              expect(result.lines.at(-1)).toContain(`user 1.0.0 still asks for base =${pinned}, which is yanked now`);
              expect(result.lines.at(-1)).toContain(`Release user next, so that it asks for base ${options.version}`);
            }
          },
        }),
        it({
          name: 'passes over a dependent that never went to crates.io, and says when one could not be checked',
          fn: async () => {
            const absent = await record({ indexes: { user: [notInIndex] } });
            expect(absent.lines.at(-1)).toBe('yanked base 0.2.0');
            const unread = await record({ indexes: { user: [{ status: 6, stdout: '', stderr: '' }] } });
            expect(unread.status).toBe(0);
            expect(unread.lines.at(-1)).toBe('could not check whether user still asks for a yanked base: curl exited with status 6');
          },
        }),
      ],
    }),
  ],
});
