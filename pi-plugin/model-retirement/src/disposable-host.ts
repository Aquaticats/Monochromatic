/**
 Disposable pi host inputs for gated verification.

 The run itself, the throwaway home, and the probe line reader come from
 `@monochromatic-dev/pi-shared-extension-verification`. This file holds what
 model retirement states to them: the home prefix, the fixture models file, the
 probe marker, and the shape of the snapshot the probe reports.
 Split out of `verify-host.ts` so the assertion file stays inside the line budget.
 Everything here is verification-only: pi loads `verify-probe.ts` directly from source,
 and the package entry never imports this module.

 @module
 */

import {
  createDisposableHome as createSharedDisposableHome,
  readProbeSnapshots,
  type DisposablePiHome,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants

/**
 Prefix of the throwaway root this plugin's host runs in.
 */
const HOME_PREFIX = 'pi-model-retirement-host-';

/**
 Context window the disposable host overrides, which is this test's own input.

 The window the catalog declares for the overridden model is read at run time, so a
 catalog bump changes the value the override is told apart from rather than the check.
 */
export const OVERRIDDEN_CONTEXT_WINDOW = 750_000;

/**
 Marker the probe prefixes onto every record it emits.
 */
const PROBE_MARKER = '"probe":"model-retirement"';

//endregion Constants

//region Types

/**
 One chat model as the host's registry reported it.
 */
export type ProbedModel = {
  /**
   Provider owning the model.
   */
  readonly provider: string;
  /**
   API type the model is served under.
   */
  readonly api: string;
  /**
   Model id the registry listed.
   */
  readonly id: string;
  /**
   Context window the registry reported, or -1 when the model declares none.
   */
  readonly contextWindow: number;
  /**
   Thinking levels the model still carries, counted from its level map.
   */
  readonly thinkingLevels: number;
};

/**
 One catalog snapshot the probe reported.
 */
export type Snapshot = {
  /**
   Lifecycle point the snapshot was taken at.
   */
  readonly phase: string;
  /**
   Chat models the registry reported, in registry order.
   */
  readonly chatModels: readonly ProbedModel[];
  /**
   Image models the registry reported.
   */
  readonly imageCount: number;
  /**
   Classifier models the registry reported.
   */
  readonly classifierCount: number;
  /**
   Providers pi returned a configuration for, so the assertions can tell which
   mechanism a provider was filtered through.
   */
  readonly providersWithConfig: readonly string[];
};

//endregion Types

//region Host setup

/**
 Build the `models.json` a disposable host starts with.

 @param provider - provider owning the overridden model

 @param modelId - model the override names, which filtering must keep

 @param contextWindow - window the override sets, as this test's own input

 @returns JSON text carrying one context-window override and no credentials

 @example
 ```typescript
 modelsJsonFixture({ provider: 'hyper', modelId: 'glm-5.3', contextWindow: 750_000 });
 ```
 */
export function modelsJsonFixture(
  {
    provider,
    modelId,
    contextWindow,
  }: {
    readonly provider: string;
    readonly modelId: string;
    readonly contextWindow: number;
  },
): string {
  return JSON.stringify(
    {
      providers: {
        [provider]: {
          modelOverrides: {
            [modelId]: { contextWindow, },
          },
        },
      },
    },
    null,
    2,
  );
}

/**
 Create one throwaway home with an agent directory holding the fixture models file.

 @param modelsJson - contents of the host's `models.json`

 @returns the root to delete afterwards, the home, and the agent directory

 @example
 ```typescript
 const host = await createDisposableHome({ modelsJson });
 ```
 */
export function createDisposableHome(
  {
    modelsJson,
  }: {
    readonly modelsJson: string;
  },
): Promise<DisposablePiHome> {
  return createSharedDisposableHome({
    prefix: HOME_PREFIX,
    files: { 'models.json': modelsJson, },
  },);
}

//endregion Host setup

//region Output parsing

/**
 Test whether an unknown value is one chat model the probe reported.

 @param value - element of a snapshot's chat model list

 @returns whether the value carries every field the assertions key on

 @example
 ```typescript
 isProbedModel({ provider: 'hyper', api: 'openai-completions', id: 'glm-5.3' }); // false
 ```
 */
function isProbedModel(value: unknown,): value is ProbedModel {
  if (!isRecord(value,))
    return false;
  return ((typeof value.provider) === 'string')
    && ((typeof value.api) === 'string')
    && ((typeof value.id) === 'string')
    && ((typeof value.contextWindow) === 'number')
    && ((typeof value.thinkingLevels) === 'number');
}

/**
 Test whether an unknown value is one probe snapshot.

 @param value - parsed JSON record from host stderr

 @returns whether the record carries every field the assertions read

 @example
 ```typescript
 isSnapshot({ phase: 'session_start', chatModels: [] }); // false
 ```
 */
function isSnapshot(value: unknown,): value is Snapshot {
  if (!isRecord(value,))
    return false;
  if (value.probe !== 'model-retirement')
    return false;
  if ((typeof value.phase) !== 'string')
    return false;
  if ((typeof value.imageCount) !== 'number')
    return false;
  if ((typeof value.classifierCount) !== 'number')
    return false;
  if (!Array.isArray(value.providersWithConfig,))
    return false;
  if (!value.providersWithConfig
    .every(function isName(name,) {
      return (typeof name) === 'string';
    },)) {
    return false;
  }
  if (!Array.isArray(value.chatModels,))
    return false;
  return value.chatModels
    .every(isProbedModel,);
}

/**
 Read the snapshots a host run reported.

 @param stderr - everything the host wrote to stderr

 @returns snapshots in emission order

 @example
 ```typescript
 readSnapshots({ stderr: run.stderr });
 ```
 */
export function readSnapshots({ stderr, }: { readonly stderr: string; },): Snapshot[] {
  return readProbeSnapshots({
    stderr,
    marker: PROBE_MARKER,
    isSnapshot,
  },);
}

//endregion Output parsing
