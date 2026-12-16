/**
 Dispatch entry failures and the catalog's advertised limits at the built provider boundary.
 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, {
  PI_FALLBACK_CONTEXT_WINDOW,
  PI_FALLBACK_MAX_TOKENS,
} from '../dist/final/node/index.mjs';
import { WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  PHYSICAL_MODELS,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/** States that cannot legally reach inference. */
const UNDISPATCHABLE = {
  'before starting a session': { startSession: false, message: 'requires a started Pi session', },
  'with an unknown virtual model': { id: 'unknown-model', message: 'Unknown rate-limit-fallback model', },
// The writer pool's head is the qwen plan's member since 2026-11-26, so the stub returns a record of
  // another pool: a catalog answer that is not the member asked for.
  'with a mismatched registry model': { findModel: () => PHYSICAL_MODELS[0], message: 'Pi registry returned a different model', },
  'without any registered member': { models: [], message: 'No writer-pool member is registered in Pi', },
  // The pool table is a lookup over the package's own pools, so a key only an object prototype
  // carries is no pool either.
  'with an inherited object key': { id: 'constructor', message: 'Unknown rate-limit-fallback model: constructor', },
  'with the prototype key': { id: '__proto__', message: 'Unknown rate-limit-fallback model: __proto__', },
} as const;

/**
 Writer members the catalog cases register with their own limits.

 @param limits - window and output limit one case reports

 @param index - which writer member to base the record on

 @returns catalog record carrying those limits
 */
function memberWithLimits({
  limits,
  index,
}: {
  readonly limits: { readonly contextWindow: number; readonly maxTokens: number };
  readonly index: 0 | 1;
},) {
  return {
    ...WRITER_TARGETS[index],
    ...limits,
  };
}

/**
 Window and output limit one catalog case advertises, in the order its members are registered.

 @param models - catalog records the fixture registers

 @returns writer entry Pi would read
 */
async function writerEntryFor(models: ReturnType<typeof memberWithLimits>[],) {
  const { provider, } = await fixture({
    extension,
    models,
    play({ model, }) { return immediate({ model, },); },
  },);
  const [writerEntry,] = provider.getModels();
  return writerEntry;
}

/** One test case per entry the provider must refuse before it asks any member. */
const REJECTIONS = Object.entries(UNDISPATCHABLE,).map(function invalidEntry([label, entry,],) {
  return it({
    name: `returns a terminal setup error ${label}`,
    fn: async function rejectEntry() {
      const { provider, calls, options, } = await fixture({
        extension,
        ...entry,
        play({ model, }) { return immediate({ model, },); },
      },);
      const writer = poolModel({ provider, id: 'writer-pool', },);
      const model = ('id' in entry) ? { ...writer, id: entry.id, } : writer;
      const { result, } = await collect(provider.stream(model, TRANSCRIPT, options,),);
      expect(result.stopReason,).toBe('error',);
      expect(result.errorMessage,).toContain(entry.message,);
      expect(calls,).toEqual([],);
    },
  },);
},);

/** Catalog cases: the limits Pi reads before a member is dispatched. */
const CATALOG = [
  it({
    name: 'lists the virtual models a session selects and routes with',
    fn: async function virtualCatalog() {
      const { virtualModels, } = await fixture({
        extension,
        play({ model, }) { return immediate({ model, },); },
      },);
      // Load registers the provisional pair, and the session binding registers it again with the
      // registry's limits; the ids and provider stay the same on both passes.
      expect(virtualModels.map(definition => definition.id,),).toEqual(['writer', 'reviewer', 'writer', 'reviewer',],);
      expect(virtualModels.map(definition => definition.provider,),).toEqual(Array.from({ length: 4, }, () => 'rate-limit-fallback',),);
    },
  },),
  it({
    name: 're-registers its virtual models with the head member’s limits once a session binds',
    fn: async function reboundVirtualLimits() {
      const { virtualModels, } = await fixture({
        extension,
        models: [
          // The head member's window and output limit are the larger pair, so an advertisement of the
          // second member's smaller one would fail here.
          memberWithLimits({ limits: { contextWindow: 60_000, maxTokens: 8_000, }, index: 0, },),
          memberWithLimits({ limits: { contextWindow: 40_000, maxTokens: 4_000, }, index: 1, },),
        ],
        play({ model, }) { return immediate({ model, },); },
      },);
      // The session binding registers again, so the last registration of each id is the live one.
      const writer = virtualModels.filter(definition => definition.id === 'writer',)
        .at(-1,);
      expect(writer?.contextWindow,).toBe(60_000,);
      expect(writer?.maxTokens,).toBe(8_000,);
    },
  },),
  it({
    name: 'advertises the limits its head registered member reports',
    fn: async function headMemberLimits() {
      const writerEntry = await writerEntryFor([
        memberWithLimits({ limits: { contextWindow: 60_000, maxTokens: 8_000, }, index: 0, },),
        memberWithLimits({ limits: { contextWindow: 40_000, maxTokens: 4_000, }, index: 1, },),
      ],);
      // A smaller pair further along the pool does not pull the advertisement down: that member is
      // passed over for a request it cannot hold, and Pi compacts on the head's window.
      expect(writerEntry?.contextWindow,).toBe(60_000,);
      expect(writerEntry?.maxTokens,).toBe(8_000,);
    },
  },),
  it({
    name: 'passes over a head member that reports no limits',
    fn: async function zeroLimitMember() {
      const writerEntry = await writerEntryFor([
        memberWithLimits({ limits: { contextWindow: 0, maxTokens: 0, }, index: 0, },),
        memberWithLimits({ limits: { contextWindow: 50_000, maxTokens: 9_000, }, index: 1, },),
      ],);
      expect(writerEntry?.contextWindow,).toBe(50_000,);
      expect(writerEntry?.maxTokens,).toBe(9_000,);
    },
  },),
  it({
    name: 'falls back to the pair the build read from Pi when no member is registered',
    fn: async function noMembers() {
      const writerEntry = await writerEntryFor([],);
      // The pair comes from the module the build step wrote out of the installed Pi
      // (`src/generate-pi-fallback-limits.ts`), which the bundle carries, so this case fails when
      // dist was built before that module last moved.
      expect(PI_FALLBACK_CONTEXT_WINDOW,).toBeGreaterThan(0,);
      expect(PI_FALLBACK_MAX_TOKENS,).toBeGreaterThan(0,);
      expect(writerEntry?.contextWindow,).toBe(PI_FALLBACK_CONTEXT_WINDOW,);
      expect(writerEntry?.maxTokens,).toBe(PI_FALLBACK_MAX_TOKENS,);
    },
  },),
];

await describe({
  name: 'entry points and advertised limits',
  children: [...REJECTIONS, ...CATALOG,],
},);
