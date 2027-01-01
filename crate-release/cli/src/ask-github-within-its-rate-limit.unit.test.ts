import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { askGithubWithinItsRateLimit } from './ask-github-within-its-rate-limit.ts';
import {
  ghProgram,
  millisecondsPerSecond,
} from './constants.ts';
import recorded from './fixture/gh-api-answers-about-runs.json' with { type: 'json' };
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 The recorded answer with a body, as `gh api --include` prints it and ends.
 */
const answered: ProgramResult = {
  status: 0,
  stdout: `${recorded.answered200Headers}\n\n${JSON.stringify(recorded.run)}`,
  stderr: '',
};

/**
 The recorded answer that nothing changed: `gh api` ends with status 1 on it.
 */
const unchanged: ProgramResult = {
  status: 1,
  stdout: recorded.answered304,
  stderr: recorded.answered304ErrorText,
};

/**
 The recorded answer for a run that does not exist.
 */
const absent: ProgramResult = {
  status: 1,
  stdout: `${recorded.answered404Headers}\n\n${JSON.stringify(recorded.answered404Body)}`,
  stderr: recorded.answered404ErrorText,
};

/**
 Body GitHub sends with a refusal; only its status and headers are read.
 */
const refusalBody = '{"message":"API rate limit exceeded"}';

/**
 Seconds between the answer's own time and the time the hour's requests are given back.
 */
const secondsUntilReset = 540;

/**
 The time of a refusal, as its `Date` header gives it, and the reset in epoch seconds.
 */
const refusalDate = 'Fri, 25 Dec 2026 09:40:00 GMT';
const resetSeconds = (Date.parse(refusalDate) / millisecondsPerSecond) + secondsUntilReset;

/**
 A refusal for a rate limit, with the headers GitHub documents for it.

 @param status - HTTP status, 403 or 429

 @param headers - header lines beside `Date`

 @returns the finished call
 */
function refused({
  status,
  headers,
}: {
  readonly status: number;
  readonly headers: readonly string[];
}): ProgramResult {
  return {
    status: 1,
    stdout: [
      `HTTP/2.0 ${String(status)} Forbidden`,
      `Date: ${refusalDate}`,
      ...headers,
      '',
      refusalBody,
    ].join('\n'),
    stderr: `gh: API rate limit exceeded (HTTP ${String(status)})`,
  };
}

/**
 Refusal because the hour's requests are used up.
 */
const usedUp = refused({
  status: 403,
  headers: [
    'X-Ratelimit-Remaining: 0',
    `X-Ratelimit-Reset: ${String(resetSeconds)}`,
  ],
});

/**
 A read of the recorded run.
 */
const read: ProgramCall = {
  program: ghProgram,
  args: [
    'api',
    'repos/{owner}/{repo}/actions/runs/51754690591',
  ],
  cwd: '/repo',
};

/**
 Ask through a runner that gives the listed answers in order.

 @param answers - answers in order

 @param calls - calls to make

 @returns what each call got, the arguments each run of the program had, the sleeps and the lines printed
 */
