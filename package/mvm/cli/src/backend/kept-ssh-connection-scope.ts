/**
 Keeping the process that holds a kept connection out of the control group of the
 call that opens it.

 The `ssh` that `ControlPersist` leaves behind stays in the control group of
 whatever started it. When that is a systemd service, systemd ends every process
 of the group as the service ends (`man systemd.kill`, `KillMode=control-group`),
 and with them a connection other programs' commands are travelling. So the
 opener starts in a transient scope of its own (`man systemd-run`, `--scope`)
 wherever the account's user manager answers, and as it would without one
 elsewhere.

 @module
 */

import { randomUUID, } from 'node:crypto';

import nanoSpawn from 'nano-spawn';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest the question whether a scope can be made may take, as long as the one
 about a kept connection: a user manager that does not answer must not hold the
 call.
 */
const SCOPE_QUESTION_TIMEOUT_MS = 5_000;

/**
 What `systemd-run` is told of every scope. `--expand-environment=no` keeps a `$`
 in a word of `ssh` as it is.
 */
const SCOPE_OPTIONS: readonly string[] = [
  '--user',
  '--scope',
  '--collect',
  '--quiet',
  '--expand-environment=no',
];

/**
 The words to put before a command so that it runs in a scope of its own, or none
 where no scope can be made: no `systemd-run`, no user manager, or one that
 refuses. A `true` is run in a scope first, so that nothing is lost by the
 refusal.

 @param environment - environment the command will run in

 @param unitPrefix - name of what the scope holds, first part of its unit name

 @returns `systemd-run` and its words, or an empty list

 @example
 ```ts
 const [executable, ...args] = [...await ownScopeWords({ environment: process.env, unitPrefix: 'mvm-host-ssh' }), 'ssh', '-V'];
 ```
 */
export async function ownScopeWords({
  environment,
  unitPrefix,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly unitPrefix: string;
},): Promise<readonly string[]> {
  try {
    await nanoSpawn(
      'systemd-run',
      [
        ...SCOPE_OPTIONS,
        '--',
        'true',
      ],
      {
        env: environment,
        killSignal: 'SIGKILL',
        stdin: 'ignore',
        timeout: SCOPE_QUESTION_TIMEOUT_MS,
      },
    );
  }
  catch (error: unknown) {
    tagged({
      tag: ownScopeWords.name,
      l,
    },)
      .debug(`the connection stands in this call's control group, no scope can be made: ${caughtValueText(error,)}`,);
    return [];
  }
  return [
    'systemd-run',
    ...SCOPE_OPTIONS,
    // A name that says what it holds in `systemctl --user`.
    `--unit=${unitPrefix}-${randomUUID()}`,
    '--',
  ];
}
