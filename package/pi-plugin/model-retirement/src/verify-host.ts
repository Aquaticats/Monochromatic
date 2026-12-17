/**
 Gated disposable-host verification for model retirement.

 Boots a real pi host in a throwaway home with a credential-free `models.json` that
 overrides one context window, loads the probe extension before the built one, and
 asserts what filtering a live catalog actually did. Gated by
 `PI_MODEL_RETIREMENT_VERIFY_HOST=1` so ordinary runs never spawn a host.

 Every id, provider, and context window asserted here is read from the catalog pi has
 installed, and the retirement and its keeper come from this package's own rule, so a
 catalog that moves changes what the run looks at and never whether it holds. What the
 run asserts lives in the claim modules beside it: `verify-host-filtering-claims.ts`,
 `verify-host-mechanism-claims.ts`, and their keys in `verify-host-claim-support.ts`.

 @module
 */

import { fileURLToPath, } from 'node:url';
import {
  createDisposableHome,
  modelsJsonFixture,
  OVERRIDDEN_CONTEXT_WINDOW,
  piCliPath,
  readSnapshots,
  removeDisposableHome,
  runDisposableHost,
} from './disposable-host.ts';
import { chooseHostTargets, } from './host-verification-targets.ts';
import {
  readInstalledCatalog,
  toCatalogEntries,
} from './installed-catalog.ts';
import {
  modelsOf,
  type Checks,
} from './verify-host-claim-support.ts';
import {
  assertNoProviderSkipped,
  assertOtherModelTypes,
  assertRetirements,
} from './verify-host-filtering-claims.ts';
import {
  assertOverride,
  assertWrapped,
} from './verify-host-mechanism-claims.ts';
import { decideRetirements, } from '../dist/final/node/index.mjs';

//region Constants

/**
 Environment variable that arms this verification.
 */
const GATE_VARIABLE = 'PI_MODEL_RETIREMENT_VERIFY_HOST';

/**
 Character count of stderr quoted when the host reports no snapshots.
 */
const STDERR_TAIL_CHARS = 1_200;

//endregion Constants

//region Verification

/**
 Read the installed catalog, boot one host, and assert what filtering did to it.

 @returns one line per assertion that passed

 @throws listing every assertion that failed, so one run reports the whole picture

 @example
 ```typescript
 console.log(await verifyInDisposableHost());
 ```
 */
async function verifyInDisposableHost(): Promise<string[]> {
  /**
   Catalog pi has installed, which decides what this run looks at.
   */
  const catalog = await readInstalledCatalog();
  /**
   Rule outcome over the installed chat catalog.
   */
  const decision = decideRetirements({
    entries: toCatalogEntries({ models: catalog.chatModels, },),
  },);
  /**
   Providers, retired ids, keepers, and the overridden model this run asserts over.
   */
  const targets = chooseHostTargets({
    catalog,
    decision,
    overriddenContextWindow: OVERRIDDEN_CONTEXT_WINDOW,
  },);
  /**
   Disposal that removes the throwaway home however this run ends.
   */
  await using cleanup = new AsyncDisposableStack();
  /**
   Throwaway home holding the fixture models file.
   */
  const host = await createDisposableHome({
    modelsJson: modelsJsonFixture({
      provider: targets.override
        .provider,
      modelId: targets.override
        .modelId,
      contextWindow: OVERRIDDEN_CONTEXT_WINDOW,
    },),
  },);
  cleanup.defer(async function removeHost(): Promise<void> {
    await removeDisposableHome({ root: host.root, },);
  },);
  /**
   Probe source, loaded before the built extension so it sees both states.
   */
  const probe = fileURLToPath(new URL(
    'verify-probe.ts',
    import.meta.url,
  ),);
  /**
   Built artifact pi actually loads.
   */
  const extension = fileURLToPath(new URL(
    '../dist/final/node/index.mjs',
    import.meta.url,
  ),);
  /**
   Host run, which exits on its own once stdin closes.
   */
  const run = await runDisposableHost({
    args: [
      piCliPath(),
      '--mode',
      'rpc',
      '--no-extensions',
      '--extension',
      probe,
      '--extension',
      extension,
    ],
    cwd: host.root,
    env: {
      PATH: process.env
        .PATH
        ?? '',
      HOME: host.home,
      PI_CODING_AGENT_DIR: host.agentDir,
      PI_OFFLINE: '1',
      PI_TELEMETRY: '0',
      PI_SKIP_VERSION_CHECK: '1',
    },
  },);
  /**
   Snapshots the probe reported.
   */
  const snapshots = readSnapshots({ stderr: run.stderr, },);
  /**
   Snapshot taken before the retirement pass ran.
   */
  const before = snapshots.find(function isBeforePhase(snapshot,) {
    return snapshot.phase === 'session_start';
  },);
  /**
   Snapshot taken after the retirement pass ran.
   */
  const after = snapshots.find(function isAfterPhase(snapshot,) {
    return snapshot.phase === 'resources_discover';
  },);
  if ((before === undefined) || (after === undefined)) {
    throw new Error(
      `host reported ${String(snapshots.length,)} probe snapshots, needed session_start and resources_discover; stderr tail: ${run.stderr
        .slice(-STDERR_TAIL_CHARS,)}`,
    );
  }
  /**
   Assertion outcomes for this run.
   */
  const checks: Checks = {
    passes: [],
    failures: [],
  };
  /**
   Models the host listed before filtering, keyed by identity.
   */
  const beforeModels = modelsOf({ snapshot: before, },);
  /**
   Models the host listed after filtering, keyed by identity.
   */
  const afterModels = modelsOf({ snapshot: after, },);
  assertRetirements({
    checks,
    before,
    after,
    beforeModels,
    afterModels,
    decision,
    catalog,
  },);
  assertOverride({
    checks,
    beforeModels,
    afterModels,
    targets,
  },);
  assertOtherModelTypes({
    checks,
    before,
    after,
  },);
  assertWrapped({
    checks,
    before,
    beforeModels,
    afterModels,
    wrapped: targets.wrapped,
    catalog,
  },);
  assertNoProviderSkipped({
    checks,
    stderr: run.stderr,
    catalog,
  },);
  if (checks.failures
    .length
    > 0) {
    throw new Error(`disposable host verification failed:\n${checks.failures
      .join('\n',)}`,);
  }
  checks.passes
    .push(`catalog ${catalog.generatedAt} decided ${String(decision.retirements
      .length,)} retirements over ${String(catalog.chatModels
        .length,)} chat models`,);
  return checks.passes;
}

//endregion Verification

//region Entry point

if (process.env[GATE_VARIABLE] !== '1') {
  console.log(`skipped: set ${GATE_VARIABLE}=1 to boot a disposable pi host`,);
} else {
  for (const line of await verifyInDisposableHost())
    console.log(`PASS ${line}`,);
  console.log('model retirement verified in a disposable pi host',);
}

//endregion Entry point
