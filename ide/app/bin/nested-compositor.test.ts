/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the version reader behind demandCurrentCompositor and of how a check ends a session.
// What: each expected value is what the previous regular expression `(\d+)\.(\d+)\.(\d+)` returned for the same text;
// an exhaustive comparison against that expression over every string up to eight characters of a six-symbol
// alphabet found no difference when the reader was replaced.
// Why: the `--version` line decides whether a check may open a window on the desktop, so a misread version must not pass.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import {
  endSession,
  endedWithin,
  NO_VERSION,
  readVersion,
  sweepSessionLeftovers
} from './nested-compositor.ts';

/// A promise that never settles, standing for a compositor that ignores its quit request.
const never = (): Promise<unknown> => new Promise<unknown>(() => {});

/// A signal log, so a test can see which signals a session was ended with.
const signals = (): { sent: NodeJS.Signals[]; kill: (signal: NodeJS.Signals) => void } => {
  const sent: NodeJS.Signals[] = [];
  return {
    sent,
    kill: (signal: NodeJS.Signals): void => {
      sent.push(signal);
    },
  };
};

void test(
  'reads the version line the compositor prints',
  () => {
    assert.deepEqual(
      readVersion('monochromatic-nested-wayland-session 0.6.0\n'),
      [
        0,
        6,
        0
      ]
    );
  }
);

void test(
  'ignores a suffix after the patch number',
  () => {
    assert.deepEqual(
      readVersion('x 0.6.1-rc.1'),
      [
        0,
        6,
        1
      ]
    );
    assert.deepEqual(
      readVersion('v10.20.30+build5'),
      [
        10,
        20,
        30
      ]
    );
  }
);

void test(
  'keeps the first three fields when a fourth follows',
  () => {
    assert.deepEqual(
      readVersion('1.2.3.4'),
      [
        1,
        2,
        3
      ]
    );
    assert.deepEqual(
      readVersion('9.1.2.3'),
      [
        9,
        1,
        2
      ]
    );
  }
);

void test(
  'reads leading zeros as numbers',
  () => {
    assert.deepEqual(
      readVersion('01.02.3'),
      [
        1,
        2,
        3
      ]
    );
  }
);

void test(
  'resumes after a failed candidate',
  () => {
    assert.deepEqual(
      readVersion('12.3 4.5.6'),
      [
        4,
        5,
        6
      ]
    );
    assert.deepEqual(
      readVersion('1.2.x 3.4.5'),
      [
        3,
        4,
        5
      ]
    );
  }
);

void test(
  'returns NO_VERSION when no three fields exist',
  () => {
    assert.equal(
      readVersion(''),
      NO_VERSION
    );
    assert.equal(
      readVersion('garbage'),
      NO_VERSION
    );
    assert.equal(
      readVersion('1.2'),
      NO_VERSION
    );
    assert.equal(
      readVersion('1..2.3'),
      NO_VERSION
    );
    assert.equal(
      readVersion('..'),
      NO_VERSION
    );
  }
);

void test(
  'accepts only ASCII digits',
  () => {
    assert.equal(
      readVersion('١.٢.٣'),
      NO_VERSION
    );
  }
);

void test(
  'a session that has ended is seen as ended at once',
  async () => {
    assert.equal(await endedWithin({ exited: Promise.resolve(), ms: 60_000 }), true);
  }
);

void test(
  'a session that has ended leaves no clock running, so the program that asked can end too',
  async () => {
    const clocks = (): number => process.getActiveResourcesInfo().filter((resource) => resource === 'Timeout').length;
    const before = clocks();
    assert.equal(await endedWithin({ exited: Promise.resolve(), ms: 60_000 }), true);
    assert.equal(clocks(), before);
  }
);

void test(
  'a session that never ends is not seen as ended',
  async () => {
    assert.equal(await endedWithin({ exited: never(), ms: 1 }), false);
  }
);

void test(
  'a session that ignores its quit request is killed after the patience',
  async () => {
    const log = signals();
    await endSession({
      ask: async () => 'ok',
      exited: never(),
      kill: log.kill,
      patienceMs: 1
    });
    assert.deepEqual(log.sent, ['SIGKILL'], 'the session was asked to quit and then killed');
  }
);

void test(
  'a session that ends after its quit request is not killed',
  async () => {
    const log = signals();
    await endSession({
      ask: async () => 'ok',
      exited: Promise.resolve(),
      kill: log.kill,
      patienceMs: 60_000
    });
    assert.deepEqual(log.sent, [], 'a session that ended is left alone');
  }
);

