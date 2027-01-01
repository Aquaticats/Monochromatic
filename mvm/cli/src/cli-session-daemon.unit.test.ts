/**
 Tests of the built `mvm` executable against a stand-in `virsh` and a stand-in
 `systemd-run`: whether it starts libvirt's session daemon in a user unit of its
 own before its first `virsh` call, what it does while a unit of the same name is
 still loaded, what it falls back to when it has no user manager, and what it
 says when that fails.

 Each test has its own sandbox, so the tests run side by side.

 The case that counts how many starts fit a deadline runs the retry on a clock the
 case hands it, so the count follows from what it injected rather than from how
 fast the machine was: a whole-suite run of this package's files puts thirty of
 them on the host at once, which cost each `systemd-run` start several hundred
 milliseconds of spawning against ten alone (measured 2026-11-29, issue 6708).

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ANSWER_POLL_INTERVAL_MS,
  CAP_DENOMINATOR,
  CAP_NUMERATOR,
  CommandTimedOutError,
  MEMINFO_PATH,
  retryStartsUntil,
  SESSION_DAEMON_IDLE_TIMEOUT_SECONDS,
  SESSION_DAEMON_UNIT,
  SessionDaemonStartError,
  START_RETRY_INTERVAL_MS,
} from '../dist/final/node/index.mjs';
import {
  CLAIM_DELAY_ENV,
  STARTS_TO_MEET_ENV,
} from './fixture.fake-systemd-run.ts';
import {
  createSandbox,
  FAKE_VIRSH_PATH,
  fakeVirshEnv,
  installFakeFlatpak,
  installFakeSystemdRun,
  runCli,
  systemdRunCalls,
  writeExecutable,
} from './fixture.cli-harness.ts';
import {
  it,
  boundLongEnough,
} from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Fixtures

/**
 Domains the fake virsh lists: one managed by mvm and one that is not.
 */
const DOMAINS = [
  {
    name: 'mvm-dev',
    state: 'running',
  },
  {
    name: 'someone-elses-vm',
    state: 'shut off',
  },
];

/**
 Variable that shortens the wait for a started daemon, so a test can watch it give up.
 */
const START_TIMEOUT_ENV = 'MVM_SESSION_DAEMON_START_TIMEOUT_MS';

/**
 Milliseconds the tests let mvm wait for a daemon that never answers.
 */
const SHORT_START_TIMEOUT_MS = 800;

/**
 Milliseconds the stand-in `systemd-run` waits before it answers, so a case that
 drives the built `mvm` spends its time on the retry rather than on the wait.
 */
const CLAIM_DELAY_MS_FOR_RETRIES = 10;

/**
 Milliseconds the cases give a run that every start refuses: far below the thirty
 seconds the built `mvm` would otherwise spend before giving up, so the case ends
 in a few seconds.
 */
const RETRY_START_TIMEOUT_MS = 3_000;

/**
 Milliseconds one refused start takes on the clock the injected-clock case hands
 the retry, standing for the hundred milliseconds a real `systemd-run` returns in.
 */
const CLAIM_DELAY_MS_ON_THE_CLOCK = 100;

/**
 How many processes race for the one unit name in the case about a second starter:
 their starts are held for each other, so both arrive before either claims it.
 */
const PROCESSES_RACING_FOR_THE_UNIT = 2;

/**
 Milliseconds from one refused start to the next on that clock: the claim's own
 delay, then the round of questions that carries the clock past a whole retry
 interval, because a later attempt needs that much of the deadline left.
 */
const START_SPACING_MS_ON_THE_CLOCK = CLAIM_DELAY_MS_ON_THE_CLOCK
  + (ANSWER_POLL_INTERVAL_MS * Math.ceil(START_RETRY_INTERVAL_MS / ANSWER_POLL_INTERVAL_MS,));

/**
 How many refused starts that spacing fits inside {@link RETRY_START_TIMEOUT_MS}:
 one at once, one every spacing after it, and none once less than a whole retry
 interval is left.
 */
