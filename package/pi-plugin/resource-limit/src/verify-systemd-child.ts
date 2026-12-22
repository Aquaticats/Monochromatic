/**
 Read the kernel limits inside one child of the manual systemd check.
 Only a process launched with the probe's private session identity can answer.
 */

import assert from 'node:assert/strict';
import { readFile, } from 'node:fs/promises';
import { setTimeout as wait, } from 'node:timers/promises';
import { FIRST_ARGUMENT, } from './artifacts.ts';
import {
  ownGroup,
  verifyBudget,
} from './cgroup.ts';
import { PROFILES, } from './profiles.ts';
import { inheritedSession, } from './session-owner.ts';

//region Membership and limits

/**
 The node executable and this probe's path precede the arguments.
 */
const [profile, action,] = process.argv
  .slice(FIRST_ARGUMENT,);
assert.ok(
  (profile === 'session')
    || (profile === 'command')
    || (profile === 'process'),
);
/**
 Check both the inherited owner and the caller's kernel membership.
 */
const session = await inheritedSession();
/**
 Session limits apply to the parent slice of a top-level Pi host.
 */
const group = await ownGroup();
assert.ok(
  group.startsWith(`${session.group}/`,),
);
await verifyBudget({
  group: (profile === 'session') ? session.group : group,
  profile,
},);

/**
 Both the soft and hard descriptor limits must have reached the actual program.
 */
const limits = await readFile(
  '/proc/self/limits',
  'utf8',
);
/**
 Kernel rows pad the fields with spaces.
 */
const descriptors = limits
  .split('\n',)
  .find(function fileRow(line,) {
    return line.startsWith('Max open files',);
  },);
assert.ok(descriptors !== undefined,);
/**
 Skip the name before reading the two values.
 */
const [soft, hard,] = descriptors
  .slice('Max open files'.length,)
  .split(' ',)
  .filter(function nonempty(part,) {
    return part.length > 0;
  },);
assert.equal(
  soft,
  String(PROFILES[profile]
    .nofile,),
);
assert.equal(
  hard,
  soft,
);

//endregion Membership and limits

//region The caller checks that approval produces exactly one reply

process.stdout
  .write(`${profile} ready\n`,);
if (action === 'signal') {
  process.kill(
    process.pid,
    'SIGTERM',
  );
}
if (action === 'cancel') {
  /**
   Give the controller its entire setup window to catch the ready line.
   Missing cancellation returns success so the parent assertion fails.
   */
  const SETUP_WINDOW_MS = 5_000;
  await wait(SETUP_WINDOW_MS,);
}

//endregion The caller checks that approval produces exactly one reply
