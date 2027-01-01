/**
 Unit tests for model-id helpers.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  allowedSlugs,
  canonicalSlug,
  getModelIdLeaf,
  MALFORMED_SLUG,
  parseProviderModelSlug,
  resolveRequestedModel,
  type EffectiveModelScope,
} from '../dist/final/node/index.mjs';
import {
  captureError,
  fixtureModel,
} from './test-fixtures.ts';

//region Fixtures

/** Cheap fixture model. */
const cheapModel = fixtureModel({
  provider: 'cheap',
  id: 'reviewer',
  name: 'Reviewer Cheap',
},);

/** Expensive fixture model sharing a bare id with cheapModel. */
const expensiveModel = fixtureModel({
  provider: 'expensive',
  id: 'reviewer',
  name: 'Reviewer Expensive',
},);

/** Registry-only model used for out-of-scope checks. */
const thirdModel = fixtureModel({
  provider: 'third',
  id: 'reviewer',
},);

/** Mixed-case fixture whose canonical slug and bare id carry capital letters. */
const mixedCaseModel = fixtureModel({
  provider: 'OpenAI',
  id: 'GPT-5.5',
  name: 'GPT 5.5',
},);

/** Scope holding only the mixed-case fixture. */
const mixedCaseScope: EffectiveModelScope = {
  source: 'available',
  entries: [
    {
      model: mixedCaseModel,
      canonicalSlug: 'OpenAI/GPT-5.5',
    },
  ],
};

/** Registry holding the mixed-case fixture beside the out-of-scope fixture. */
const mixedCaseRegistry = {
  getAll() {
    return [
      mixedCaseModel,
      thirdModel,
    ];
  },
};

/** Effective scope fixture. */
const scope: EffectiveModelScope = {
  source: 'available',
  entries: [
    {
      model: cheapModel,
      canonicalSlug: 'cheap/reviewer',
    },
    {
      model: expensiveModel,
      canonicalSlug: 'expensive/reviewer',
    },
  ],
};

/** Registry fixture exposing scoped plus out-of-scope models. */
const modelRegistry = {
  getAll() {
    return [
      cheapModel,
      expensiveModel,
      thirdModel,
    ];
  },
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: canonicalSlug.name,
      children: [
        it({
          name: 'formats provider and id',
          fn: async function testCanonicalSlug(): Promise<void> {
            expect(canonicalSlug(cheapModel,),).toBe('cheap/reviewer',);
          },
        },),
      ],
    },),
    describe({
      name: parseProviderModelSlug.name,
      children: [
        it({
          name: 'parses provider/model slugs',
          fn: async function testParseProviderSlug(): Promise<void> {
            expect(parseProviderModelSlug('openai/gpt-5.5',),).toEqual({
              provider: 'openai',
              modelId: 'gpt-5.5',
            },);
          },
        },),
        it({
          name: 'returns MALFORMED_SLUG for malformed slugs',
          fn: async function testMalformedProviderSlug(): Promise<void> {
            expect(parseProviderModelSlug('gpt-5.5',),).toBe(MALFORMED_SLUG,);
          },
        },),
      ],
    },),
    describe({
      name: getModelIdLeaf.name,
      children: [
        it({
          name: 'returns final slash-delimited segment',
          fn: async function testModelIdLeaf(): Promise<void> {
            expect(getModelIdLeaf({ modelId: 'synthetic/hf:org/model', },),).toBe('model',);
          },
        },),
      ],
    },),
    describe({
      name: allowedSlugs.name,
      children: [
        it({
          name: 'formats scoped slugs and empty scopes',
          fn: async function testAllowedSlugs(): Promise<void> {
            expect(allowedSlugs(scope,),).toBe('cheap/reviewer, expensive/reviewer',);
            expect(allowedSlugs({ source: 'available', entries: [], },),).toBe('none',);
          },
        },),
      ],
    },),
    describe({
      name: resolveRequestedModel.name,
      children: [
        it({
          name: 'accepts canonical scoped slug',
          fn: async function testCanonicalResolution(): Promise<void> {
            const result = resolveRequestedModel({
              scope,
              requestedSlug: 'expensive/reviewer',
              modelRegistry,
              errorPrefix: 'advisor',
            },);
            expect(result.selected.canonicalSlug,).toBe('expensive/reviewer',);
          },
        },),
        it({
          name: 'accepts canonical and bare slugs case-insensitively',
          fn: async function testCaseInsensitiveResolution(): Promise<void> {
            const canonical = resolveRequestedModel({
              scope: mixedCaseScope,
              requestedSlug: 'openai/gpt-5.5',
              modelRegistry: mixedCaseRegistry,
              errorPrefix: 'advisor',
            },);
            const bare = resolveRequestedModel({
              scope: mixedCaseScope,
              requestedSlug: 'gpt-5.5',
              modelRegistry: mixedCaseRegistry,
              errorPrefix: 'advisor',
            },);
            expect(canonical.selected.canonicalSlug,).toBe('OpenAI/GPT-5.5',);
            expect(bare.selected.canonicalSlug,).toBe('OpenAI/GPT-5.5',);
          },
        },),
        it({
          name: 'rejects ambiguous bare id',
          fn: async function testAmbiguousBareId(): Promise<void> {
            const error = captureError(function resolveAmbiguousBareId() {
              return resolveRequestedModel({
                scope,
                requestedSlug: 'reviewer',
                modelRegistry,
                errorPrefix: 'advisor',
              },);
            },);
            expect(error,).toBeInstanceOf(Error,);
            expect((error as Error).message,).toContain('ambiguous in scoped models',);
          },
        },),
        it({
          name: 'distinguishes out-of-scope and unknown slugs',
          fn: async function testOutOfScopeAndUnknown(): Promise<void> {
            const outOfScope = captureError(function resolveOutOfScope() {
              return resolveRequestedModel({
                scope,
                requestedSlug: 'third/reviewer',
                modelRegistry,
                errorPrefix: 'advisor',
              },);
            },);
            const outOfScopeUppercase = captureError(function resolveOutOfScopeUppercase() {
              return resolveRequestedModel({
                scope: mixedCaseScope,
                requestedSlug: 'THIRD/REVIEWER',
                modelRegistry: mixedCaseRegistry,
                errorPrefix: 'advisor',
              },);
            },);
            const unknown = captureError(function resolveUnknown() {
              return resolveRequestedModel({
                scope,
                requestedSlug: 'missing/reviewer',
                modelRegistry,
                errorPrefix: 'advisor',
              },);
            },);
            expect((outOfScope as Error).message,).toContain('is not in scoped models',);
            expect((outOfScopeUppercase as Error).message,).toContain('is not in scoped models',);
            expect((unknown as Error).message,).toContain('was not found in scoped models',);
          },
        },),
      ],
    },),
  ],
},);