async function ask({
  answers,
  calls,
}: {
  readonly answers: readonly ProgramResult[];
  readonly calls: readonly ProgramCall[];
}) {
  const left = [...answers];
  const ran: (readonly string[])[] = [];
  const sleeps: number[] = [];
  const lines: string[] = [];
  const asker = askGithubWithinItsRateLimit({
    run: async function run(call) {
      ran.push(call.args);
      const next = left.shift();
      if (next === undefined)
        throw new Error(`No answer left for ${call.args.join(' ')}`);
      return next;
    },
    sleep: async function sleep(milliseconds) {
      sleeps.push(milliseconds);
    },
    print: function print(line) {
      lines.push(line);
    },
  });
  /**
   Answers in the order of the calls.
   */
  const got = await calls.reduce<Promise<readonly ProgramResult[]>>(
    async function after(before, call) {
      const results = await before;
      return [
        ...results,
        await asker(call),
      ];
    },
    Promise.resolve([]),
  );
  return {
    got,
    ran,
    sleeps,
    lines: lines.join('\n'),
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: askGithubWithinItsRateLimit.name,
      children: [
        it({
          name: 'gives the body of an answer, and asks the next time only for a change, with the ETag of that answer',
          fn: async () => {
            const { got, ran } = await ask({
              answers: [
                answered,
                unchanged,
                unchanged,
              ],
              calls: [
                read,
                read,
                read,
              ],
            });
            expect(got.map(function bodyOf(result) {
              return result.stdout;
            })).toEqual([
              JSON.stringify(recorded.run),
              JSON.stringify(recorded.run),
              JSON.stringify(recorded.run),
            ]);
            expect(got.map(function statusOf(result) {
              return result.status;
            })).toEqual([0, 0, 0]);
            const etag = recorded.answered200Headers
              .split('\n')
              .find(function isEtag(line) {
                return line.startsWith('Etag: ');
              })
              ?.slice('Etag: '.length) ?? '';
            expect(etag).not.toBe('');
            expect(ran[0]).toEqual([
              ...read.args,
              '--include',
            ]);
            expect(ran[2]).toEqual([
              ...read.args,
              '--include',
              `--header=If-None-Match: ${etag}`,
            ]);
          },
        }),
        it({
          name: 'keeps one ETag for each request and sends none with a request that changes something',
          fn: async () => {
            const other: ProgramCall = {
              ...read,
              args: ['api', 'repos/{owner}/{repo}/actions/runs/1'],
            };
            const change: ProgramCall = {
              ...read,
              args: ['api', '--method=POST', 'repos/{owner}/{repo}/actions/runs/1/rerun-failed-jobs'],
            };
            const { ran } = await ask({
              answers: [
                answered,
                answered,
                answered,
                answered,
              ],
              calls: [
                read,
                other,
                change,
                change,
              ],
            });
            expect(ran[1]).toEqual([
              ...other.args,
              '--include',
            ]);
            expect(ran[3]).toEqual([
              ...change.args,
              '--include',
            ]);
          },
        }),
        it({
          name: 'gives a failed request its status, its body and the error text of gh',
          fn: async () => {
            const { got, sleeps } = await ask({
              answers: [absent],
              calls: [read],
            });
            expect(got).toEqual([{
              status: 1,
              stdout: JSON.stringify(recorded.answered404Body),
              stderr: recorded.answered404ErrorText,
            }]);
            expect(sleeps).toEqual([]);
          },
        }),
        ...[
          {
            when: 'the hour\'s requests are used up, until the reset the refusal names',
            refusal: usedUp,
            milliseconds: (secondsUntilReset + 1) * millisecondsPerSecond,
          },
          {
            when: 'the refusal is a 429 with no request left',
            refusal: refused({
              status: 429,
              headers: [
                'X-Ratelimit-Remaining: 0',
                `X-Ratelimit-Reset: ${String(resetSeconds)}`,
              ],
            }),
            milliseconds: (secondsUntilReset + 1) * millisecondsPerSecond,
          },
          {
            when: 'GitHub says after how many seconds to ask again',
            refusal: refused({
              status: 403,
              headers: ['Retry-After: 90'],
            }),
            milliseconds: 90_000,
          },
          {
            when: 'the reset named is already past, then a minute',
            refusal: refused({
              status: 403,
              headers: [
                'X-Ratelimit-Remaining: 0',
                'X-Ratelimit-Reset: 1',
              ],
            }),
            milliseconds: 60_000,
          },
        ].map(function waitCase({
          when,
          refusal,
          milliseconds,
        }) {
          return it({
            name: `waits when ${when}, and asks again`,
            fn: async () => {
              const { got, sleeps, lines, ran } = await ask({
                answers: [
                  refusal,
                  answered,
                ],
                calls: [read],
              });
              expect(sleeps).toEqual([milliseconds]);
              expect(ran.length).toBe(2);
              expect(got[0]?.status).toBe(0);
              expect(got[0]?.stdout).toBe(JSON.stringify(recorded.run));
              expect(lines).toContain('rate limit');
            },
          });
        }),
        it({
          name: 'does not wait for a 403 that is no rate limit, such as a token without the right',
          fn: async () => {
            const { got, sleeps } = await ask({
              answers: [refused({
                status: 403,
                headers: ['X-Ratelimit-Remaining: 4000'],
              })],
              calls: [read],
            });
            expect(sleeps).toEqual([]);
            expect(got[0]?.status).toBe(1);
          },
        }),
        it({
          name: 'does not ask a read again when GitHub answers no with a status other than a rate limit',
          fn: async () => {
            const { got, ran, sleeps } = await ask({
              answers: [
                refused({
                  status: 403,
                  headers: ['X-Ratelimit-Remaining: 4000'],
                }),
              ],
              calls: [read],
            });
            expect(sleeps).toEqual([]);
            expect(ran.length).toBe(1);
            expect(got[0]?.status).toBe(1);
          },
        }),
        it({
          name: 'leaves a call that is not a request to GitHub as it is',
          fn: async () => {
            const curl: ProgramCall = {
              program: 'curl',
              args: ['--silent'],
              cwd: '/repo',
            };
            const unreachable: ProgramResult = {
              status: 1,
              stdout: '',
              stderr: 'error connecting to api.github.com',
            };
            const { got, ran } = await ask({
              answers: [
                answered,
                unreachable,
                answered,
              ],
              calls: [
                curl,
                read,
              ],
            });
            expect(ran[0]).toEqual(['--silent']);
            expect(got[0]).toEqual(answered);
            expect(got[1]?.status).toBe(0);
            // The request got no HTTP answer and was asked again after a pause.
            expect(ran.length).toBe(3);
          },
        }),
        it({
          name: 'asks a read that got no HTTP answer again with pauses that grow, until the answer comes',
          fn: async () => {
            const unreachable: ProgramResult = {
              status: 1,
              stdout: '',
              stderr: 'Post "https://api.github.com/graphql": dial tcp 140.82.121.4:443: i/o timeout',
            };
            const { got, ran, sleeps } = await ask({
              answers: [
                unreachable,
                unreachable,
                answered,
              ],
              calls: [read],
            });
            expect(ran.length).toBe(3);
            expect(sleeps.length).toBe(2);
            expect(sleeps[0]).toBeGreaterThan(0);
            expect(sleeps[1]).toBe((sleeps[0] ?? 0) * 2);
            expect(got[0]?.status).toBe(0);
            expect(got[0]?.stdout).toBe(JSON.stringify(recorded.run));
          },
        }),
        it({
          name: 'stops asking a read that got no answer at the named bound and returns its last failed answer',
          fn: async () => {
            const unreachable: ProgramResult = {
              status: 1,
              stdout: '',
              stderr: 'net/http: TLS handshake timeout',
            };
            const { got, ran, sleeps } = await ask({
              answers: Array.from({ length: 20 }, function sameFailure() {
                return unreachable;
              }),
              calls: [read],
            });
            expect(ran.length).toBeGreaterThan(2);
            expect(sleeps.length).toBe(ran.length - 1);
            for (let index = 1; index < sleeps.length; index += 1)
              expect(sleeps[index]).toBe((sleeps[index - 1] ?? 0) * 2);
            expect(got[0]).toEqual(unreachable);
          },
        }),
        ...[
          {
            method: 'POST',
            args: ['api', '--method=POST', 'repos/{owner}/{repo}/actions/runs/1/rerun-failed-jobs'],
          },
          {
            method: 'DELETE',
            args: ['api', 'repos/{owner}/{repo}/git/refs/heads/release/a', '--method=DELETE'],
          },
          {
            method: 'PATCH',
            args: ['api', 'repos/{owner}/{repo}/git/refs/heads/main', '--method=PATCH', '--raw-field=sha=abc', '--field=force=false'],
          },
        ].map(function writeCase({
          method,
          args,
        }) {
          return it({
            name: `sends a ${method} with a lost answer once and returns its failed answer unchanged`,
            fn: async () => {
              const lost: ProgramResult = {
                status: 1,
                stdout: '',
                stderr: `Post "https://api.github.com/graphql": dial tcp 140.82.121.4:443: i/o timeout`,
              };
              const write: ProgramCall = {
                program: ghProgram,
                args,
                cwd: '/repo',
              };
              const { got, ran, sleeps } = await ask({
                answers: [
                  lost,
                  answered,
                ],
                calls: [write],
              });
              expect(ran.length).toBe(1);
              expect(sleeps).toEqual([]);
              expect(got[0]).toEqual(lost);
            },
          });
        }),
      ],
    }),
  ],
});
