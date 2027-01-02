/**
 Bound on one compiled dev-tools program build attempt on a rented machine.

 @module
 */

import { withTimeout, } from '@monochromatic-dev/async-time-core/ts';

import type { CompiledProgramBuildProvider, } from './dev-tools-compiled-program-build-providers.ts';
import type { DevToolsCompiledProgramInput, } from './dev-tools-compiled-program-key.ts';
import { COMPILED_PROGRAM_BUILD_LOG_PATH, } from './dev-tools-compiled-program-build-script.ts';

//region Constants

/**
 Environment variable overriding the bound on one provider's build attempt, in
 milliseconds, for a test; invalid or non-positive values keep the default.
 */
export const COMPILED_PROGRAM_BUILD_TIMEOUT_ENV = 'MVM_DEV_TOOLS_COMPILED_PROGRAM_BUILD_TIMEOUT_MS';

/**
 Longest one provider's create, build and fetch may take together before the
 build of that program ends, in milliseconds.

 Measured from both daily units' journals: the completed compiled builds took
 145.1 s at most from `building` to `keeping the compiled` and up to 48.8 s
 before it for the machine's create, so 193.9 s for the longest whole attempt;
 15 minutes leaves about four and a half times that.
 */
const COMPILED_PROGRAM_BUILD_TIMEOUT_MS = 900_000;

//endregion Constants

/**
 The bound on one provider's build attempt, from the environment when a test
 names a positive value.

 @returns milliseconds the attempt may take

 @example
 ```ts
 compiledProgramBuildTimeoutMs();
 ```
 */
export function compiledProgramBuildTimeoutMs(): number {
  /**
   Configured value, truncated, or NaN when unreadable.
   */
  const configured = Math.trunc(Number(process.env[COMPILED_PROGRAM_BUILD_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0)) ? configured : COMPILED_PROGRAM_BUILD_TIMEOUT_MS;
}

/**
 Waits for one provider step no longer than the attempt's deadline.

 @param deadlineAt - moment the attempt's bound ends

 @param program - program being built

 @param promise - step to wait for

 @param provider - provider whose machine runs the build

 @param timeoutMs - the bound that passed

 @returns what the step answered

 @throws {@link TimeoutError} when the bound passed first

 @example
 ```ts
 await withinBuildBound({
   deadlineAt,
   program,
   promise: provider.build({ baseImage, name, program, script, scriptPath }),
   provider,
   timeoutMs,
 });
 ```
 */
export async function withinBuildBound<Answer>({
  deadlineAt,
  program,
  promise,
  provider,
  timeoutMs,
}: {
  readonly deadlineAt: number;
  readonly program: DevToolsCompiledProgramInput;
  readonly promise: Promise<Answer>;
  readonly provider: CompiledProgramBuildProvider;
  readonly timeoutMs: number;
},): Promise<Answer> {
  return await withTimeout({
    label: `the build of ${program.name} ${program.release} on ${provider.name} did not finish within ${String(timeoutMs,)} ms; its last output is in ${COMPILED_PROGRAM_BUILD_LOG_PATH} inside the build container, and its machine is destroyed`,
    ms: Math.max(
      0,
      deadlineAt - Date.now(),
    ),
    promise,
  },);
}
