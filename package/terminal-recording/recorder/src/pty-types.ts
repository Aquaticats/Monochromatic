/**
 Pseudo-terminal types and shared failure wording for the scenario driver.

 `node-pty`'s `IPty` satisfies {@link PtyLike}; tests supply an in-memory
 double instead of starting a native pseudo-terminal.
 */

import { ScenarioStepError, } from './errors.ts';
import type {
  Scenario,
  ScenarioStep,
} from './scenario.ts';
import { describeScenarioStep, } from './scenario-step-description.ts';

/**
 Disposable returned by a pseudo-terminal subscription.
 */
export type PtyDisposable = {
  readonly dispose: () => void;
};

/**
 Exit status a pseudo-terminal reports.
 */
export type PtyExit = {
  readonly exitCode: number;
  readonly signal?: number;
};

/**
 Minimal pseudo-terminal surface the driver uses.
 */
export type PtyLike = {
  readonly pid?: number;
  readonly write: (data: string) => void;
  readonly kill: (signal?: string) => void;
  readonly resize: (
    cols: number,
    rows: number
  ) => void;
  readonly onData: (listener: (data: string) => void) => PtyDisposable;
  readonly onExit: (listener: (event: PtyExit) => void) => PtyDisposable;
};

/**
 Options used to spawn one pseudo-terminal process.
 */
export type PtySpawnOptions = {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<Record<string, string>>;
  readonly cols: number;
  readonly rows: number;
};

/**
 Starts a pseudo-terminal and returns its handle.

 @example
 ```ts
 const spawnPty: PtySpawner = createNodePtySpawner();
 const pty = await spawnPty({ command, args, cwd, env, cols, rows });
 ```
 */
export type PtySpawner = (
  options: PtySpawnOptions,
) => Promise<PtyLike>;

/**
 Builds an error message naming the scenario and step.

 @param scenario - scenario whose step failed
 
 @param step - step that failed
 
 @param index - zero-based step position
 
 @param detail - what went wrong at this step

 @returns the error every step failure carries

 @example
 ```ts
 throw stepFailure({ scenario, step, index, detail: 'timed out' });
 ```
 */
export function stepFailure({
  scenario,
  step,
  index,
  detail,
}: {
  readonly scenario: Scenario;
  readonly step: ScenarioStep;
  readonly index: number;
  readonly detail: string;
},): ScenarioStepError {
  return new ScenarioStepError(
    `scenario "${scenario.name}" ${describeScenarioStep({
      step,
      index,
    },)}: ${detail}`,
  );
}

/**
 Formats an exit status for messages.

 @param event - exit event from the pseudo-terminal

 @returns text naming the code and optional signal

 @example
 ```ts
 exitWords({ exitCode: 0 }); // 'exited with code 0'
 ```
 */
export function exitWords(event: PtyExit,): string {
  /**
   Optional signal wording appended to the exit status.
   */
  const signalWords = event.signal === undefined
    ? ''
    : ` (signal ${String(event.signal,)})`;
  return `exited with code ${String(event.exitCode,)}${signalWords}`;
}
