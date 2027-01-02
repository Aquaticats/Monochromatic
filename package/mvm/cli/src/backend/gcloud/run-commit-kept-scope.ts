/**
 The named scope a kept Google Cloud machine's command runs in, and the
 guest script that ends whatever the command left running.

 A kept machine is reused by the next call, so a process one command left
 behind,
 a server,
 a watcher,
 a `sleep`,
 would hold a port or a file when the next command starts.
 The command runs in the named scope `mvm-kept-command.scope` instead of the
 anonymous disk-weight scope of `./run-commit-disk-weight.ts`,
 with the same slice and disk weight.
 The guest script around it ends a scope a cut-off connection left standing
 before its command starts,
 and ends the scope again after the command ends,
 by itself or because the person pressed Ctrl-C and the connection broke.
 It prints how many processes sit in the scope when it ends them,
 and it keeps the command's own exit status.

 On a user manager this computer measured the scope holding a `setsid`
 process that ignores SIGTERM after the command that started it exited,
 `systemctl stop` with the unit's five-second `TimeoutStopSec` then
 `systemctl kill --signal=KILL` ending it,
 and the same unit name starting again afterwards,
 because a collected scope is gone once it is inactive (2027-01-01).
 The scope is made with `--collect` so a stopped or failed scope unloads
 and the next command can start the same name;
 the first real Google Cloud guest trial failed with
 `Unit mvm-kept-command.scope was already loaded or has a fragment file`
 without it (2027-01-02).
 No other claim about the Google Cloud guest rests on the user-manager
 measurement.

 @module
 */

import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  gcloudGuestCommandWords,
  RUN_COMMIT_DISK_WEIGHT,
  RUN_COMMIT_SCOPE_SLICE,
} from './run-commit-disk-weight.ts';

//region Constants

/**
 Name of the scope one kept machine's command runs in.

 One machine holds one command at a time,
 so one fixed name stands inside the guest for every kept machine.
 */
export const KEPT_SCOPE_UNIT: string = 'mvm-kept-command.scope';

/**
 Exit status the guest script answers when a scope a cut-off connection left
 cannot be ended within {@link KEPT_SCOPE_END_BOUND_MS} before its command.
 A caller that sees it must not use the machine again:
 it destroys the machine instead of keeping it.
 The command did not start, so this status is not any command's own.
 */
export const KEPT_SCOPE_NOT_ENDED_EXIT_STATUS: number = 124;

/**
 Longest time, in milliseconds, the guest script waits to end one scope.

 Five seconds is the scope's `TimeoutStopSec`:
 `systemctl stop` sends SIGTERM and systemd sends SIGKILL when those five
 seconds pass for a process that ignores SIGTERM,
 measured on a user manager on 2027-01-01:
 `deactivating` for five one-second polls, then inactive.
 The script then waits five more seconds for the unit to go inactive after
 `systemctl kill --signal=KILL`.
 Ten seconds keeps a stuck scope from holding a kept machine longer than
 the guest's other bounded waits while leaving a TERM handler its grace.
 */
export const KEPT_SCOPE_END_BOUND_MS: number = 10_000;

/**
 Seconds of `TimeoutStopSec` the scope is made with,
 so one `systemctl stop` job cannot wait the manager's own stop timeout.
 */
const KEPT_SCOPE_STOP_TIMEOUT_SECONDS: number = 5;

/**
 Poll rounds of `0.1` seconds each in one wait of the guest script,
 five seconds in all.
 */
const KEPT_SCOPE_POLL_ROUNDS: number = 50;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Line the guest script prints when it cannot end the scope within
 {@link KEPT_SCOPE_END_BOUND_MS},
 naming how many processes were still there.
 */
const KEPT_SCOPE_NOT_ENDED_LINE: string =
  `printf 'mvm: could not end %s processes of the last command within ${String(KEPT_SCOPE_END_BOUND_MS / MILLISECONDS_PER_SECOND,)} seconds, so this machine is not used again\\n' "$mvm_kept_left" >&2`;

/**
 Line the guest script prints when it ended processes a command left running,
 and nothing when the scope held none.
 */
const KEPT_SCOPE_ENDED_LINE: string =
  `if [ "$mvm_kept_left" -gt 0 ]; then printf 'mvm: ended %s processes the last command left running\\n' "$mvm_kept_left" >&2; fi`;

/**
 Line the guest script prints when no scope can be made at all.
 */
const KEPT_SCOPE_UNAVAILABLE_LINE: string =
  'mvm: this machine offers no io.weight disk weight, so no scope can hold the command and the machine is not kept';

//endregion Constants

//region Script

/**
 The guest script one kept command runs as root.

 It ends a standing scope on the same unit name,
 runs the command in a fresh named scope with the disk-weight scope's slice
 and weight and a five-second stop timeout,
 ends that scope after the command,
 prints how many processes the ending took,
 and answers the command's status,
 or {@link KEPT_SCOPE_NOT_ENDED_EXIT_STATUS} when a scope cannot be ended
 within {@link KEPT_SCOPE_END_BOUND_MS},
 in which case the command does not start after a leftover scope,
 or its status is replaced after one.

 @param words - guest command words, such as `sh -c <script>`

 @returns the guest script, one line per entry

 @example
 ```ts
 keptCommandScriptOf({ words: ['true'] });
 ```
 */
