/**
 The constants and boolean input reading of `.github/actions/namespace-machine-setup`.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import {
  failWith,
} from './github-actions-step-support.ts';

//region What the Namespace machine is and where its lock lives

/**
 Prefix of the runner names GitHub gives a Namespace machine; any other name means the action does nothing.
 */
export const NAMESPACE_RUNNER_PREFIX = 'nsc-';

/**
 File that records the Rust toolchain these jobs build with, at the repository root.
 */
export const LOCK_PATH = 'chromapm.lock.json';

/**
 Keys of the lock row that names the locked Rust toolchain.
 */
export const RUST_TOOLCHAIN_KEYS = [
  'tools',
  'rust',
  'version',
] as const;

/**
 Environment variable the action's `caches` input reaches the step through.
 */
export const CACHES_VARIABLE = 'CACHES';

/**
 Environment variable the action's `containers` input reaches the step through.
 */
export const CONTAINERS_VARIABLE = 'CONTAINERS';

/**
 Environment variable the action's `control-group` input reaches the step through.
 */
export const CONTROL_GROUP_VARIABLE = 'CONTROL_GROUP';

//endregion

/**
 Reads a true/false action input: an empty or absent value takes the fallback, and any other word ends the step naming
 the accepted values.

 @param name - Environment variable holding the input

 @param fallback - Value an absent input takes

 @returns Whether the job asked for this

 @throws {@link StepExitError} With status 1 when the input is neither `true` nor `false`

 @example
 ```ts
 const containers = booleanInputOf({ name: CONTAINERS_VARIABLE, fallback: false, },);
 ```
 */
export function booleanInputOf({
  name,
  fallback,
}: {
  readonly name: string;
  readonly fallback: boolean;
},): boolean {
  /**
   The input's trimmed value.
   */
  const value = (process.env[name] ?? '').trim();
  if (value === '') return fallback;
  if (value === 'true') return true;
  if (value === 'false') return false;
  return failWith({
    message: `::error::namespace-machine-setup: ${name} must be true or false, not ${JSON.stringify(value)}; the action's inputs take those two words.`,
    status: 1,
  },);
}
