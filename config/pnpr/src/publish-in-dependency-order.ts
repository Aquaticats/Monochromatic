import { tagged, } from '@monochromatic-dev/logger-core/ts';
import dedent from 'string-dedent';

import type { PlannedPublish, } from './publish-packed-version.ts';

//region Publishing the planned versions, holding back what depends on a failure

/**
 Logger for each package's outcome.
 */
const moduleLogger = tagged({ tag: 'pnpr-publish', },);

/**
 Publishes every planned version in dependency order.
 One package's failure stops that package and every package depending on it, never the others.
 Names the registry refused in the preflight, and their dependents, wait for a second pass after all other packages.

 @param order - Planned package names, dependencies first.

 @param byName - Planned publish for each name in `order`.

 @param publishOne - Publishes one package, throwing when it was held back or the upload fails.

 @param preflightRefused - Names the registry refused before any build, with the refusal.

 @param recheckRefused - Asks the registry again about deferred names it refused, answering those still refused.

 @param checkItself - Throws when a package may not publish for a reason of its own, which is then reported even when
 a package it depends on is held back too.

 @returns Packages that did not publish, each with the reason.

 @throws Error when `order` holds a name `byName` lacks.

 @example
 ```ts
 await publishInDependencyOrder({ order, byName, publishOne, checkItself, preflightRefused: new Map(), recheckRefused: async () => new Map() });
 ```
 */