export function keptCommandScriptOf({
  words,
}: {
  readonly words: readonly string[];
},): string {
  /**
   The command line the scope's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  return [
    `mvm_kept_unit='${KEPT_SCOPE_UNIT}'`,
    'mvm_kept_cgroup_of() {',
    `  systemctl show --no-ask-password --value --property=ControlGroup "$mvm_kept_unit" 2>/dev/null || true`,
    '}',
    'mvm_kept_count_of() {',
    '  mvm_kept_cgroup=$(mvm_kept_cgroup_of)',
    // An empty control group names the machine root, whose count is every process on the machine, not the scope's.
    '  if [ -z "$mvm_kept_cgroup" ]; then',
    '    printf "%s" "0"',
    '    return 0',
    '  fi',
    '  mvm_kept_procs="/sys/fs/cgroup$mvm_kept_cgroup/cgroup.procs"',
    '  mvm_kept_n=0',
    '  if [ -f "$mvm_kept_procs" ]; then',
    '    mvm_kept_n=$(wc -l < "$mvm_kept_procs" 2>/dev/null | tr -d " ")',
    '  fi',
    '  printf "%s" "$mvm_kept_n"',
    '}',
    'mvm_kept_poll() {',
    `  i=0`,
    `  while [ "$i" -lt ${String(KEPT_SCOPE_POLL_ROUNDS,)} ]; do`,
    '    systemctl is-active --quiet --no-ask-password "$mvm_kept_unit" || return 0',
    '    sleep 0.1',
    '    i=$((i + 1))',
    '  done',
    '  ! systemctl is-active --quiet --no-ask-password "$mvm_kept_unit" >/dev/null 2>&1',
    '}',
    'mvm_kept_end_scope() {',
    '  systemctl is-active --quiet --no-ask-password "$mvm_kept_unit" || return 0',
    '  mvm_kept_left=$(mvm_kept_count_of)',
    `  systemctl stop --no-block --no-ask-password "$mvm_kept_unit" 2>/dev/null || true`,
    '  if mvm_kept_poll; then',
    `    ${KEPT_SCOPE_ENDED_LINE}`,
    '    return 0',
    '  fi',
    `  systemctl kill --signal=KILL --no-ask-password "$mvm_kept_unit" 2>/dev/null || true`,
    '  if mvm_kept_poll; then',
    `    ${KEPT_SCOPE_ENDED_LINE}`,
    '    return 0',
    '  fi',
    '  return 1',
    '}',
    'if ! mvm_kept_end_scope; then',
    `  ${KEPT_SCOPE_NOT_ENDED_LINE}`,
    `  exit ${String(KEPT_SCOPE_NOT_ENDED_EXIT_STATUS,)}`,
    'fi',
    'systemd-run --scope --collect --expand-environment=no \\',
    `  --unit="$mvm_kept_unit" --slice=${RUN_COMMIT_SCOPE_SLICE} \\`,
    `  --property=IOWeight=${String(RUN_COMMIT_DISK_WEIGHT,)} \\`,
    `  --property=TimeoutStopSec=${String(KEPT_SCOPE_STOP_TIMEOUT_SECONDS,)}s -- \\`,
    `  ${commandLine}`,
    'mvm_kept_status=$?',
    'if ! mvm_kept_end_scope; then',
    `  ${KEPT_SCOPE_NOT_ENDED_LINE}`,
    'fi',
    'exit "$mvm_kept_status"',
    '',
  ].join('\n',);
}

//endregion Script

//region Words

/**
 What one kept command's guest words answer.

 - `scoped`: the guest words run the command in the named scope and end it.
 - `no-scope`: the guest offers no `io.weight`,
   so no scope can be made;
   the caller keeps no machine for this run.
 */
export type KeptCommandWords =
  | {
    readonly kind: 'scoped';
    readonly words: readonly string[];
  }
    | {
      readonly kind: 'no-scope';
    };

/**
 The guest words one command of a kept machine runs as.

 When the guest offers `io.weight`,
 the words are `sudo` with the script of {@link keptCommandScriptOf}
 as its shell command,
 which runs the command in the named scope {@link KEPT_SCOPE_UNIT}
 with the slice and lowest disk weight of `./run-commit-disk-weight.ts`,
 ends a leftover scope before the command and the scope after it,
 prints how many processes an ending took,
 and keeps the command's exit status.
 When the scope cannot be ended within {@link KEPT_SCOPE_END_BOUND_MS},
 the script prints one line and answers
 {@link KEPT_SCOPE_NOT_ENDED_EXIT_STATUS} instead:
 the caller must not use the machine again and destroys it instead.
 When the machine offers no `io.weight`,
 no scope can be made:
 the function writes one line to standard error and answers
 `{ kind: 'no-scope' }`,
 and the caller runs the command without a scope as today and keeps no
 machine for this run.

 @param ioWeightAvailable - whether the guest's control groups offer `io.weight`

 @param stderr - sink the one absence line is written to

 @param words - guest command words, such as `sh -c <script>`

 @returns the scoped guest words, or the no-scope answer when no scope can be made

 @example
 ```ts
 gcloudKeptCommandWords({ words: ['sh', '-c', 'true'] });
 ```
 */
export function gcloudKeptCommandWords({
  ioWeightAvailable,
  stderr = process.stderr,
  words,
}: {
  readonly ioWeightAvailable?: boolean;
  readonly stderr?: { readonly write: (chunk: string,) => boolean; };
  readonly words: readonly string[];
},): KeptCommandWords {
  if (ioWeightAvailable === false) {
    stderr.write(`${KEPT_SCOPE_UNAVAILABLE_LINE}\n`,);
    return { kind: 'no-scope', };
  }
  return {
    kind: 'scoped',
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'sh',
      '-c',
      keptCommandScriptOf({
        words,
      },),
    ],
  };
}

//endregion Words
