import { FORBIDDEN_RETRY_DELAY_MS, } from './publish-retry.ts';
import type { PnprPublishTarget, } from './publish-plan.ts';

//region Registry trust probe before building a package

/**
 Malformed publish body the trust probe sends.

 pnpr checks a workload credential's package list before its publish handler runs
 (`pnpr/crates/pnpr/src/server/authentication.rs:188` and `pnpr/crates/pnpr/src/server/oidc.rs:147`
 at pnpm `f38f11e`), and the handler rejects a non-object `_attachments` value in
 `validate_publish_doc` (`pnpr/crates/pnpr/src/server/publishing/attachments.rs:56` calling
 `pnpr/crates/storage/src/publish.rs:47`, rejected at `:54`) before taking the package lock or
 writing storage (`pnpr/crates/pnpr/src/server/publishing.rs:208` and `:210` at the same commit).
 A trusted name therefore answers 400 and an untrusted one answers 403 without changing registry
 state.

 @example
 ```ts
 const body = JSON.stringify({ _attachments: 7 });
 ```
 */
const TRUST_PROBE_BODY = JSON.stringify({ _attachments: 7, },);

/**
 HTTP status pnpr returns when the workload admits a package name and the probe body is rejected.

 `RegistryError::BadRequest` maps to 400 in `pnpr/crates/error/src/lib.rs:472` at pnpm `f38f11e`.

 @example
 ```ts
 response.status === HTTP_BAD_REQUEST;
 ```
 */
const HTTP_BAD_REQUEST = 400;

/**
 HTTP status pnpr returns when the workload credential does not list the package name.

 `RegistryError::Forbidden` maps to 403 in `pnpr/crates/error/src/lib.rs:483` at pnpm `f38f11e`.

 @example
 ```ts
 response.status === HTTP_FORBIDDEN;
 ```
 */
const HTTP_FORBIDDEN = 403;

/**
 Error for a package name the running registry refuses to accept from the publishing workload.

 The registry answered HTTP 403, which pnpr returns when a workload credential names a package its
 loaded `config.yaml` does not list (`pnpr/crates/pnpr/src/server/oidc.rs:162` at pnpm `f38f11e`).
 */
export class PnprPublishRefusedError extends Error {
  /**
   Package name the registry refused.
   */
  readonly packageName: string;

  /**
   HTTP status of the refusal.
   */
  readonly status: number;

  /**
   Creates the error naming the package, the refusal status, and the deployment checks that explain it.

   @param packageName - Package name the registry refused.

   @param status - HTTP status of the refusal.

   @example
   ```ts
   throw new PnprPublishRefusedError({ packageName: '@monochromatic-dev/example-core', status: 403 });
   ```
   */
  constructor(
    {
      packageName,
      status,
    }: {
      readonly packageName: string;
      readonly status: number;
    },
  ) {
    super(
      `pnpr refuses a publish for ${packageName} with HTTP ${status} before any build: the running registry's config.yaml does not list this package in its OIDC workload allow list, so either the registry is still redeploying the config change or its Coolify deployment has not picked it up. `
        + 'Check the deployment with doc/troubleshooting/pnpr-config-change-not-redeployed.md.',
    );
    this.name = 'PnprPublishRefusedError';
    this.packageName = packageName;
    this.status = status;
  }
}

/**
 Error for a trust probe the registry did not answer with its admitted or refused status.
 */
export class PnprPublishProbeError extends Error {
  /**
   Package name the probe checked.
   */
  readonly packageName: string;

  /**
   HTTP status the registry answered.
   */
  readonly status: number;

  /**
   Creates the error naming the package and unexpected status.

   @param packageName - Package name the probe checked.

   @param status - HTTP status the registry answered.

   @example
   ```ts
   throw new PnprPublishProbeError({ packageName: '@monochromatic-dev/example-core', status: 401 });
   ```
   */
  constructor(
    {
      packageName,
      status,
    }: {
      readonly packageName: string;
      readonly status: number;
    },
  ) {
    super(
      `pnpr answered the trust probe for ${packageName} with HTTP ${status}; a name the registry trusts answers 400 for the probe's malformed publish body.`,
    );
    this.name = 'PnprPublishProbeError';
    this.packageName = packageName;
    this.status = status;
  }
}