const STARTS_IN_THE_DEADLINE = Math.floor(
  (RETRY_START_TIMEOUT_MS - START_RETRY_INTERVAL_MS) / START_SPACING_MS_ON_THE_CLOCK,
) + 1;

/**
 Most starts a deadline can hold: one at once, then at most one each retry
 interval while a whole interval of it is left.

 @param deadlineMs - deadline the starts are made under

 @returns that count
 */
function mostStartsIn(deadlineMs: number,): number {
  return Math.floor(deadlineMs / START_RETRY_INTERVAL_MS,) + 1;
}

/**
 How many starts the clock case refuses before the last one is held until the
 deadline cuts it off.
 */
const REFUSALS_BEFORE_THE_CUT_OFF = 2;

/**
 Derives the cap mvm must give the unit from this machine's own total memory and
 the decided fraction, the test's own way, so the cap is checked against the
 machine rather than against mvm's reader.

 @returns Cap in the form systemd's `MemoryMax=` reads

 @example
 ```ts
 await hostMemoryMax(); // => '47364M' on this machine
 ```
 */
async function hostMemoryMax(): Promise<string> {
  /**
   Content of this machine's memory file.
   */
  const text = await readFile(
    MEMINFO_PATH,
    'utf8',
  );
  /**
   The `MemTotal` line of that file, read without any mvm code.
   */
  const totalLine = text
    .split('\n',)
    .find(function isTotal(line,) {
      return line.startsWith('MemTotal:',);
    },);
  /**
   Its number of kibibytes, from the field after the key.
   */
  const kib = Number(totalLine
    ?.slice('MemTotal:'.length,)
    .trim()
    .split(' ',)[0],);
  /**
   The fraction of that total the cap covers, in kibibytes.
   */
  const capKib = (kib * CAP_NUMERATOR) / CAP_DENOMINATOR;
  return `${String(Math.floor(capKib / 1_024,),)}M`;
}

/**
 The cap the decided fraction of this machine's total memory gives, which the
 unit's cap must equal.
 */
const MEMORY_MAX = await hostMemoryMax();

/**
 Arguments the stand-in `systemd-run` must receive before the daemon command.

 @param daemon - Command that runs `virtqemud`, then its own arguments

 @returns Every argument after the executable name

 @example
 ```ts
 daemonStartArgs({ daemon: ['virtqemud'] }); // => ['--user', '--unit=mvm-libvirt-session', ..., 'virtqemud', '--timeout=120']
 ```
 */
function daemonStartArgs({ daemon, }: { readonly daemon: readonly string[]; },): readonly string[] {
  return [
    '--user',
    `--unit=${SESSION_DAEMON_UNIT}`,
    '--collect',
    '--expand-environment=no',
    `--property=MemoryMax=${MEMORY_MAX}`,
    '--property=OOMPolicy=continue',
    '--property=ExitType=cgroup',
    ...daemon,
    `--timeout=${String(SESSION_DAEMON_IDLE_TIMEOUT_SECONDS,)}`,
  ];
}

/**
 Command the fake virsh's own path becomes when mvm turns it into the daemon command.
 */
const DERIVED_DAEMON = [
  STAND_IN_RUNTIME,
  join(
    import.meta.dirname,
    'fixture.fake-virtqemud.ts',
  ),
];

//endregion Fixtures

