/**
 Visible messages for commands whose requested control could not be established.
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 Human-readable surface the user just tried to run.
 */
export type Surface = 'session' | 'Bash' | 'interactive Bash' | 'managed process';

/**
 Keep a failed setup distinct from a command which already ran.

 @param surface - user action for which containment was requested

 @param error - failing operation or rejection

 @param parent - whether Pi already runs inside the session slice

 @returns complete terminal message without shell command content

 @example
 ```ts
 fallbackNotice({ surface: 'Bash', parent: true, error });
 ```
 */
export function fallbackNotice({
  surface,
  error,
  parent,
}: {
  readonly surface: Surface;
  readonly error: unknown;
  readonly parent: boolean;
},): string {
  /**
   Do not expose parser input in a setup message.
   */
  const reason = (error instanceof SyntaxError) ? 'invalid JSON in the session marker' : caughtValueText(error,);
  /**
   The session budget can still be effective after a child scope fails.
   */
  const remaining = parent
    ? 'The session limits still apply.'
    : 'This package supplies no resource limits for this execution.';
  return `Pi could not apply the ${surface} resource limits (${reason}). ${remaining} Check the systemd user manager, XDG_RUNTIME_DIR, the accepted cgroup settings, systemd-run, prlimit and the installed Pi launcher and monitor.`;
}

/**
 Use stderr for terminal warnings before a Pi UI exists. Logger output must
 stay off the command's regular output and the RPC channel.

 @param message - reason and remedies for a degraded launch

 @example
 ```ts
 terminalWarning(fallbackNotice({ surface: 'session', parent: false, error }));
 ```
 */
export function terminalWarning(message: string,): void {
  tagged({ tag: terminalWarning.name, },)
    .warn(message,);
}
