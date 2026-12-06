/**
 The one rendering a provider registration records: a name answers itself, a
 provider object answers its own `id`, and an argument that carries neither
 records the marker.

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
 A provider object that declares its own identity.
 */
const PROVIDER_WITH_ID = { id: 'openai-fast', } as unknown as Provider;

/**
 A provider object that declares none.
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

    it({
      name: 'records the name itself',
      fn: async function recordsName(): Promise<void> {
        expect(providerIdentity('neuralwatt',),).toBe('neuralwatt',);
      },
    },),

    //endregion A provider registered by name

    //region A provider registered as an object

    it({
      name: 'records the provider id when the object declares one',
      fn: async function recordsProviderId(): Promise<void> {
        expect(providerIdentity(PROVIDER_WITH_ID,),).toBe('openai-fast',);
      },
    },),

    //endregion A provider registered as an object

    //region An argument that names no identity

    it({
      name: 'falls back to the marker when the object declares no id',
      fn: async function fallsBackWithoutId(): Promise<void> {
        expect(providerIdentity(PROVIDER_WITHOUT_ID,),).toBe(COMPLETE_PROVIDER_MARKER,);
      },
    },),

    it({
      name: 'records the marker for a value that is neither a name nor a provider',
      fn: async function recordsMarkerOfAValue(): Promise<void> {
        expect(providerIdentity(NOT_A_PROVIDER,),).toBe(COMPLETE_PROVIDER_MARKER,);
      },
    },),

    //endregion An argument that names no identity
  ],
},);