await describe({
  name: 'mvm and libvirt\'s session daemon',
  children: [
    //region Starting the daemon

    it({
      name: 'starts the daemon in the user unit mvm-libvirt-session when none answers',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        const result = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        const starts = await systemdRunCalls(sandbox,);
        expect(starts,).toHaveLength(1,);
        expect(starts[0]?.accepted,).toBe(true,);
        expect(starts[0]?.args,).toEqual(daemonStartArgs({ daemon: DERIVED_DAEMON, },),);
      },
    },),

    it({
      name: 'caps the unit at the decided fraction of this machine\'s total memory',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        const starts = await systemdRunCalls(sandbox,);
        expect(starts[0]?.args,).toContain(`--property=MemoryMax=${MEMORY_MAX}`,);
      },
    },),

    it({
      name: 'starts nothing when a session daemon already answers',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: DOMAINS, },);
        await installFakeSystemdRun({ sandbox, },);
        const result = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        expect(await systemdRunCalls(sandbox,),).toHaveLength(0,);
        // The first call asks whether a daemon answers; the second is the listing. Both ask the same question of libvirt.
        expect(await sandbox.calls(),).toEqual([
          [
            '--connect',
            'qemu:///session',
            'list',
            '--all',
          ],
          [
            '--connect',
            'qemu:///session',
            'list',
            '--all',
          ],
        ],);
      },
    },),

    it({
      name: 'starts one unit when two processes find no daemon at the same time',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        /**
         Variables of both runs: the stand-in `systemd-run` holds each start until
         both have arrived, so the two processes are rivals however long the host
         takes to bring one of them up.
         */
        const env = {
          ...fakeVirshEnv(sandbox,),
          [STARTS_TO_MEET_ENV]: String(PROCESSES_RACING_FOR_THE_UNIT,),
        };
        const [first, second,] = await Promise.all([
          runCli({
            args: [
              '--verbose',
              'list',
            ],
            env,
            sandbox,
          },),
          runCli({
            args: [
              '--verbose',
              'list',
            ],
            env,
            sandbox,
          },),
        ],);
        expect(first.exitCode,).toBe(0,);
        expect(second.exitCode,).toBe(0,);
        // The one that lost the unit name says so and waits, rather than exiting or starting a second unit.
        const losers = [
          first,
          second,
        ].filter(function waited(result,) {
          return result.stderr
            .includes('is still loaded; retrying the start while it stays loaded',);
        },);
        expect(losers,).toHaveLength(1,);
      },
    },),

    it({
      name: 'runs the Flatpak\'s virtqemud in the unit when virsh runs inside the Flatpak',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeFlatpak(sandbox,);
        await installFakeSystemdRun({ sandbox, },);
        const result = await runCli({
          args: ['list',],
          env: { MVM_FAKE_VIRSH_DIR: sandbox.state, },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const starts = await systemdRunCalls(sandbox,);
        expect(starts[0]?.args,).toEqual(daemonStartArgs({
          daemon: [
            'flatpak',
            'run',
            '--command=virtqemud',
            'org.virt_manager.virt-manager',
          ],
        },),);
      },
    },),

    it({
      name: 'takes the daemon command from MVM_VIRTQEMUD_COMMAND when it is set',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        const result = await runCli({
          args: ['list',],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_VIRTQEMUD_COMMAND: JSON.stringify([
              '/opt/libvirt/sbin/virtqemud-wrapper',
              '--verbose',
            ],),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const starts = await systemdRunCalls(sandbox,);
        expect(starts[0]?.args,).toEqual(daemonStartArgs({
          daemon: [
            '/opt/libvirt/sbin/virtqemud-wrapper',
            '--verbose',
          ],
        },),);
      },
    },),
    it({
      name: 'hands a braced name, a whole bare name and a double dollar in the daemon command to systemd-run unchanged, with the expansion switched off in front of them',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        /**
         The three forms `systemd-run` reads as a grammar of its own, each a whole word of the daemon command.
         */
        const forms = [`\${NAME}`, '$NAME', '$',];
        const result = await runCli({
          args: ['list',],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_VIRTQEMUD_COMMAND: JSON.stringify(['/opt/virtqemud', ...forms,],),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const starts = await systemdRunCalls(sandbox,);
        /**
         Every argument the stand-in was given after its own program name, empty when it was never started.
         */
        const args = starts[0]?.args ?? [];
        expect(args,).toContain('--expand-environment=no',);
        expect(args.indexOf('--expand-environment=no',),).toBeLessThan(args.indexOf('/opt/virtqemud',),);
        expect(args.slice(args.indexOf('/opt/virtqemud',) + 1, args.indexOf('/opt/virtqemud',) + 1 + forms.length,),).toEqual([...forms,],);
      },
    },),

    //endregion Starting the daemon

    //region Starting it again

    it({
      name: 'starts the unit again when the daemon exits between two virsh calls',
      fn: async () => {
        await using sandbox = await createSandbox({
          daemonStopsAfterDomainCall: true,
          domains: [
            {
              name: 'mvm-dev',
              state: 'running',
            },
          ],
          sessionDaemon: 'absent',
        },);
        await installFakeSystemdRun({ sandbox, },);
        const result = await runCli({
          args: [
            'destroy',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const starts = await systemdRunCalls(sandbox,);
        expect(
          starts.filter(function claimed(call,) {
            return call.accepted;
          },),
        ).toHaveLength(2,);
        // The failed call is repeated once the daemon is back, not handed to virsh to start on demand.
        expect(
          (await sandbox.calls()).filter(function isUndefine(call,) {
            return call.includes('undefine',);
          },),
        ).toHaveLength(2,);
      },
    },),

    it({
      name: 'waits for a unit name that is still loaded and starts it again',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: DOMAINS,
          sessionDaemon: 'absent',
        },);
        // The first start finds the name of a unit that is still going away; the second finds it free.
        await installFakeSystemdRun({
          outcomes: [
            'refused',
            'accepted',
          ],
          sandbox,
        },);
        const result = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        const starts = await systemdRunCalls(sandbox,);
        expect(starts,).toHaveLength(2,);
        expect(starts[0]?.accepted,).toBe(false,);
        expect(starts[1]?.accepted,).toBe(true,);
      },
    },),

    it({
      name: 'retries the start every retry interval until its deadline, on a clock the case hands it',
      fn: async () => {
        /**
         The clock the retry reads, in milliseconds since it began.
         */
        const clock = { nowMs: 0, };
        /**
         Milliseconds left of the deadline each start attempt was handed, in the order they ran.
         */
        const budgetsMs: number[] = [];
        /**
         What ended the retry.
         */
        const outcome = await retryStartsUntil({
          deadlineMs: RETRY_START_TIMEOUT_MS,
          players: {
            answers() {
              return Promise.resolve(false,);
            },
            now() {
              return clock.nowMs;
            },
            async start({ remainingMs, },) {
              budgetsMs.push(remainingMs,);
              clock.nowMs += CLAIM_DELAY_MS_ON_THE_CLOCK;
              return { state: 'already-loaded', } as const;
            },
            waitFor(milliseconds,) {
              clock.nowMs += milliseconds;
              return Promise.resolve();
            },
          },
        },);
        // Every attempt was refused, and the deadline, not an answer, is what ended the retry.
        expect(outcome,).toEqual({
          lastStartRefused: true,
          state: 'deadline',
        },);
        expect(clock.nowMs,).toBeGreaterThanOrEqual(RETRY_START_TIMEOUT_MS,);
        /**
         The smallest budget a later attempt was handed.
         */
        const smallestLaterBudgetMs = Math.min(...budgetsMs.slice(1,),);
        // A later attempt is never handed a budget too small to start anything and report its own timeout.
        expect(smallestLaterBudgetMs,).toBeGreaterThanOrEqual(START_RETRY_INTERVAL_MS,);
        // One start at once with the whole deadline, then one every spacing this case's own clock and claim make, and no more.
        expect(budgetsMs[0],).toBe(RETRY_START_TIMEOUT_MS,);
        expect(budgetsMs,).toHaveLength(STARTS_IN_THE_DEADLINE,);
      },
    },),

    it({
      name: 'tells the last start that the attempts before it were refused, so a deadline cut-off keeps the loaded-name help',
      fn: async () => {
        /**
         The clock the retry reads, in milliseconds since it began.
         */
        const clock = { nowMs: 0, };
        /**
         Whether each attempt was told the attempts before it were refused, in order.
         */
        const refusedBefore: boolean[] = [];
        /**
         What the last start threw when the deadline cut it off.
         */
        let caught: unknown;
        try {
          await retryStartsUntil({
            deadlineMs: RETRY_START_TIMEOUT_MS,
            players: {
              answers() {
                return Promise.resolve(false,);
              },
              now() {
                return clock.nowMs;
              },
              start({ remainingMs, }, earlierStarts,) {
                refusedBefore.push(earlierStarts.lastStartRefused,);
                if (refusedBefore.length <= REFUSALS_BEFORE_THE_CUT_OFF) {
                  clock.nowMs += CLAIM_DELAY_MS_ON_THE_CLOCK;
                  return Promise.resolve({ state: 'already-loaded', } as const);
                }
                // The last start is held until the deadline cuts it off: the clock reaches the deadline and it times out.
                clock.nowMs = RETRY_START_TIMEOUT_MS;
                throw new SessionDaemonStartError({
                  cause: new CommandTimedOutError({
                    commandLine: 'systemd-run',
                    deadlineMs: remainingMs,
                  },),
                  startCommandLine: 'systemd-run',
                  unitStillLoaded: earlierStarts.lastStartRefused,
                  virsh: {
                    argv: ['virsh',],
                    origin: 'path',
                  },
                },);
              },
              waitFor(milliseconds,) {
                clock.nowMs += milliseconds;
                return Promise.resolve();
              },
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(refusedBefore[0],).toBe(false,);
        expect(refusedBefore.slice(1,),).toEqual(
          Array.from(
            { length: REFUSALS_BEFORE_THE_CUT_OFF, },
            function refused(_,) {
              return true;
            },
          ),
        );
        expect(caught,).toBeInstanceOf(SessionDaemonStartError,);
        expect((caught as SessionDaemonStartError).unitStillLoaded,).toBe(true,);
        expect((caught as Error).message,).toContain('still loaded every time mvm tried to start it',);
        expect((caught as Error).message,).toContain('Command did not finish within',);
      },
    },),

    it({
      name: 'keeps the loaded-name help beside the start timeout when the deadline cuts off a later start',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: RETRY_START_TIMEOUT_MS,
          reached: async function judged(deadlineMs,) {
            await using sandbox = await createSandbox({
              domains: DOMAINS,
              sessionDaemon: 'absent',
            },);
            // The first start is refused; the second waits past the deadline, which stops it.
            await installFakeSystemdRun({
              outcomes: [
                'refused',
                'held',
              ],
              sandbox,
            },);
            const result = await runCli({
              args: ['list',],
              env: {
                ...fakeVirshEnv(sandbox,),
                [CLAIM_DELAY_ENV]: String(CLAIM_DELAY_MS_FOR_RETRIES,),
                [START_TIMEOUT_ENV]: String(deadlineMs,),
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            const starts = await systemdRunCalls(sandbox,);
            // The case needs the held start made after the refused one.
            if (starts.length < 2)
              return false;
            // One refusal, then the held start, and nothing accepted.
            expect(starts,).toHaveLength(2,);
            expect(
              starts.every(function refused(call,) {
                return !call.accepted;
              },),
            ).toBe(true,);
            expect(result.stderr,).toContain('still loaded every time mvm tried to start it',);
            expect(result.stderr,).toContain(`systemctl --user reset-failed ${SESSION_DAEMON_UNIT}.service`,);
            expect(result.stderr,).toContain('Command did not finish within',);
            return true;
          },
        },);
      },
    },),

    it({
      name: 'says the unit name stayed loaded and names the remedy when its deadline ends with every start refused',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: RETRY_START_TIMEOUT_MS,
          reached: async function judged(deadlineMs,) {
            await using sandbox = await createSandbox({
              domains: DOMAINS,
              sessionDaemon: 'absent',
            },);
            // Every attempt the built mvm makes inside the shortened deadline finds the name of a unit still loaded.
            await installFakeSystemdRun({
              outcomes: Array.from(
                { length: mostStartsIn(deadlineMs,), },
                function refused(_,) {
                  return 'refused' as const;
                },
              ),
              sandbox,
            },);
            const result = await runCli({
              args: ['list',],
              env: {
                ...fakeVirshEnv(sandbox,),
                [CLAIM_DELAY_ENV]: String(CLAIM_DELAY_MS_FOR_RETRIES,),
                [START_TIMEOUT_ENV]: String(deadlineMs,),
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            const starts = await systemdRunCalls(sandbox,);
            // The case needs at least one start to have been refused.
            if (starts.length === 0)
              return false;
            // Every start the built mvm made in this run was refused, however many the host's speed let it make.
            expect(
              starts.every(function refused(call,) {
                return !call.accepted;
              },),
            ).toBe(true,);
            expect(result.stderr,).toContain('still loaded every time mvm tried to start it',);
            expect(result.stderr,).toContain(`systemctl --user reset-failed ${SESSION_DAEMON_UNIT}.service`,);
            return true;
          },
        },);
      },
    },),

    //endregion Starting it again

    //region What it says when the daemon does not come up

    it({
      name: 'names the unit and its journal when the started daemon never answers',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: SHORT_START_TIMEOUT_MS,
          reached: async function judged(deadlineMs,) {
            await using sandbox = await createSandbox({ sessionDaemon: 'never', },);
            await installFakeSystemdRun({ sandbox, },);
            const result = await runCli({
              args: ['list',],
              env: {
                ...fakeVirshEnv(sandbox,),
                [START_TIMEOUT_ENV]: String(deadlineMs,),
              },
              sandbox,
            },);
            // The case needs the start accepted, so it is the answer that never comes.
            if (!(await systemdRunCalls(sandbox,)).some(function started(call,) {
              return call.accepted;
            },))
              return false;
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain(`mvm-libvirt-session.service`,);
            expect(result.stderr,).toContain(`journalctl --user-unit=${SESSION_DAEMON_UNIT}.service`,);
            expect(result.stderr,).toContain(`systemctl --user status ${SESSION_DAEMON_UNIT}.service`,);
            expect(result.stderr,).toContain('virtqemud --verbose',);
            return true;
          },
        },);
      },
    },),

    //endregion What it says when the daemon does not come up

    //region What it says when it cannot tell what the daemon command is

    it({
      name: 'says how to name the daemon command when nothing in the virsh command says virsh',
      fn: async () => {
        await using sandbox = await createSandbox({ sessionDaemon: 'absent', },);
        // A systemd-run that exists is what makes the daemon command matter; without one mvm falls back instead.
        await installFakeSystemdRun({ sandbox, },);
        await writeExecutable({
          body: [
            `process.env.MVM_FAKE_VIRSH_DIR = ${JSON.stringify(
              sandbox.state,
            )};`,
            `import(${JSON.stringify(
              pathToFileURL(FAKE_VIRSH_PATH,)
                .href,
            )});`,
          ].join('\n',),
          name: 'vm-host-client',
          sandbox,
        },);
        const result = await runCli({
          args: ['list',],
          env: {
            MVM_VIRSH_COMMAND: JSON.stringify([
              join(
                sandbox.bin,
                'vm-host-client',
              ),
            ],),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('mvm cannot tell which command runs libvirt\'s session daemon',);
        expect(result.stderr,).toContain('MVM_VIRTQEMUD_COMMAND',);
        expect(result.stderr,).toContain(`in bash, zsh and fish, or $env:MVM_VIRTQEMUD_COMMAND = '["virtqemud"]' in pwsh`,);
      },
    },),

    //endregion What it says when it cannot tell what the daemon command is
  ],
},);