/**
 Asks the running registry whether its workload allow list accepts a package name, without building
 a package or changing registry state.

 Throws {@link PnprPublishRefusedError} when pnpr refuses the workload publish with HTTP 403, returns
 when pnpr admits the workload and rejects the deliberately malformed body with HTTP 400, and throws
 {@link PnprPublishProbeError} for any other status.

 @param origin - Registry origin from the generated config.

 @param target - Registry target read from the generated config.

 @param name - Package name to check.

 @param token - Workload credential for that registry.

 @throws {@link PnprPublishRefusedError} when pnpr answers HTTP 403 for the package name.

 @throws {@link PnprPublishProbeError} when pnpr answers another status the probe cannot classify.

 @example
 ```ts
 await probePnprPublishTrust({ origin: 'https://pnpr.c.aquati.cat', target, name: '@monochromatic-dev/or-throw-core', token });
 ```
 */
export async function probePnprPublishTrust(
  {
    origin,
    target,
    name,
    token,
  }: {
    readonly origin: string;
    readonly target: PnprPublishTarget;
    readonly name: string;
    readonly token: string;
  },
): Promise<void> {
  /**
   Package name encoded as npm's scoped publish path spells it.
   */
  const encodedName = name.replace(
    '/',
    '%2f',
  );
  /**
   Registry URL of the package name.
   */
  const url = `${origin}/npm/~${target.registryName}/${encodedName}`;
  /**
   Registry's answer to the malformed publish attempt.
   */
  const response = await fetch(
    url,
    {
      method: 'PUT',
      headers: {
        authorization: `Bearer ${token}`,
        'content-type': 'application/json',
      },
      body: TRUST_PROBE_BODY,
    },
  );
  if (response.status === HTTP_BAD_REQUEST)
    return;
  if (response.status === HTTP_FORBIDDEN)
    throw new PnprPublishRefusedError({
      packageName: name,
      status: response.status,
    },);
  throw new PnprPublishProbeError({
    packageName: name,
    status: response.status,
  },);
}

//endregion Registry trust probe before building a package

//region Preflight a batch of package names before the first build

/**
 Result of one preflight pass: package names the registry cannot accept, each with its refusal text.
 */
export type PublishTrustPreflight = {
  /**
   Packages that stay refused, keyed by package name, with the refusal message.
   */
  readonly failures: ReadonlyMap<string, string>;
};

/**
 One package's answer from a probe round.
 */
type TrustProbeOutcome =
  | {
    readonly name: string;
    readonly kind: 'admitted';
  }
    | {
      readonly name: string;
      readonly kind: 'refused';
      readonly error: PnprPublishRefusedError;
    }
    | {
      readonly name: string;
      readonly kind: 'failed';
      readonly error: string;
    };

/**
 Probes every pending package name once with one fresh workload credential.

 @param origin - Registry origin from the generated config.

 @param target - Registry target read from the generated config.

 @param pending - Package names not yet admitted by an earlier round.

 @param requestToken - Requests one workload credential for this round.

 @returns One outcome per pending name in the same order.

 @example
 ```ts
 await probePendingNamesOnce({ origin, target, pending: packageNames, requestToken });
 ```
 */
async function probePendingNamesOnce(
  {
    origin,
    target,
    pending,
    requestToken,
  }: {
    readonly origin: string;
    readonly target: PnprPublishTarget;
    readonly pending: readonly string[];
    readonly requestToken: () => Promise<string>;
  },
): Promise<readonly TrustProbeOutcome[]> {
  /**
   Fewer or more responses than pending names would misidentify which name was refused.
   */
  if (pending.length === 0)
    return [];
  /**
   Fresh workload credential shared by this round's quick probes.
   */
  const token = await requestToken();
  return Promise.all(pending.map(async function probeOne(name,): Promise<TrustProbeOutcome> {
    try {
      await probePnprPublishTrust({
        origin,
        target,
        name,
        token,
      },);
      return {
        name,
        kind: 'admitted',
      };
    }
    catch (error: unknown) {
      if (error instanceof PnprPublishRefusedError) {
        return {
          name,
          kind: 'refused',
          error,
        };
      }
      return {
        name,
        kind: 'failed',
        error: String(error,),
      };
    }
  },),);
}

/**
 Runs one preflight round and recurses into the refused names while the retry window allows.

 @param origin - Registry origin from the generated config.

 @param target - Registry target read from the generated config.

 @param pending - Package names this round probes.

 @param requestToken - Requests one fresh workload credential per round.

 @param deadline - Epoch milliseconds after which no retry starts.

 @param now - Current epoch milliseconds.

 @param sleep - Pause implementation.

 @param onRetry - Reports each retry round before its pause.

 @param retriesStarted - Retry rounds already run before this round.

 @returns Permanent failures keyed by package name.

 @example
 ```ts
 await runPreflightRounds({ origin, target, pending: packageNames, requestToken, deadline, now, sleep, onRetry, retriesStarted: 0 });
 ```
 */