void test(
  'a session that cannot be asked to quit is stopped by a signal first',
  async () => {
    const log = signals();
    await endSession({
      ask: async () => {
        throw new Error('the compositor closed the control connection without replying to quit');
      },
      exited: never(),
      kill: log.kill,
      patienceMs: 1
    });
    assert.deepEqual(log.sent, ['SIGTERM', 'SIGKILL'], 'the failed request falls back to a signal');
  }
);

// A disposable runtime directory, project, and process standing for a session that was stopped by a signal.
const leftoverSession = async () => {
  // The scratch folder agents use, which a machine that never ran one, such as a hosted runner, does not have yet.
  const scratch = join(homedir(), 'temp', 'agent');
  mkdirSync(scratch, { recursive: true, mode: 0o700 });
  const root = mkdtempSync(join(scratch, 'ide-sweep-test-'));
  const runtimeDirectory = join(root, 'run');
  mkdirSync(runtimeDirectory);
  const project = join(root, 'project');
  mkdirSync(project);
  const compositorProcess = 2_000_000_000;
  const busDirectory = join(runtimeDirectory, `monochromatic-nested-wayland-session-${  String(compositorProcess)  }-0`);
  mkdirSync(busDirectory);
  writeFileSync(join(busDirectory, 'bus.conf'), '');
  const stay = 'setInterval(() => {}, 1000)';
  const application = spawn(process.execPath, ['-e', stay, project], { stdio: 'ignore' });
  const bus = spawn(process.execPath, ['-e', stay, join(busDirectory, 'bus')], { stdio: 'ignore' });
  await Promise.all([once(application, 'spawn'), once(bus, 'spawn')]);
  return { root, runtimeDirectory, project, compositorProcess, busDirectory, application, bus };
};

// Wait for a child's exit with a deadline, so a failed sweep fails the test instead of hanging.
const exitsWithin = async (children: ReturnType<typeof spawn>[]): Promise<void> => {
  const timer: { current?: ReturnType<typeof setTimeout> } = {};
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        if (timer.current !== undefined) clearTimeout(timer.current);
  
      }
    };

    await Promise.race([
      Promise.all(children.map(child => (child.exitCode === null) && (child.signalCode === null) ? once(child, 'exit') : Promise.resolve())),
      new Promise<never>((_resolve, reject) => { timer.current = setTimeout(() => reject(new Error('a leftover process survived the sweep')), 5_000); }),
    ]);
  
  }
};

void test('the session sweep removes the bus directory and stops the hosted application and bus daemon', async () => {
  const session = await leftoverSession();
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        for (const child of [session.application, session.bus]) if ((child.exitCode === null) && (child.signalCode === null)) child.kill('SIGKILL');
        rmSync(session.root, { recursive: true, force: true });
  
      }
    };

    const found = await sweepSessionLeftovers({
      compositorProcess: session.compositorProcess,
      application: realpathSync(process.execPath),
      project: session.project,
      runtimeDirectory: session.runtimeDirectory,
    });
    assert.ok(found.length >= 2, 'the sweep names what it stopped');
    await exitsWithin([session.application, session.bus]);
    assert.equal(existsSync(session.busDirectory), false, 'the private bus directory is removed');
  
  }
});

void test('ending a session sweeps the leftovers it leaves when a signal had to stop it', async () => {
  const session = await leftoverSession();
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        for (const child of [session.application, session.bus]) if ((child.exitCode === null) && (child.signalCode === null)) child.kill('SIGKILL');
        rmSync(session.root, { recursive: true, force: true });
  
      }
    };

    await endSession({
      ask: async () => 'ok',
      exited: Promise.resolve(),
      kill: () => undefined,
      leftovers: {
        compositorProcess: session.compositorProcess,
        application: realpathSync(process.execPath),
        project: session.project,
        runtimeDirectory: session.runtimeDirectory,
      },
    });
    await exitsWithin([session.application, session.bus]);
    assert.equal(existsSync(session.busDirectory), false, 'the private bus directory is removed');
  
  }
});

void test('the compositor-driving scripts pass their session leftovers to the sweep', () => {
  const scripts = [
    '../bin/inspect-cadence.ts',
    '../bin/inspect-idle-cost.session-and-wait.ts',
    '../bin/inspect-watch-limit.session.ts',
    '../design/capture-shared.ts',
  ];
  for (const script of scripts) {
    const text = readFileSync(new URL(script, import.meta.url), 'utf8');
    assert.ok(text.includes('endSession('), `${script} does not end its session through endSession`);
    assert.ok(text.includes('leftovers'), `${script} does not hand its leftovers to the sweep`);
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
