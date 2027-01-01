/**
 Stand-in writer members both verification arms register, and the labels they record.
 @module
 */

import type {
  Api,
  AssistantMessageEventStream,
  Model,
  Provider,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import type { ModelRuntime, } from '@earendil-works/pi-coding-agent';
import { estimateRequestTokens, } from '../dist/final/node/index.mjs';
import { emberModelsFromPiCatalog, } from './ember-model-fixture.ts';
import { WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  immediate,
  MEMBER_KEY,
  rateLimitRefusal,
  type ModelIdentity,
} from './stand-in-pi-fixture.ts';

/**
 Stand-in origin for both members: the extension refuses a quota read whose model origin is not
 NeuralWatt's, so verification makes no request to a provider endpoint.
 */
export const STAND_IN_ORIGIN = 'http://127.0.0.1:0/v1';

/**
 Window and output limit one arm registers both of its members with.
 */
export type WriterLimits = Readonly<{
  contextWindow: number;
  maxTokens: number
}>;

/**
 Limits the first arm registers, the size of a modern DeepSeek lane.
 */
export const REAL_LIMITS: WriterLimits = {
  contextWindow: 1_048_560,
  maxTokens: 65_536,
};

/**
 Limits the held-model arm registers, small enough to sit under Pi's built-in members of the same
 pool, so a stale provisional window cannot pass for the registry's value.
 */
export const HELD_LIMITS: WriterLimits = {
  contextWindow: 100_000,
  maxTokens: 32_768,
};

/**
 Limits the size-refusal arms register, sized the way the record's pool is.

 The answer's room is this arm's output limit, so a request above `contextWindow - maxTokens` is one a
 member refuses while the window it publishes still covers it: the record's member published 524,288
 tokens and refused requests its pool counted below that. The window is deliberately far larger than a
 single request, so Pi's own threshold compaction (`@earendil-works/pi-coding-agent`
 dist/core/settings-defaults.js, `compaction.reserveTokens` 16384, measured against this window) stays
 above the two prompts the handoff arm sends one after the other. Without that room Pi would compact
 the transcript before a second request could reach the size the head refused, and the arm would
 measure Pi's threshold instead of the member's own bound.
 */
export const SIZE_ARM_LIMITS: WriterLimits = {
  contextWindow: 4_000_000,
  maxTokens: 3_400_000,
};

/**
 Size at which the size-refusal arms' members refuse: what the window leaves once the answer's room is
 taken.
 */
export const SIZE_ARM_REFUSAL_TOKENS: number = SIZE_ARM_LIMITS.contextWindow - SIZE_ARM_LIMITS.maxTokens;

/**
 What one stand-in member answers with, given what the host measured of the request.

 A behaviour returns the refusal text for a member that refuses before producing anything, or the empty
 string for one that answers: the empty string, never a nullish value, is how this repository writes
 absence. It is a function rather than a fixed arm so each verifier states the case it measures: the 429
 handoff, a refusal for size, or every member refusing for size.

 The call carries the member's own label and the request's measured size, so a behaviour decides from
 values this repository owns rather than from Pi's mutable model object.
 */
export type MemberBehaviour = (call: {
  readonly label: string;
  readonly requestTokens: number;
}) => string;

/**
 First two writer members, registered as stand-ins before extension loading.
 */
const [refusingMember, answeringMember,] = WRITER_TARGETS;

/**
 The behaviour every earlier arm played: the head refuses a 429, and the member after it answers.

 @param label - member the pool resolved, as `provider/id`

 @returns the head's 429 text, or the empty string for the member that answers

 @example
 ```ts
 const refusal = RATE_LIMIT_AT_THE_HEAD({ label: labelOfMember(refusingMember), requestTokens: 10 });
 assert.notEqual(refusal, '');
 ```
 */
export function RATE_LIMIT_AT_THE_HEAD({ label }: { readonly label: string },): string {
  return label === labelOfMember(refusingMember,)
    ? rateLimitRefusal({ model: refusingMember, },)
    : '';
}

/**
 Exact member label, so two members of one provider stay distinguishable in the call record.

 @param model - physical member Pi dispatched

 @returns `provider/id`

 @example
 ```ts
 labelOfMember({ provider: 'neuralwatt', id: 'deepseek-v4.1-flash' }); // 'neuralwatt/deepseek-v4.1-flash'
 ```
 */
export function labelOfMember(model: ModelIdentity,): string {
  return `${model.provider}/${model.id}`;
}

/**
 One registered arm's members, in the order the pool asks them.
 */
export type StandingMembers = Readonly<{
  refusing: Model<Api>;
  answering: Model<Api>
}>;

/**
 Catalog records one arm registers.

 @param limits - window and output limit both members report

 @returns refusing head and answering member

 @example
 ```ts
 writerMembers({ limits: REAL_LIMITS });
 ```
 */
export function writerMembers({ limits }: { readonly limits: WriterLimits },): StandingMembers {
  return {
    refusing: {
      ...refusingMember,
      baseUrl: STAND_IN_ORIGIN,
      contextWindow: limits.contextWindow,
      maxTokens: limits.maxTokens,
    },
    answering: {
      ...answeringMember,
      baseUrl: STAND_IN_ORIGIN,
      contextWindow: limits.contextWindow,
      maxTokens: limits.maxTokens,
    },
  };
}

/**
 The pool has no need for the fixture's API-specific request path.

 @throws Error when verification reaches the wrong request path
 */
function streamUnsupported(): never {
  throw new Error('Unexpected API-specific request',);
}

/**
 Register one scripted Pi provider holding both writer members: the first refuses, the next answers.

 @param modelRuntime - real registry the extension will read

 @param calls - record every dispatched member's label into

 @param limits - window and output limit both members report

 @returns the members this arm registered

 @example
 ```ts
 await registerWriterProvider({ modelRuntime, calls, limits: REAL_LIMITS });
 ```
 */
export async function registerWriterProvider({
  modelRuntime,
  calls,
  limits,
  behaviour = RATE_LIMIT_AT_THE_HEAD,
  answered,
}: {
  readonly modelRuntime: ModelRuntime;
  readonly calls: string[];
  readonly limits: WriterLimits;
  readonly behaviour?: MemberBehaviour;
  readonly answered?: string[];
},): Promise<StandingMembers> {
  /**
   Members this arm registers, which its streams answer for.
   */
  const members = writerMembers({ limits, },);
  /**
   Every member of the pool as a stand-in: Pi ships built-in catalogs for several of these providers,
   and a built-in member with no credential ends a turn on its own error, so an arm that needs every
   member to answer or refuse must hold all of them.
   */
  const standIns: Model<Api>[] = [];
  for (const target of [
    ...WRITER_TARGETS,
    ...emberModelsFromPiCatalog(),
  ]) {
    standIns.push({
      ...target,
      baseUrl: STAND_IN_ORIGIN,
      contextWindow: limits.contextWindow,
      maxTokens: limits.maxTokens,
    },);
  }
  // A Pi provider holds only the models that carry its own id, so each provider the writer order
  // asks is registered on its own.
  for (const providerId of new Set(standIns.map(function providerOf(target: ModelIdentity,) {
    return target.provider;
  },),)) {
    /**
     The members of this provider the pool asks, in its order.
     */
    const ofThisProvider = standIns.filter(function isOfThisProvider(member: ModelIdentity,) {
      return member.provider === providerId;
    },);
    /**
     Provider object registered with the host.
     */
    const provider: Provider = {
      id: providerId,
      name: providerId,
      getModels() {
        return ofThisProvider;
      },
      auth: {
        apiKey: {
          name: 'Stand-in credential',
          resolve({ credential, }: { readonly credential?: { readonly key?: string; }; }) {
            return Promise.resolve(credential?.key === undefined
              ? undefined
              : {
                auth: { apiKey: credential.key, },
                source: 'test',
              },);
          },
        },
      },
      stream: streamUnsupported,
      streamSimple(
        physical: ModelIdentity,
        context: TranscriptContext,
        options?: SimpleStreamOptions,
      ): AssistantMessageEventStream {
        if (options?.apiKey !== MEMBER_KEY)
          throw new Error('Pi registry did not resolve the stand-in credential',);
        calls.push(labelOfMember(physical,),);
        /**
         Refusal this behaviour gives the member, empty for one that answers.
         */
        const refusal = behaviour({
          label: labelOfMember(physical,),
          requestTokens: estimateRequestTokens(context,),
        },);
        if (refusal === '')
          answered?.push(labelOfMember(physical,),);
        return immediate({
          model: physical,
          ...(refusal === '' ? {} : { errorMessage: refusal, }),
        },);
      },
    };
    modelRuntime.registerNativeProvider(provider,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one provider after another, each with its own key set before the pool asks it; see doc/lint/sequential-awaits.md
    await modelRuntime.setRuntimeApiKey(
      provider.id,
      MEMBER_KEY,
    );
  }
  return members;
}
