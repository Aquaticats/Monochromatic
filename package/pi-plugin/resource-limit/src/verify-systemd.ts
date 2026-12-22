/**
 Verify the real controller and monitor without a model,
 a live Pi home,
 or a second service manager.
 Run through the package's manual verify.systemd target from a Linux login.
 */

import assert from 'node:assert/strict';
import {
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { constants, } from 'node:os';
import { join, } from 'node:path';
import { ownGroup, } from './cgroup.ts';
import type { Profile, } from './profiles.ts';
import { runInScope, } from './scope-controller.ts';
import type { Session, } from './session-owner.ts';
import {
  beginSession,
  endSession,
} from './session-slice.ts';

//region One disposable scoped process

/**
 Check the application result separately from controller startup.

 @param session - isolate the scope from unrelated Pi sessions

 @param home - separate test data from the caller's files

 @param profile - expected controller limits

 @param action - choose how the approved child ends
 */
async function checkChild({
  session,
  home,
  profile,
  action,
}: {
  readonly session: Session;
  readonly home: string;
  readonly profile: Profile;
  readonly action: 'exit' | 'signal' | 'cancel';
},): Promise<void> {
  /**
   Cancellation starts only after the approved program writes its first output.
   */
  const cancel = new AbortController();
  /**
   Retain every byte from both pipes, including shutdown errors.
   */
  const chunks: Buffer[] = [];
  /**
   The monitor is built in the same package as the probe.
   */
  const result = await runInScope({
    session,
    profile,
    cwd: home,
    monitor: join(
      import.meta.dirname,
      '../target/release/pi-resource-monitor',
    ),
    executable: process.execPath,
    args: [
      join(
        import.meta.dirname,
        'verify-systemd-child.ts',
      ),
      profile,
      action,
    ],
    env: {
      HOME: home,
      PATH: process.env
        .PATH,
      XDG_RUNTIME_DIR: process.env
        .XDG_RUNTIME_DIR,
    },
    signal: cancel.signal,
    onData(chunk,) {
      chunks.push(chunk,);
      if (action === 'cancel') cancel.abort();
    },
  },);
  assert.equal(
    Buffer.concat(chunks,)
      .toString('utf8',),
    `${profile} ready\n`,
  );
  assert.equal(
    result.diagnostic,
    '',
  );

  /**
   A signal reported as a shell status uses the reserved offset.
   */
  const SIGNAL_OFFSET = 128;
  /**
   Compare the reported signal to the operating system's signal number.
   */
  const { signals, } = constants;
  if (action === 'signal') {
    assert.equal(
      result.signal,
      'SIGTERM',
    );
    assert.equal(
      result.exitCode,
      SIGNAL_OFFSET + signals.SIGTERM,
    );
  }
  else if (action === 'cancel') {
    assert.equal(
      result.exitCode,
      SIGNAL_OFFSET + signals.SIGKILL,
    );
  }
  else {
    assert.equal(
      result.exitCode,
      0,
    );
  }
  process.stdout
    .write(`verified ${profile} ${action}\n`,);
}

//endregion One disposable scoped process

//region Real user manager

/**
 The target runs in the package workspace and owns only its own subdirectory.
 */
const testRoot = join(
  import.meta.dirname,
  '../target/verification',
);
await mkdir(
  testRoot,
  { recursive: true, },
);
/**
 The existing manager owns the login's real runtime directory.
 */
await using scratch = await mkdtempDisposable(join(
  testRoot,
  'session-budget-',
),);
/**
 Capture warnings without suppressing a failure of the verification.
 */
const warnings: string[] = [];
/**
 Every invocation owns a new slice.
 */
const session = await beginSession(function record(message,) {
  warnings.push(message,);
},);
/**
 Keep the owner alive until all submitted probes finish, including failed ones.
 */
await using owner = {
  async [Symbol.asyncDispose](): Promise<void> {
    await endSession(session,);
  },
};
assert.deepEqual(
  warnings,
  [],
);
/**
 The unscoped controller must differ from each actual scoped program.
 */
const parent = await ownGroup();
assert.equal(
  parent.startsWith(`${session.group}/`,),
  false,
);
/**
 No case depends on a different process exiting first.
 Keep every failure until the controller has collected its other children.
 */
const results = await Promise.allSettled([
  checkChild({
    session,
    home: scratch.path,
    profile: 'session',
    action: 'exit',
  },),
  checkChild({
    session,
    home: scratch.path,
    profile: 'command',
    action: 'exit',
  },),
  checkChild({
    session,
    home: scratch.path,
    profile: 'process',
    action: 'exit',
  },),
  checkChild({
    session,
    home: scratch.path,
    profile: 'command',
    action: 'signal',
  },),
  checkChild({
    session,
    home: scratch.path,
    profile: 'command',
    action: 'cancel',
  },),
],);
for (const result of results) {
  if (result.status === 'rejected') throw result.reason;
}

//endregion Real user manager
