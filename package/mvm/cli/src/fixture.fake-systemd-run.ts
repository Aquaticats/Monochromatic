/**
 Program text and file names of the stand-in `systemd-run` this package's tests
 put on `PATH`, and the names it shares with the fake `virsh`.

 The stand-in starts nothing. It records its arguments and leaves a marker in
 the fake virsh's state directory, which stands for the session daemon's unit
 being up; the fake `virsh` answers once that marker exists. Every other unit
 leaves a marker of its own name. A second start of the same unit fails the way
 systemd fails it, so a test can watch two processes race for the one unit name.

 A test that needs a start refused while the unit name is still loaded, and a
 later start accepted, writes the outcomes it wants into the state directory;
 the stand-in consumes them in order.

 @module
 */

/**
 Name of the file in the fake virsh's state directory that stands for the session daemon's started unit.
 */
export const SESSION_DAEMON_UNIT_MARKER = 'session-daemon-unit.json';

/**
 Name of the file in the fake virsh's state directory that records every stand-in invocation.
 */
export const SYSTEMD_RUN_CALLS_FILE = 'systemd-run-calls.jsonl';

/**
 Name of the file in the fake virsh's state directory that scripts the next starts.
 */
export const SYSTEMD_RUN_OUTCOMES_FILE = 'systemd-run-outcomes.json';

/**
 One scripted answer of the stand-in.

 - `accepted`: the start succeeds, even when the marker already exists.
 - `refused`: systemd's "already loaded" answer, and the marker is left as it is.
 - `held`: the start records itself and stays running past the caller's deadline,
   which then stops it, so a test owns the start that is cut off.
 - `exclusive`: the default; the start succeeds unless the marker already exists.
 */
export type SystemdRunOutcome = 'accepted' | 'exclusive' | 'held' | 'refused';

/**
 Milliseconds the stand-in waits before it claims the unit name, so that two
 starts launched together overlap the way two real starts do; a real
 `systemd-run` returns in about a hundred milliseconds.
 */
const CLAIM_DELAY_MS = 1_000;

/**
 Variable that shortens that wait, so a test can watch several retries inside a
 deadline shorter than the default wait.
 */
export const CLAIM_DELAY_ENV = 'MVM_FAKE_SYSTEMD_RUN_DELAY_MS';

/**
 Name of the file in the fake virsh's state directory that counts the starts
 which arrived while the stand-in held them for each other.
 */
export const STARTS_ARRIVED_FILE = 'systemd-run-arrivals';

/**
 Variable that makes the stand-in hold every start until this many starts have
 arrived, so that two processes' starts overlap however long the host takes to
 bring a process up; unset or `1` holds nothing.
 */
export const STARTS_TO_MEET_ENV = 'MVM_FAKE_SYSTEMD_RUN_STARTS_TO_MEET';

/**
 Milliseconds a start the stand-in holds waits for the others to arrive.

 Basis: measured here on 2026-11-29, a whole-suite run of this package brought an
 `mvm` process from its spawn to its first question in 6.2 to 7.5 s, against 1.2 s
 alone, so a second process may be that long behind the first one; fifteen seconds
 covers that and the start it then waits on, and a start held longer than this is a
 case whose second process never came.
 */
const STARTS_TO_MEET_WAIT_MS = 15_000;

/**
 Milliseconds a start scripted `held` stays running before it would answer.

 Longer than the three-second deadline the held-start case gives mvm, so mvm's own
 deadline stops the start first, and short enough that an orphaned stand-in ends
 within a test timeout.
 */
const HELD_START_MS = 15_000;

/**
 JavaScript body of the stand-in, for `writeExecutable` in the CLI harness.

 @param sessionDaemonUnit - name of the unit whose marker the fake `virsh` waits for

 @returns Program text, without the leading interpreter line

 @example
 ```ts
 await writeExecutable({ body: systemdRunBody({ sessionDaemonUnit: SESSION_DAEMON_UNIT, }), name: 'systemd-run', sandbox });
 ```
 */
