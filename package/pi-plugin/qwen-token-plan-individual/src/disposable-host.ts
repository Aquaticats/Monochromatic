/**
 Disposable pi host inputs for gated verification.

 The run itself, the throwaway home, and the probe line reader come from
 `@monochromatic-dev/pi-shared-extension-verification`. This file holds what
 the Qwen Token Plan Individual plugin states to them: the home prefix, the
 guarded agent files it writes, the probe marker, and the shape of the snapshot
 the probe reports.
 Everything here is verification-only: pi loads `verify-probe.ts` directly from source,
 and the package entry never imports this module.
 The host runs against a throwaway home under the module-test scratch root,
 never the developer's own `~/.pi`
 (throwaway-only rule in `AGENTS.md`).

 @module
 */

import {
  createDisposableHome as createSharedDisposableHome,
  readProbeSnapshots,
  type DisposablePiHome,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 Prefix of the throwaway root this plugin's host runs in.
 */
const HOME_PREFIX = 'pi-qwen-token-plan-individual-host-';

/**
 Provider route whose override the assertions inspect.
 */
export const TARGET_PROVIDER = 'qwen-token-plan-individual';

/**
 Marker the probe prefixes onto every record it emits,
 derived from the probe's own JSON encoding of {@link TARGET_PROVIDER}.
 */
const PROBE_MARKER = `"probe":${JSON.stringify(TARGET_PROVIDER,)}`;

/**
 Timestamp the guarded fixture files carry,
 fixed so the byte-identity guard compares literal fixtures.
 */
const FIXTURE_TIMESTAMP = '2000-01-01T00:00:00.000Z';

/**
 Agent-directory files the never-persist guard pins byte-for-byte,
 each written with content shaped like the real pi stores
 (`~/.pi/agent` measured 2026-11-11:
 `models-store.json` keys providers with `models`/`checkedAt`/`lastModified`/`etag`,
 `models.json` carries `providers`,
 `settings.json` carries `enabledModels`,
 `auth.json` keys one type-tagged credential per provider).
 The credential is a disposable fixture key,
 so `pi --list-models` treats the route as configured
 and no real secret ever reaches a throwaway home.
 */
export const GUARDED_AGENT_FILES: Readonly<Record<string, string>> = {
  'auth.json': `${JSON.stringify(
    {
    [TARGET_PROVIDER]: {
      type: 'api_key',
      key: 'fixture-key',
    },
  },
    null,
    1
  )}\n`,
  'models-store.json': `${JSON.stringify(
    {
    [TARGET_PROVIDER]: {
      models: [],
      lastModified: FIXTURE_TIMESTAMP,
      etag: 'fixture',
      checkedAt: FIXTURE_TIMESTAMP,
    },
  },
    null,
    1
  )}\n`,
  'models.json': `${JSON.stringify(
    { providers: {}, },
    null,
    1
  )}\n`,
  'settings.json': `${JSON.stringify(
    {
    enabledModels: [`${TARGET_PROVIDER}/qwen3.8-max`],
  },
    null,
    1
  )}\n`,
};

//endregion Constants

//region Types

/**
 One catalog model as the registry reports it.
 */
type ProbeModel = {
  readonly id: string;
  readonly contextWindow: number;
  readonly maxTokens: number;
  readonly reasoning: boolean;
  readonly thinkingLevelCount: number;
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
   Chat models the registry reported in total.
   */
  readonly chatCount: number;
  /**
   Models the registry reports under the override route,
   in registry order.
   */
  readonly routeModels: readonly ProbeModel[];
};

//endregion Types

//region Host setup

/**
 Create one throwaway home whose agent directory holds the guarded fixture
 files.

 @returns the root to delete afterwards, the home, and the agent directory

 @example
 ```typescript
 const host = await createDisposableHome();
 ```
 */
export function createDisposableHome(): Promise<DisposablePiHome> {
  return createSharedDisposableHome({
    prefix: HOME_PREFIX,
    files: GUARDED_AGENT_FILES,
  },);
}

//endregion Host setup

//region Output parsing

/**
 Test whether an unknown value is a plain object record.

 @param value - parsed JSON value

 @returns whether the value can be read by key

 @example
 ```typescript
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Test whether an unknown value is one probe route model.

 @param value - parsed JSON record from host stderr

 @returns whether the record carries every field the assertions read
 */
function isProbeModel(value: unknown,): value is ProbeModel {
  return isRecord(value,)
    && ((typeof value.id) === 'string')
    && ((typeof value.contextWindow) === 'number')
    && ((typeof value.maxTokens) === 'number')
    && ((typeof value.reasoning) === 'boolean')
    && ((typeof value.thinkingLevelCount) === 'number');
}

/**
 Test whether an unknown value is one probe snapshot.

 @param value - parsed JSON record from host stderr

 @returns whether the record carries every field the assertions read

 @example
 ```typescript
 isSnapshot({ phase: 'session_start', chatCount: 1532, routeModels: [] }); // false
 ```
 */
function isSnapshot(value: unknown,): value is Snapshot {
  if (!isRecord(value,))
    return false;
  return (value.probe === TARGET_PROVIDER)
    && ((typeof value.phase) === 'string')
    && ((typeof value.chatCount) === 'number')
    && (Array.isArray(value.routeModels,))
    && (value.routeModels
      .every(isProbeModel));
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