export async function publishInDependencyOrder(
  {
    order,
    byName,
    publishOne,
    preflightRefused,
    recheckRefused,
    checkItself,
  }: {
    readonly order: readonly string[];
    readonly byName: ReadonlyMap<string, PlannedPublish>;
    readonly publishOne: (item: PlannedPublish,) => Promise<void>;
    readonly preflightRefused: ReadonlyMap<string, string>;
    readonly recheckRefused: (names: readonly string[],) => Promise<ReadonlyMap<string, string>>;
    readonly checkItself: (item: PlannedPublish,) => void;
  },
): Promise<ReadonlyMap<string, string>> {
  /**
   Packages that failed or were held back, with the reason.
   */
  const failures = new Map<string, string>();
  /**
   Packages held back until the registry refusal retry pass could run.
   */
  const deferred = new Set<string>();

  /**
   Planned publish for a name in the order.

   @param name - Package name.

   @returns Its planned publish.
   */
  function plannedFor(name: string,): PlannedPublish {
    /**
     Planned publish for this name.
     */
    const item = byName.get(name,);
    if (item === undefined)
      throw new Error(`publish order contains unknown package ${name}`,);
    return item;
  }

  /**
   Records a package as held back when a package it depends on did not publish,
   since installing it would ask the registry for a version it does not have.

   @param name - Package name.

   @param item - Its planned publish.

   @returns Whether it was held back.
   */
  function holdBackIfBlocked(
    {
      name,
      item,
    }: {
      readonly name: string;
      readonly item: PlannedPublish;
    },
  ): boolean {
    /**
     Failed dependencies that block this package.
     */
    const blockers = item.dependencyNames
      .filter(function hasFailed(dependency,) {
        return failures.has(dependency,);
      },);
    if (blockers.length === 0)
      return false;
    moduleLogger.warn(`${name}@${item.planned
      .version}: held back, because it depends on ${blockers.join(', ',)}, which this run did not publish`,);
    failures.set(
      name,
      `blocked by ${blockers.join(', ',)}`,
    );
    return true;
  }

  /**
   Records a package as held back when it may not publish for a reason of its own.

   @param name - Package name.

   @param item - Its planned publish.

   @returns Whether it was held back.
   */
  function holdBackForItself(
    {
      name,
      item,
    }: {
      readonly name: string;
      readonly item: PlannedPublish;
    },
  ): boolean {
    try {
      checkItself(item,);
      return false;
    }
    catch (error) {
      moduleLogger.error(`${name}@${item.planned
        .version} failed: ${String(error,)}`,);
      failures.set(
        name,
        String(error,),
      );
      return true;
    }
  }

  /**
   Publishes one package, keeping its failure instead of throwing so the others still publish.

   @param name - Package name.

   @param item - Its planned publish.
   */
  async function publishOrRecord(
    {
      name,
      item,
    }: {
      readonly name: string;
      readonly item: PlannedPublish;
    },
  ): Promise<void> {
    try {
      await publishOne(item,);
    }
    catch (error) {
      moduleLogger.error(`${name}@${item.planned
        .version} failed: ${String(error,)}`,);
      failures.set(
        name,
        String(error,),
      );
    }
  }

  for (const name of order) {
    /**
     Planned publish for this name.
     */
    const item = plannedFor(name,);
    if (holdBackForItself({
      name,
      item,
    },) || holdBackIfBlocked({
      name,
      item,
    },))
      continue;
    /**
     Deferred dependencies that must publish or fail before this package can.
     */
    const deferredBlockers = item.dependencyNames
      .filter(function isDeferred(dependency,) {
        return deferred.has(dependency,);
      },);
    if ((deferredBlockers.length > 0) || preflightRefused.has(name,)) {
      deferred.add(name,);
      continue;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- a package is uploaded after the packages it depends on.
    await publishOrRecord({
      name,
      item,
    },);
  }
  if (deferred.size === 0)
    return failures;
  /**
   Deferred names that remain refused after the deployment retry window.
   */
  const refusedDeferred = [...deferred,]
    .filter(function wasRefused(name,) {
      return preflightRefused.has(name,);
    },);
  /**
   Final refusal outcomes for the deferred names that may clear while the registry redeploys.
   */
  const finalRefusals = refusedDeferred.length === 0
    ? preflightRefused
    : await recheckRefused(refusedDeferred,);
  for (const name of order) {
    if (!deferred.has(name,))
      continue;
    /**
     Planned publish for this name.
     */
    const item = plannedFor(name,);
    if (holdBackIfBlocked({
      name,
      item,
    },))
      continue;
    /**
     Final refusal reason for this package, when the retry pass kept refusing it.
     */
    const refusal = finalRefusals.get(name,);
    if (refusal !== undefined) {
      moduleLogger.error(`${name}@${item.planned
        .version} failed: ${refusal}`,);
      failures.set(
        name,
        refusal,
      );
      continue;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- deferred packages still publish in dependency order.
    await publishOrRecord({
      name,
      item,
    },);
  }
  return failures;
}

/**
 The packages that did not publish only because the push checks have no passed result yet: those the plan marks as
 waiting, and those blocked by nothing but such. The run that follows publishes them, so they end no run red.

 @param failures - Reason by name, as {@link publishInDependencyOrder} records them: a dependency before what depends
 on it.

 @param byName - Planned publish for each name.

 @returns Their names.

 @example
 ```ts
 waitingAmong({ failures: new Map(), byName: new Map() });
 ```
 */
export function waitingAmong(
  {
    failures,
    byName,
  }: {
    readonly failures: ReadonlyMap<string, string>;
    readonly byName: ReadonlyMap<string, PlannedPublish>;
  },
): ReadonlySet<string> {
  /**
   Names found to be only waiting.
   */
  const waiting = new Set<string>();
  for (const name of failures.keys()) {
    /**
     The planned publish of this name.
     */
    const item = byName.get(name,);
    if ((item === undefined) || (item.planned
      .hold
      === 'red'))
      continue;
    /**
     Its dependencies that did not publish.
     */
    const blockers = item.dependencyNames
      .filter(function hasFailed(dependency,) {
        return failures.has(dependency,);
      },);
    if ((item.planned
      .hold
      === 'waiting') || ((blockers.length > 0) && blockers.every(function isWaiting(dependency,) {
        return waiting.has(dependency,);
      },)))
      waiting.add(name,);
  }
  return waiting;
}

/**
 Error text that ends an incomplete run, naming every package that did not publish and why.

 @param failures - Reason by package name.

 @returns Message of the error the run throws.

 @example
 ```ts
 publishFailureMessage(new Map([['@monochromatic-dev/x', 'blocked by @monochromatic-dev/y']]));
 ```
 */
export function publishFailureMessage(failures: ReadonlyMap<string, string>,): string {
  /**
   One entry per package whose publish failed, naming the package and why.
   */
  const failureLines = [...failures,].map(function toLine([
    name,
    reason,
  ]: readonly [
    string,
    string
  ],) {
    return `- ${name}: ${reason}`;
  },)
    .join('\n',);
  return dedent`
    pnpr publish incomplete; fix each package or add it to PNPR_EXCLUDED_PACKAGES in package/config/pnpr/src/generated-config-settings.ts:
    ${failureLines}
  `;
}

//endregion Publishing the planned versions, holding back what depends on a failure
