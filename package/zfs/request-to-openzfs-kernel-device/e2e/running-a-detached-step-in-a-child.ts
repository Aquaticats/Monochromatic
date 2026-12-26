// Runs one detached guest step in a child process for the detached-step checks.
//
// What:  reads one case from `MVM_STAND_IN_DETACHED_STEP_REQUEST`, resolves the backend from the same module the recipe
//        uses, runs `detachedGuest`, and prints the outcome or the refusal on standard error.
// Why a child: a check kills this process by a signal to show the runner stops the guest's step when it is ended on
//        purpose, and a check must not signal the process that runs every check.

import {
  GUEST_BACKENDS,
  type GuestBackendKind,
} from './guest-backend.ts';
import { detachedGuest, } from './running-a-detached-step-on-the-guest.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Reading one request

/**
 The request one case names.
 */
type DetachedStepRequest = {
  readonly backend: GuestBackendKind;
  readonly log: string;
  readonly logDir: string;
  readonly name: string;
  readonly script: string;
  readonly timeout: number;
};

/**
 Whether a caught or parsed value is one case's request.

 @param value - value to inspect

 @returns whether it holds every field with the expected type
 */
function isDetachedStepRequest(value: unknown,): value is DetachedStepRequest {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if ((!('backend' in value)) || ((typeof value.backend) !== 'string'))
    return false;
  if ((!('log' in value)) || ((typeof value.log) !== 'string'))
    return false;
  if ((!('logDir' in value)) || ((typeof value.logDir) !== 'string'))
    return false;
  if ((!('name' in value)) || ((typeof value.name) !== 'string'))
    return false;
  if ((!('script' in value)) || ((typeof value.script) !== 'string'))
    return false;
  return ('timeout' in value) && ((typeof value.timeout) === 'number');
}

/**
 The request one case names, read once from the environment.
 */
const parsed: unknown = JSON.parse(
  process.env
    .MVM_STAND_IN_DETACHED_STEP_REQUEST
    ?? '{}',
);
if (!isDetachedStepRequest(parsed,))
  throw new Error('the detached-step child got no valid MVM_STAND_IN_DETACHED_STEP_REQUEST',);
/**
 The checked request this child runs.
 */
const request = parsed;

//endregion Reading one request

/**
 The run's options, with only the fields the detached step and its command line read set.
 */
const options: Options = {
  step: 'detached-step-test',
  name: request.name,
  logDir: request.logDir,
  crate: '/unused',
  wrapperCrate: '/unused',
  keepGuest: false,
  vmNeeds: [],
  backend: GUEST_BACKENDS[request.backend],
};

await detachedGuest({
  options,
  script: request.script,
  log: request.log,
  timeout: request.timeout,
},);
console.log('detached step finished',);
