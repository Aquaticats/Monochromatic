/**
 Pi gives the first handler that answers user_bash control of the invocation.
 Bash-poke retains interactive notifications and spool management. This only
 replaces its child launcher when both extensions are loaded in the same Pi.
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  type CloseReading,
  type PokeLauncher,
  providePokeLauncher,
} from '@monochromatic-dev/pi-plugin-bash-poke/ts';

import { MONITOR, } from './artifacts.ts';
import { fallbackNotice, } from './diagnostic.ts';
import {
  type Execution,
  runInScope,
} from './scope-controller.ts';
import {
  inheritedSession,
  type Session,
} from './session-owner.ts';

//region Interactive shell

/**
 Attach the recorder to the supervised process group. When setup fails the
 caller's original launcher owns all subsequent output and cancellation.

 @param request - Bash-poke job and its output callbacks

 @returns actual signal or exit status for the notification
 */
async function launchJob(request: Parameters<PokeLauncher>[0],): Promise<CloseReading> {
  /**
   Preserve the status independently of rendering diagnostic text.
   */
  const state: {
    session?: Session;
    result?: Execution
  } = {};
  try {
    state.session = await inheritedSession();
    if (request.cancelled()) return {};
    state.result = await runInScope({
      session: state.session,
      profile: 'command',
      monitor: MONITOR,
      executable: request.executable,
      args: request.args,
      cwd: request.cwd,
      env: process.env,
      attach: request.attach,
    },);
  } catch (error) {
    if (request.cancelled()) {
      tagged({ tag: launchJob.name, },)
        .debug(String(error,),);
      return {};
    }
    /**
     The notification and the spooled output show the lost controls.
     */
    const warning = fallbackNotice({
      surface: 'interactive Bash',
      error,
      parent: state.session !== undefined,
    },);
    tagged({ tag: launchJob.name, },)
      .warn(warning,);
    request.warn(`${warning}\n`,);
    return await request.direct();
  }
  /**
   Never retry after any approved command, including a nonzero exit.
   */
  const {
    diagnostic,
    exitCode,
    signal,
  } = state.result;
  if (diagnostic !== '') request.warn(`\n${diagnostic}\n`,);
  if (signal !== undefined) return { signal, };
  return { code: exitCode, };
}

/**
 Supply the scope controller only to an interactive shell that requests it.

 @param pi - host supplying the session event bus

 @example
 ```ts
 registerInteractiveJobs(pi);
 ```
 */
export function registerInteractiveJobs(pi: ExtensionAPI,): void {
  providePokeLauncher({
    events: pi.events,
    launcher: launchJob,
  },);
}

//endregion Interactive shell
