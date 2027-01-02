/**
 Bound and timeout sentence of one compiled dev-tools program build on a rented
 machine.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { CompiledProgramBuildProvider, } from './dev-tools-compiled-program-build-providers.ts';
import type { DevToolsCompiledProgramInput, } from './dev-tools-compiled-program-key.ts';
import { COMPILED_PROGRAM_BUILD_LOG_PATH, } from './dev-tools-compiled-program-build-script.ts';

const l = tagged({ tag: 'mvm', },);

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
 */
export function compiledProgramBuildTimeoutMs(): number {
  const configured = Math.trunc(Number(process.env[COMPILED_PROGRAM_BUILD_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0)) ? configured : COMPILED_PROGRAM_BUILD_TIMEOUT_MS;
}

/**
 A compiled program's build attempt on one provider that did not finish within
 its bound.
 */
export class CompiledProgramBuildTimeoutError extends Error {
  constructor(message: string,) {
    super(message,);
    this.name = 'CompiledProgramBuildTimeoutError';
  }
}

/**
 Waits for one provider step no longer than the attempt's deadline.

 @param promise - step to wait for

 @param deadlineAt - moment the attempt's bound ends

 @param message - sentence of the timeout error

 @returns what the step answered

 @throws {@link CompiledProgramBuildTimeoutError} when the bound passed first
 */
async function withinBuildBound<Answer>({
  deadlineAt,
  message,
  promise,
}: {
  readonly deadlineAt: number;
  readonly message: string;
  readonly promise: Promise<Answer>;
},): Promise<Answer> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const bound = new Promise<never>(function boundRejects(_resolve, reject,) {
    timer = setTimeout(
      function expire() {
        reject(new CompiledProgramBuildTimeoutError(message,),);
      },
      Math.max(0, deadlineAt - Date.now(),),
    );
  },);
  try {
    return await Promise.race([promise, bound,],);
  }
  finally {
    if (timer !== undefined)
      clearTimeout(timer,);
  }
}

/**
 Sentence naming which program's build passed its bound and where its last
 output lies.

 @param provider - provider whose machine ran the build

 @param program - program being built

 @param timeoutMs - the bound that passed

 @returns the timeout error message
 */
function buildTimeoutMessage({
  program,
  provider,
  timeoutMs,
}: {
  readonly program: DevToolsCompiledProgramInput;
  readonly provider: CompiledProgramBuildProvider;
  readonly timeoutMs: number;
},): string {
  return `the build of ${program.name} ${program.release} on ${provider.name} did not finish within ${String(timeoutMs,)} ms; its last output is in ${COMPILED_PROGRAM_BUILD_LOG_PATH} inside the build container, and its machine is destroyed`;
}


//region Rented machine
