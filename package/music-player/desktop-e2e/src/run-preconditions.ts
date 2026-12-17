/**
 Preconditions of one end-to-end run.
 
 @module
 */

import { runCommand, } from './command.ts';
import { compositorVersionProblem, } from './compositor-version.ts';
import type { RunConfig, } from './config.ts';
import { expect, } from './errors.ts';
import { pathExists, } from './files.ts';
import { resolveDisplay, } from './gpu-choice.ts';
import {
  type DisplayMode,
  runRefusal,
  UNIT_PREFIX,
} from './session-launch.ts';
import { COLD_START_BOUND_MS, } from './timing.ts';

/**
 Checks what the run needs before it touches anything: the release binary, a compositor that has the controls the
 checks use, a reachable PipeWire, no other run, and the display the sessions get. A run is headless unless a person
 asked for a visible window; its last step asks the compositor for its render devices, which also loads the compositor's
 libraries before the first session waits for them.
 
 @param config - paths of the run
 
 @returns the display mode every session of the run gets
 
 @throws CheckFailureError when the binary is missing, the compositor is missing or lacks the controls, PipeWire is unreachable,
 another run is active, or a headless run finds no render node
 
 @example
 ```ts
 const display = await checkPreconditions(config,);
 ```
 */
export async function checkPreconditions(config: RunConfig,): Promise<DisplayMode> {
  expect({
    condition: await pathExists(config.releaseBinary,),
    message: `the release binary ${config.releaseBinary} does not exist; the task builds it first`,
  },);

  expect({
    condition: await pathExists(config.compositorPath,),
    message: `the compositor ${config.compositorPath} does not exist; install it or set E2E_COMPOSITOR`,
  },);

  /**
   What the compositor prints for `--version`, from which its controls are judged.
   */
  const version = await runCommand({
    command: config.compositorPath,
    args: ['--version',],
    timeoutMs: COLD_START_BOUND_MS,
  },);
  /**
   Why the compositor cannot run the checks, empty when it can.
   */
  const versionProblem = compositorVersionProblem({
    output: version.stdout,
    path: config.compositorPath,
    headless: !config.visible,
  },);
  expect({
    condition: versionProblem === '',
    message: versionProblem,
  },);

  /**
   Result of asking PipeWire for its objects.
   */
  const pipewire = await runCommand({
    command: 'pw-dump',
    args: [],
    timeoutMs: COLD_START_BOUND_MS,
  },);
  expect({
    condition: pipewire.status === 0,
    message: 'PipeWire is not reachable',
  },);

  /**
   Active units of any run, this one's own included, since none has started.
   */
  const running = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      'list-units',
      `${UNIT_PREFIX}*`,
      '--state=active,activating',
      '--no-legend',
      '--plain',
    ],
    timeoutMs: COLD_START_BOUND_MS,
  },);
  expect({
    condition: runRefusal(running.stdout,) === '',
    message: runRefusal(running.stdout,),
  },);
  return await resolveDisplay({
    compositorPath: config.compositorPath,
    visible: config.visible,
    gpu: config.gpu,
  },);
}