export function systemdRunBody({ sessionDaemonUnit, }: { readonly sessionDaemonUnit: string; },): string {
  return [
    'const { appendFileSync, readFileSync, renameSync, writeFileSync } = require(\'node:fs\');',
    'const { join } = require(\'node:path\');',
    'const args = process.argv.slice(2);',
    // A real `systemd-run --version` prints its version and exits without starting or contacting anything.
    'if (args.includes(\'--version\')) {',
    String.raw`  process.stdout.write('systemd 262 (262.2-1)\n');`,
    '  process.exit(0);',
    '}',
    'const directory = process.env.MVM_FAKE_VIRSH_DIR;',
    'if (directory === undefined) { throw new Error("MVM_FAKE_VIRSH_DIR is not set; the stand-in systemd-run needs its state directory"); }',
    `const claimDelayMs = Number(process.env[${JSON.stringify(CLAIM_DELAY_ENV,)}] ?? ${String(CLAIM_DELAY_MS,)});`,
    `const outcomesFile = join(directory, ${
      JSON.stringify(SYSTEMD_RUN_OUTCOMES_FILE,)
    });`,
    'const unitArgument = args.find((argument) => argument.startsWith(\'--unit=\'));',
    'const unit = unitArgument === undefined ? \'\' : unitArgument.slice(\'--unit=\'.length);',
    // systemd refuses a second start of one unit name and never a start of another unit.
    `const markerFile = join(directory, unit === ${JSON.stringify(sessionDaemonUnit,)} ? ${
      JSON.stringify(SESSION_DAEMON_UNIT_MARKER,)
    } : unit + '.loaded.json');`,
    // Every start waits here until the starts the caller named have arrived, so a case can hold two
    // processes' starts against the one unit name without assuming the host brings both up together.
    `const startsToMeet = Number(process.env[${JSON.stringify(STARTS_TO_MEET_ENV,)}] ?? 0);`,
    `const arrivalsFile = join(directory, ${
      JSON.stringify(STARTS_ARRIVED_FILE,)
    });`,
    'const startsArrived = () => {',
    '  try { return readFileSync(arrivalsFile, \'utf8\').length; }',
    '  catch (error) { if (error.code !== \'ENOENT\') { throw error; } return 0; }',
    '};',
    'if (startsToMeet > 1) {',
    '  appendFileSync(arrivalsFile, \'.\');',
    `  const meetDeadline = Date.now() + ${String(STARTS_TO_MEET_WAIT_MS,)};`,
    '  while ((startsArrived() < startsToMeet) && (Date.now() < meetDeadline)) {',
    '    // A blocking wait, not a busy loop: the stand-in adds no host load while it waits.',
    '    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25);',
    '  }',
    '}',
    'let outcome = \'exclusive\';',
    'try {',
    '  const remaining = JSON.parse(readFileSync(outcomesFile, \'utf8\'));',
    '  if (Array.isArray(remaining) && remaining.length > 0) {',
    '    outcome = remaining.shift();',
    '    const temporaryOutcomesFile = outcomesFile + \'.\' + String(process.pid) + \'.tmp\';',
    '    writeFileSync(temporaryOutcomesFile, JSON.stringify(remaining));',
    '    renameSync(temporaryOutcomesFile, outcomesFile);',
    '  }',
    '}',
    'catch (error) {',
    '  if (error.code !== \'ENOENT\') { throw error; }',
    '}',
    `const callsFile = join(directory, ${
      JSON.stringify(SYSTEMD_RUN_CALLS_FILE,)
    });`,
    // A held start records itself and blocks past every case's deadline; mvm's own deadline stops it.
    'if (outcome === \'held\') {',
    String.raw`  appendFileSync(callsFile, JSON.stringify({ accepted: false, args }) + '\n');`,
    `  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ${String(HELD_START_MS,)});`,
    '  process.exit(1);',
    '}',
    // A blocking wait, not a busy loop: the stand-in adds no host load while it waits.
    'Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, claimDelayMs);',
    'let accepted = false;',
    'if (outcome === \'accepted\') {',
    '  writeFileSync(markerFile, JSON.stringify({ args, unit }));',
    '  accepted = true;',
    '}',
    'else if (outcome !== \'refused\') {',
    '  try {',
    '    writeFileSync(markerFile, JSON.stringify({ args, unit }), { flag: \'wx\' });',
    '    accepted = true;',
    '  }',
    '  catch (error) {',
    '    if (error.code !== \'EEXIST\') { throw error; }',
    '  }',
    '}',
    String.raw`appendFileSync(callsFile, JSON.stringify({ accepted, args }) + '\n');`,
    'if (accepted) {',
    String.raw`  process.stdout.write('Running as unit: ' + unit + '.service\n');`,
    '}',
    'else {',
    "  process.stderr.write('Failed to start transient service unit: Unit ' + unit",
    String.raw`    + '.service was already loaded or has a fragment file.\n');`,
    '  process.exitCode = 1;',
    '}',
  ].join('\n',);
}