async function runPreflightRounds(
  {
    origin,
    target,
    pending,
    requestToken,
    deadline,
    now,
    sleep,
    onRetry,
    retriesStarted,
  }: {
    readonly origin: string;
    readonly target: PnprPublishTarget;
    readonly pending: readonly string[];
    readonly requestToken: () => Promise<string>;
    readonly deadline: number;
    readonly now: () => number;
    readonly sleep: (milliseconds: number) => Promise<unknown>;
    readonly onRetry: (retry: {
      readonly packageNames: readonly string[];
      readonly retryNumber: number;
      readonly delayMs: number;
    },) => void;
    readonly retriesStarted: number;
  },
): Promise<PublishTrustPreflight> {
  /**
   Answers for this round's pending names.
   */
  const outcomes = await probePendingNamesOnce({
    origin,
    target,
    pending,
    requestToken,
  },);
  /**
   Failures that stand at the end of this round.
   */
  const failures = new Map<string, string>();
  /**
   Refused names that may clear while the registry redeploys.
   */
  const retryable: string[] = [];
  for (const outcome of outcomes) {
    if (outcome.kind === 'admitted')
      continue;
    failures.set(
      outcome.name,
      outcome.kind === 'refused' ? String(outcome.error,) : outcome.error,
    );
    if (outcome.kind === 'refused')
      retryable.push(
        outcome.name,
      );
  }
  /**
   Retries whose pauses fit before the deadline, fixed when the preflight starts.
   */
  const retryCount = Math.max(
    0,
    Math.floor((deadline - now()) / FORBIDDEN_RETRY_DELAY_MS,),
  );
  if ((retryable.length === 0) || (retriesStarted >= retryCount))
    return { failures, };
  /**
   Retry round number reported after this round.
   */
  const retryNumber = retriesStarted + 1;
  onRetry({
    packageNames: retryable,
    retryNumber,
    delayMs: FORBIDDEN_RETRY_DELAY_MS,
  },);
  await sleep(FORBIDDEN_RETRY_DELAY_MS,);
  return runPreflightRounds({
    origin,
    target,
    pending: retryable,
    requestToken,
    deadline,
    now,
    sleep,
    onRetry,
    retriesStarted: retryNumber,
  },);
}

/**
 Probes every planned package name against the running registry before any package builds.

 Names the registry admits are dropped from the pending set. A refusal is retried with the configured
 pause until the run's redeploy window closes, so a push that adds a name can still see the new
 trust list load; after the window the refusal stays a failure and the caller publishes the other
 packages.

 @param origin - Registry origin from the generated config.

 @param target - Registry target read from the generated config.

 @param packageNames - Package names the run plans to build and publish.

 @param requestToken - Requests a fresh workload credential for one probe round.

 @param deadline - Epoch milliseconds after which no retry starts.

 @param now - Current epoch milliseconds.

 @param sleep - Pause implementation.

 @param onRetry - Reports each retry round before its pause.

 @returns Permanent failures keyed by package name.

 @example
 ```ts
 const { failures } = await preflightPnprPublishTrust({ origin, target, packageNames, requestToken, deadline, now: Date.now, sleep: wait, onRetry });
 ```
 */
export function preflightPnprPublishTrust(
  {
    origin,
    target,
    packageNames,
    requestToken,
    deadline,
    now,
    sleep,
    onRetry,
  }: {
    readonly origin: string;
    readonly target: PnprPublishTarget;
    readonly packageNames: readonly string[];
    readonly requestToken: () => Promise<string>;
    readonly deadline: number;
    readonly now: () => number;
    readonly sleep: (milliseconds: number) => Promise<unknown>;
    readonly onRetry: (retry: {
      readonly packageNames: readonly string[];
      readonly retryNumber: number;
      readonly delayMs: number;
    },) => void;
  },
): Promise<PublishTrustPreflight> {
  return runPreflightRounds({
    origin,
    target,
    pending: packageNames,
    requestToken,
    deadline,
    now,
    sleep,
    onRetry,
    retriesStarted: 0,
  },);
}

//endregion Preflight a batch of package names before the first build
