/**
 Disposable pi host machinery for gated verification.

 Split out of `verify-host.ts` so the assertion file stays inside the line budget.
 Everything here is verification-only: pi loads `verify-probe.ts` directly from source,
 and the package entry never imports this module.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  dirname,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 Wall-clock bound for one disposable host run.
 */
const HOST_TIMEOUT_MS = 120_000;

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

/**
 Outcome of parsing one stderr line.
 */
type LineParse = {
  /**
   Parsed record, when the line was JSON.
   */
  readonly record?: unknown;
  /**
   Text of the parse failure, when the line was not JSON.
   */
  readonly malformed?: string;
};

/**
 Output one disposable host run produced.
 */
export type HostRun = {
  /**
   Everything the host wrote to stdout.
   */
  readonly stdout: string;
  /**
   Everything the host wrote to stderr.
   */
  readonly stderr: string;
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
 modelsJsonFixture({ provider: 'openai-codex', modelId: 'gpt-6-luna', contextWindow: 750_000 });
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
 Resolve the installed pi CLI entry from the package's own bin metadata layout.

 @returns absolute path of pi's bundled CLI script

 @example
 ```typescript
 piCliPath(); // '/.../pi-coding-agent/dist/bundle/cli.js'
 ```
 */
export function piCliPath(): string {
  /**
   Package entry the resolver reports, which sits beside the bundled CLI.
   */
  const packageEntry = fileURLToPath(import.meta.resolve('@earendil-works/pi-coding-agent'),);
  return join(
    dirname(packageEntry,),
    'bundle',
    'cli.js',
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
export async function createDisposableHome(
  {
    modelsJson,
  }: {
    readonly modelsJson: string;
  },
): Promise<{
  readonly root: string;
  readonly home: string;
  readonly agentDir: string;
}> {
  /**
   Throwaway root holding everything this run writes.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'pi-model-retirement-host-',
  ),);
  /**
   Home the host process sees.
   */
  const home = join(
    root,
    'home',
  );
  /**
   Agent directory the host reads settings and models from.
   */
  const agentDir = join(
    home,
    '.pi',
    'agent',
  );
  await mkdir(
    agentDir,
    { recursive: true, },
  );
  await writeFile(
    join(
      agentDir,
      'models.json',
    ),
    modelsJson,
  );
  return {
    root,
    home,
    agentDir,
  };
}

/**
 Delete a throwaway root, ignoring a directory that is already gone.

 @param root - directory to remove

 @example
 ```typescript
 await removeDisposableHome({ root });
 ```
 */
export async function removeDisposableHome(
  {
    root,
  }: {
    readonly root: string;
  },
): Promise<void> {
  await rm(
    root,
    {
      recursive: true,
      force: true,
    },
  );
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
 Parse one stderr line, keeping the failure text instead of discarding it.

 @param line - one line of host stderr

 @returns the parsed record, or the reason the line was not JSON

 @example
 ```typescript
 parseJsonLine({ line: '{}' }); // { record: {} }
 ```
 */
function parseJsonLine({ line, }: { readonly line: string; },): LineParse {
  try {
    return { record: JSON.parse(line,) as unknown, };
  } catch (error) {
    return { malformed: caughtValueText(error,), };
  }
}

/**
 Test whether an unknown value is one chat model the probe reported.

 @param value - element of a snapshot's chat model list

 @returns whether the value carries every field the assertions key on

 @example
 ```typescript
 isProbedModel({ provider: 'azure', api: 'azure-openai-responses', id: 'gpt-4.1' }); // false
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
  /**
   Snapshots collected so far.
   */
  const snapshots: Snapshot[] = [];
  for (const line of stderr.split('\n',)) {
    if (!line.includes(PROBE_MARKER,))
      continue;
    /**
     Parse outcome for this line.
     */
    const parsed = parseJsonLine({ line, },);
    if (isSnapshot(parsed.record,))
      snapshots.push(parsed.record,);
  }
  return snapshots;
}

//endregion Output parsing

//region Host run

/**
 Run one disposable pi host with its stdin closed.

 Closing stdin is what makes RPC mode start a session and then exit on its own, since an
 idle pipe would hold the host open until the watchdog fired. Both output streams are
 consumed to end of file, which is when the child has exited.

 @param args - pi CLI arguments following the node executable

 @param cwd - directory the host runs in

 @param env - environment the host sees

 @returns everything the host wrote to both streams

 @example
 ```typescript
 await runDisposableHost({ args, cwd, env });
 ```
 */
export async function runDisposableHost(
  {
    args,
    cwd,
    env,
  }: {
    readonly args: readonly string[];
    readonly cwd: string;
    readonly env: NodeJS.ProcessEnv;
  },
): Promise<HostRun> {
  /**
   Host child process, killed by the watchdog signal when it overruns.
   */
  const child = spawn(
    process.execPath,
    args,
    {
      cwd,
      env,
      signal: AbortSignal.timeout(HOST_TIMEOUT_MS,),
    },
  );
  /**
   Captured output, started before stdin closes so nothing is missed.
   */
  const outputs = Promise.all([
    text(child.stdout,),
    text(child.stderr,),
  ],);
  child.stdin
    .end();
  /**
   Both streams read to end of file.
   */
  const [stdout, stderr,] = await outputs;
  return {
    stdout,
    stderr,
  };
}

//endregion Host run
