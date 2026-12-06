/**
 The gated host task's keys, identities, and outcome record.

 Split from the claims themselves so each file holds one subject: this one turns what the
 probe reported and what the rule decided into comparable identities, and records each
 claim's outcome with the measured value behind it.

 Verification-only: the package entry never imports this module.

 @module
 */

import type {
  ProbedModel,
  Snapshot
} from './disposable-host.ts';
import type { Retirement, } from './retirement-rule.ts';

//region Types

/**
 Assertion outcomes collected during one run.
 */
export type Checks = {
  /**
   Claims that held, each with the measured value behind it.
   */
  readonly passes: string[];
  /**
   Claims that did not hold, each with the measured value behind it.
   */
  readonly failures: string[];
};

//endregion Types

//region Keys

/**
 Render one model's identity as a key both snapshots and the catalog can be read by.

 @param provider - provider owning the model

 @param api - API type the model is served under

 @param id - model id

 @returns provider, API, and id in one string

 @example
 ```typescript
 modelKey({ provider: 'azure', api: 'azure-openai-responses', id: 'gpt-4.1' });
 ```
 */
export function modelKey(
  {
    provider,
    api,
    id,
  }: {
    readonly provider: string;
    readonly api: string;
    readonly id: string;
  },
): string {
  return `${provider}/${api}/${id}`;
}

/**
 Render one side of a retirement as the same identity key a snapshot reports.

 @param retirement - retirement naming the provider and API

 @param modelId - id to key, either the retired id or the keeper

 @returns provider, API, and id in one string

 @example
 ```typescript
 retirementKey({ retirement, modelId: retirement.keeperId });
 ```
 */
export function retirementKey(
  {
    retirement,
    modelId,
  }: {
    readonly retirement: Retirement;
    readonly modelId: string;
  },
): string {
  return modelKey({
    provider: retirement.provider,
    api: retirement.api,
    id: modelId,
  },);
}

/**
 Index one snapshot's chat models by identity.

 @param snapshot - snapshot the probe reported

 @returns every model the snapshot listed, keyed by identity

 @example
 ```typescript
 modelsOf({ snapshot: before });
 ```
 */
export function modelsOf(
  {
    snapshot,
  }: {
    readonly snapshot: Snapshot;
  },
): Map<string, ProbedModel> {
  return new Map(snapshot.chatModels
    .map(function keyed(model,) {
      return [
        modelKey(model,),
        model,
      ];
    },),);
}

/**
 Name the first key of a list, so a failure says which model it was.

 @param keys - keys that did not hold

 @returns an empty string for an empty list, or the first key prefixed for reading

 @example
 ```typescript
 firstNamed({ keys: ['azure/azure-openai-responses/gpt-4.1'] });
 ```
 */
export function firstNamed({ keys, }: { readonly keys: readonly string[]; },): string {
  /**
   First key of the list, when it holds one.
   */
  const first = keys.at(0,);
  return first === undefined ? '' : `, first: ${first}`;
}

//endregion Keys

//region Recording

/**
 Record one assertion outcome.

 The outcome travels as one object so a claim and its measured value are written once,
 where the two are still in scope.

 @param checks - collector the outcome is written to

 @param label - what the assertion claims

 @param result - whether the claim held, with the measured value behind it

 @example
 ```typescript
 check({ checks, label: 'catalog shrank', result: { ok: true, detail: '1666 -> 1095' } });
 ```
 */
export function check(
  {
    checks,
    label,
    result,
  }: {
    readonly checks: Checks;
    readonly label: string;
    readonly result: {
      readonly ok: boolean;
      readonly detail: string;
    };
  },
): void {
  if (result.ok)
    checks.passes
      .push(`${label}: ${result.detail}`,);
  else
    checks.failures
      .push(`${label}: ${result.detail}`,);
}

//endregion Recording
