/**
 Building each endpoint's runtime entry, with its bound and serialized deadline answer ready.
 
 @module
 */

import {
  hookDeadlineMsOrThrow,
  NO_STDOUT,
  serializeHookDeadlineAnswer,
} from '@monochromatic-dev/claude-code-plugin-source/runtime';

import {
  builtInHookMetadata,
  type ErasedHookEntryMetadata,
} from '@monochromatic-dev/claude-code-plugin-source/hook-entry/hook-entry-metadata';

import type { ErasedHookDefinition, } from './hook-types.ts';
import { QUESTION_ANSWER_BOUND_MS, } from './service-units.ts';

/**
 One overridden hook endpoint a test supplies as an ES module URL.
 */
export type HookOverride = Readonly<{
  readonly moduleUrl: string;
}>;

/**
 One endpoint's runtime entry, with its bound and serialized deadline answer ready.
 */
export type EndpointRuntime = {
  readonly deadlineMs: number;
  readonly deadlineBody: string;
  readonly entryModuleUrl?: string;
};

/**
 Loads one test-supplied hook module in the main thread, for its deadline answer only.
 
 @param moduleUrl - module URL of a test fixture
 
 @returns its `hook` export
 
 @throws TypeError when the module exports no hook object
 
 @example
 ```ts
 await loadHookModule('file:///tmp/stand-in-hook.mjs');
 ```
 */
async function loadHookModule(moduleUrl: string,): Promise<ErasedHookDefinition> {
  /**
   Module namespace the import answered.
   */
  const module: unknown = await import(moduleUrl,);
  /**
   Hook object the module exports.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a test fixture module exports the object this service and the test agree on
  const {hook,} = (module as { readonly hook?: ErasedHookDefinition; });
  if ((hook === undefined) || ((typeof hook) !== 'object')
    || (hook === null))
    throw new TypeError('a hook module exports no hook object',);
  return hook;
}

/**
 Builds the runtime entry of one endpoint.
 
 @param endpoint - endpoint path its manifest answers
 
 @param builtIn - built-in erased definition for that endpoint
 
 @param override - test hook module URL replacing the built-in entry
 
 @returns the endpoint's runtime entry
 
 @example
 ```ts
 await endpointRuntimeOf({ endpoint: '/guardrail', builtIn });
 ```
 */
async function endpointRuntimeOf({
  endpoint: _endpoint,
  builtIn,
  override,
}: {
  readonly endpoint: string;
  readonly builtIn: ErasedHookEntryMetadata;
  readonly override?: HookOverride;
},): Promise<EndpointRuntime> {
  /**
   Definition this endpoint runs.
   */
  const hook = override === undefined ? builtIn : await loadHookModule(override.moduleUrl,);
  /**
   Bound this endpoint's own entry gives its judgments.
   */
  const entryDeadlineMs = hookDeadlineMsOrThrow({
    name: hook.name,
    ...(hook.deadlineMs === undefined ? {} : { deadlineMs: hook.deadlineMs, }),
  },);
  /**
   Bound this endpoint's judgments get: the entry's own bound or the service's arrival bound, whichever is shorter.
   */
  const deadlineMs = Math.min(
    entryDeadlineMs,
    QUESTION_ANSWER_BOUND_MS,
  );
  /**
   Serialized answer this endpoint gives when its bound is met.
   */
  const serialized = serializeHookDeadlineAnswer({
    name: hook.name,
    deadlineMs,
    ...(hook.deadlineAnswer === undefined ? {} : { deadlineAnswer: hook.deadlineAnswer, }),
    writer: hook.writer,
  },);
  return {
    deadlineMs,
    deadlineBody: serialized === NO_STDOUT ? '' : serialized,
    ...(override === undefined ? {} : { entryModuleUrl: override.moduleUrl, }),
  };
}

/**
 Builds the runtime entry of every endpoint this service answers.
 
 @param overrides - test hook module URLs replacing built-in entries
 
 @returns endpoint path to its runtime entry
 
 @throws RangeError when an override names an endpoint the service does not answer
 
 @example
 ```ts
 await buildEndpointRuntimes(undefined);
 ```
 */
async function buildEndpointRuntimes(
  overrides?: Readonly<Record<string, HookOverride>>,
): Promise<ReadonlyMap<string, EndpointRuntime>> {
  /**
   The two built-in endpoint definitions.
   */
  const builtIns = builtInHookMetadata();
  if (overrides !== undefined) {
    for (const endpoint of Object.keys(overrides,)) {
      if (!builtIns.has(endpoint,))
        throw new RangeError(`unknown hook endpoint override ${endpoint}`,);
    }
  }
  /**
   Runtime entries by endpoint path.
   */
  const runtimes = new Map<string, EndpointRuntime>();
  await Promise.all([...builtIns].map(async function addRuntime([endpoint, builtIn,],): Promise<void> {
    /**
     Test override for this endpoint, when one was handed in.
     */
    const override = overrides?.[endpoint];
    runtimes.set(
      endpoint,
      await endpointRuntimeOf({
        endpoint,
        builtIn,
        ...(override === undefined ? {} : { override, }),
      },),
    );
  },),);
  return runtimes;
}

export { buildEndpointRuntimes, };
