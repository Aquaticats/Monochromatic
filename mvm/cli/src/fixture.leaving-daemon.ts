/**
 A stand-in session daemon that leaves between two steps of a built `mvm` run,
 as one that reached its idle timeout does, and comes back when `mvm` starts its
 unit again.

 The daemon's listener is a socket in the test process. A stand-in tool that
 reaches the armed step writes a request and stays running until the test process
 has closed that listener, so the daemon is gone before `mvm` takes its next
 step, however fast the machine is. The stand-in `systemd-run` asks the same way
 for the listener to be bound again. Nothing here talks to a real daemon.

 @module
 */

import {
  link,
  readdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { SESSION_DAEMON_UNIT, } from '../dist/final/node/index.mjs';
import {
  FAKE_VIRSH_PATH,
  fakeVirshEnv,
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';
import {
  CLAIM_DELAY_ENV,
  SESSION_DAEMON_UNIT_MARKER,
  systemdRunBody,
} from './fixture.fake-systemd-run.ts';
import {
  fixtureSocketListing,
  fixtureUnitProperties,
} from './fixture.session-listener.ts';
import { LAST_RESORT_MS, } from './fixture.test-limits-values.ts';
import {
  listenThatCloses,
  type ListenerThatCloses,
} from './fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Names

/**
 Step of an `mvm` run after which, or before which, the daemon leaves.

 - `after-the-question`: after `virsh list --all` answered mvm's question
 - `before-ss`: after mvm pinned the socket, before `ss` lists it
 - `after-ss`: after `ss` named the listener, before the unit is asked
 - `before-peer`: before the kernel is asked for the peer process
 - `at-define`: after mvm proved the listener, before `virsh define` connects
 */
export type LeavingStep = 'after-the-question' | 'after-ss' | 'at-define' | 'before-peer' | 'before-ss';

/**
 How the daemon leaves: `exits` removes its socket as a clean exit does, and
 `killed` leaves the socket file with no listener behind it.
 */
export type LeavingManner = 'exits' | 'killed';

/**
 File a stand-in writes to ask the test process for something.
 */
const REQUEST_FILE = 'daemon-request';

/**
 File the test process writes once it did what was asked.
 */
const DONE_FILE = 'daemon-request-done';

/**
 File that stands while the daemon is gone.
 */
const GONE_FILE = 'daemon-gone';

/**
 File naming the step at which the daemon still has to leave.
 */
const ARMED_FILE = 'daemon-leaves-at';

/**
 Milliseconds between two looks for a request, and between two looks of a waiting stand-in.
 */
const LOOK_INTERVAL_MS = 10;

//endregion Names

//region Stand-in programs

/**
 Program text shared by the stand-ins: `gone()`, and `ask(what)`, which waits
 until the test process has answered. A stand-in the test process never answers,
 such as one left behind by a test file that was ended, ends itself.

 @param state - directory the requests are written in

 @param answerWithinMs - how long a stand-in waits for its answer

 @returns lines to put ahead of a stand-in's own program

 @example
 ```ts
 const program = [stepStandInPreamble({ state, },), "daemon.ask('leave');",].join('\n',);
 ```
 */
export function stepStandInPreamble({
  state,
  answerWithinMs = LAST_RESORT_MS,
}: {
  readonly state: string;
  readonly answerWithinMs?: number;
},): string {
  return [
    'const daemon = (() => {',
    '  const fs = require(\'node:fs\');',
    `  const at = (name) => require('node:path').join(${JSON.stringify(state,)}, name);`,
    '  return {',
    `    gone: () => fs.existsSync(at(${JSON.stringify(GONE_FILE,)})),`,
    `    armed: (step) => fs.existsSync(at(${JSON.stringify(ARMED_FILE,)})) && fs.readFileSync(at(${JSON.stringify(ARMED_FILE,)}), 'utf8') === step,`,
    '    ask: (what) => {',
    `      fs.writeFileSync(at(${JSON.stringify(`${REQUEST_FILE}.tmp`,)}), what);`,
    `      fs.renameSync(at(${JSON.stringify(`${REQUEST_FILE}.tmp`,)}), at(${JSON.stringify(REQUEST_FILE,)}));`,
    '      // A blocking wait, not a busy loop: the stand-in adds no host load while it waits.',
    `      const deadline = Date.now() + ${String(answerWithinMs,)};`,
    `      while (!fs.existsSync(at(${JSON.stringify(DONE_FILE,)}))) {`,
    '        if (Date.now() >= deadline) {',
    `          process.stderr.write('the test never answered a stand-in that asked for ' + what + '\\n');`,
    '          process.exit(1);',
    '        }',
    `        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ${String(LOOK_INTERVAL_MS,)});`,
    '      }',
    `      fs.unlinkSync(at(${JSON.stringify(DONE_FILE,)}));`,
    '    },',
    '  };',
    '})();',
  ].join('\n',);
}

/**
 Stand-in `virsh`: the fake virsh, with the daemon leaving around the call that
 the armed step names.

 @param state - directory the requests are written in

 @returns program text
 */
function virshBody(state: string,): string {
  return [
    stepStandInPreamble({ state, },),
    'const { spawnSync } = require(\'node:child_process\');',
    'const args = process.argv.slice(2);',
    'const operation = args.slice(2).join(\' \');',
    'if (args[2] === \'define\' && daemon.armed(\'at-define\')) {',
    '  daemon.ask(\'leave\');',
    String.raw`  process.stderr.write('error: failed to connect to the hypervisor\nerror: Failed to connect socket: Connection refused\n');`,
    '  process.exit(1);',
    '}',
    `const answer = spawnSync(${JSON.stringify(STAND_IN_RUNTIME)}, [${JSON.stringify(FAKE_VIRSH_PATH,)}, ...args], { stdio: 'inherit' });`,
    'if (operation === \'list --all\' && daemon.armed(\'after-the-question\')) daemon.ask(\'leave\');',
    'process.exitCode = answer.status ?? 1;',
  ].join('\n',);
}

/**
 Stand-in `ss`, `systemctl`, `systemd-run` and `python3`, which see the daemon
 gone and ask for it to leave or to come back.

 @param python3 - the host's python3, which the stand-in of that name runs

 @param state - directory the requests are written in

 @returns program text by executable name
 */
function toolBodies({
  python3,
  state,
}: {
  readonly python3: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    python3: [
      stepStandInPreamble({ state, },),
      'if (daemon.armed(\'before-peer\')) daemon.ask(\'leave\');',
      'const { spawnSync } = require(\'node:child_process\');',
      `process.exitCode = spawnSync(${JSON.stringify(python3,)}, process.argv.slice(2), { stdio: 'inherit' }).status ?? 1;`,
    ].join('\n',),
    ss: [
      stepStandInPreamble({ state, },),
      'if (daemon.armed(\'before-ss\')) daemon.ask(\'leave\');',
      // Real `ss` prints no row for a socket nothing listens on.
      'if (!daemon.gone()) {',
      fixtureSocketListing,
      '}',
      'if (daemon.armed(\'after-ss\')) daemon.ask(\'leave\');',
    ].join('\n',),
    systemctl: [
      stepStandInPreamble({ state, },),
      'if (daemon.gone()) {',
      String.raw`  console.log('ActiveState=inactive\nMainPID=0\nControlGroup=');`,
      '}',
      'else {',
      fixtureUnitProperties,
      '}',
    ].join('\n',),
    'systemd-run': [
      stepStandInPreamble({ state, },),
      'if (!process.argv.includes(\'--version\')) daemon.ask(\'start\');',
      systemdRunBody({ sessionDaemonUnit: SESSION_DAEMON_UNIT, },),
    ].join('\n',),
  };
}

//endregion Stand-in programs

//region The daemon

/**
 A daemon that answers when built and leaves at one step.
 */
export type LeavingDaemon = AsyncDisposable & {
  /**
   Variables of an `mvm` run against this daemon.
   */
  readonly env: Readonly<Record<string, string>>;
};

/**
 Closes a listener the way the daemon leaves.

 @param manner - whether the socket file goes with it

 @param path - path the listener is bound at

 @param server - listener to close, whose connections are dropped as a process that ends drops them
 */
async function close({
  manner,
  path,
  server,
}: {
  readonly manner: LeavingManner;
  readonly path: string;
  readonly server: ListenerThatCloses;
},): Promise<void> {
  /**
   Second name of the socket file; closing a listener removes the bound name only.
   */
  const kept = `${path}.kept`;
  if (manner === 'killed')
    await link(
      path,
      kept,
    );
  await server.close();
  if (manner === 'killed')
    await rename(
      kept,
      path,
    );
}

/**
 Puts a daemon on the sandbox that leaves at one step.

 @param leaves - how many times it leaves, however often it is started again

 @param manner - how it leaves

 @param python3 - the host's python3, for the peer question

 @param sandbox - sandbox whose socket, unit and tools this daemon takes over

 @param step - where in the run it leaves, or omitted for a daemon that stays

 @returns daemon closed when its scope ends

 @example
 ```ts
 await using daemon = await leavingDaemon({ sandbox, step: 'before-ss', python3: '/usr/bin/python3', });
 ```
 */
export async function leavingDaemon({
  leaves = 1,
  manner = 'exits',
  python3,
  sandbox,
  step,
}: {
  readonly leaves?: number;
  readonly manner?: LeavingManner;
  readonly python3: string;
  readonly sandbox: Sandbox;
  readonly step?: LeavingStep;
},): Promise<LeavingDaemon> {
  /**
   Socket libvirt normally opens, under the sandbox's runtime directory.
   */
  const path = join(
    sandbox.home,
    'libvirt',
    'virtqemud-sock',
  );
  /**
   What stands for the started unit in the fake virsh's eyes.
   */
  const marker = join(
    sandbox.state,
    SESSION_DAEMON_UNIT_MARKER,
  );
  await rm(path,);
  /**
   The listener now, absent while the daemon is gone, and the departures left.
   */
  const now: {
    left: number;
    server?: ListenerThatCloses;
  } = {
    left: leaves,
    server: await listenThatCloses(path,),
  };
  await writeFile(
    marker,
    '',
  );
  if (step !== undefined)
    await writeFile(
      join(
        sandbox.state,
        ARMED_FILE,
      ),
      step,
    );
  /**
   Stand-ins by the executable name each is installed under.
   */
  const bodies: Readonly<Record<string, string>> = {
    virsh: virshBody(sandbox.state,),
    ...toolBodies({
      python3,
      state: sandbox.state,
    },),
  };
  await Promise.all(Object.keys(bodies,)
    .map(async function install(name,) {
      await writeExecutable({
        body: bodies[name] ?? '',
        name,
        sandbox,
      },);
    },),);

  /**
   Does what a waiting stand-in asked for, then lets it go on.
   */
  async function answer(): Promise<void> {
    if (!(await readdir(sandbox.state,)).includes(REQUEST_FILE,))
      return;
    /**
     What was asked, taken so it is answered once.
     */
    const what = await readFile(
      join(
        sandbox.state,
        REQUEST_FILE,
      ),
      'utf8',
    );
    await rm(join(
      sandbox.state,
      REQUEST_FILE,
    ),);
    if ((what === 'leave') && (now.server !== undefined)) {
      await close({
        manner,
        path,
        server: now.server,
      },);
      delete now.server;
      await rm(marker,);
      await writeFile(
        join(
          sandbox.state,
          GONE_FILE,
        ),
        '',
      );
      now.left -= 1;
      if (now.left === 0)
        await rm(join(
          sandbox.state,
          ARMED_FILE,
        ),);
    }
    if ((what === 'start') && (now.server === undefined)) {
      await rm(
        path,
        { force: true, },
      );
      now.server = await listenThatCloses(path,);
      await rm(join(
        sandbox.state,
        GONE_FILE,
      ),);
    }
    await writeFile(
      join(
        sandbox.state,
        DONE_FILE,
      ),
      '',
    );
  }

  /**
   Ends the look for requests when the test is done.
   */
  const done = new AbortController();
  /**
   Answers requests one at a time while the test runs.
   */
  const serving = (async function serve(): Promise<void> {
    /**
     Says when the test is done.
     */
    const { signal, } = done;
    while (!signal.aborted) {
      // oxlint-disable-next-line no-await-in-loop -- one request is answered before the next is looked for
      await answer();
      // oxlint-disable-next-line no-await-in-loop -- deliberate pause between two looks
      await wait(LOOK_INTERVAL_MS,);
    }
  })();

  return {
    env: {
      ...fakeVirshEnv(sandbox,),
      [CLAIM_DELAY_ENV]: '0',
      MVM_VIRSH_COMMAND: JSON.stringify([join(
        sandbox.bin,
        'virsh',
      ),],),
    },
    async [Symbol.asyncDispose](): Promise<void> {
      done.abort();
      await serving;
      /**
       The listener still bound, when the daemon did not stay gone.
       */
      const { server, } = now;
      await server?.close();
    },
  };
}

//endregion The daemon
