/**
 The choices a plugin states, and how each renders a provider registration.

 The three provider recordings and the marker they fall back to are what three
 groups of fakes produced on 2026-12-01, so each case below names the fake whose
 answer it keeps.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Provider, } from '@earendil-works/pi-ai';

import {
  COMPLETE_PROVIDER_MARKER,
  providerIdentity,
} from '../dist/final/node/index.mjs';

/**
 A provider object that declares its own identity, as `advisor`, `neuralwatt` and
 `qwen-token-plan-individual` read it.
 */
const PROVIDER_WITH_ID = { id: 'openai-fast', } as unknown as Provider;

/**
 A provider object that declares none, which the three recordings answer
 differently.
 */
const PROVIDER_WITHOUT_ID = { baseUrl: 'https://example.invalid', } as unknown as Provider;

/**
 A registration argument that is neither a name nor a provider, which a broken
 extension could pass.
 */
const NOT_A_PROVIDER = 42 as unknown as Provider;

await describe({
  name: providerIdentity.name,
  children: [
    //region A provider registered by name

    ...(['name-or-complete-provider-marker', 'name-or-provider-id', 'name-or-string-form',] as const)
      .map(function mapNameRecording(recordsProviderAs,) {
        return it({
          name: `records the name itself under ${recordsProviderAs}`,
          fn: async function recordsName(): Promise<void> {
            expect(providerIdentity({
              providerOrName: 'neuralwatt',
              recordsProviderAs,
            },),).toBe('neuralwatt',);
          },
        },);
      }),

    //endregion A provider registered by name

    //region A provider registered as an object

    it({
      name: 'records the provider id under name-or-provider-id, as advisor, neuralwatt and qwen do',
      fn: async function recordsProviderId(): Promise<void> {
        expect(providerIdentity({
          providerOrName: PROVIDER_WITH_ID,
          recordsProviderAs: 'name-or-provider-id',
        },),).toBe('openai-fast',);
      },
    },),

    it({
      name: 'records the complete-provider marker under name-or-complete-provider-marker, as guardrail and thinking-default do',
      fn: async function recordsMarker(): Promise<void> {
        expect(providerIdentity({
          providerOrName: PROVIDER_WITH_ID,
          recordsProviderAs: 'name-or-complete-provider-marker',
        },),).toBe(COMPLETE_PROVIDER_MARKER,);
      },
    },),

    it({
      name: 'records the string form of the object under name-or-string-form, as search-fetch does',
      fn: async function recordsStringForm(): Promise<void> {
        expect(providerIdentity({
          providerOrName: PROVIDER_WITH_ID,
          recordsProviderAs: 'name-or-string-form',
        },),).toBe('[object Object]',);
      },
    },),

    //endregion A provider registered as an object

    //region An argument that names no identity

    it({
      name: 'falls back to the marker under name-or-provider-id when the object declares no id',
      fn: async function fallsBackWithoutId(): Promise<void> {
        expect(providerIdentity({
          providerOrName: PROVIDER_WITHOUT_ID,
          recordsProviderAs: 'name-or-provider-id',
        },),).toBe(COMPLETE_PROVIDER_MARKER,);
      },
    },),

    it({
      name: 'records the string form of a value that is neither a name nor a provider',
      fn: async function recordsStringFormOfAValue(): Promise<void> {
        expect(providerIdentity({
          providerOrName: NOT_A_PROVIDER,
          recordsProviderAs: 'name-or-string-form',
        },),).toBe('42',);
      },
    },),

    it({
      name: 'records the marker for a value that is neither a name nor a provider',
      fn: async function recordsMarkerOfAValue(): Promise<void> {
        expect(providerIdentity({
          providerOrName: NOT_A_PROVIDER,
          recordsProviderAs: 'name-or-complete-provider-marker',
        },),).toBe(COMPLETE_PROVIDER_MARKER,);
      },
    },),

    //endregion An argument that names no identity
  ],
},);
