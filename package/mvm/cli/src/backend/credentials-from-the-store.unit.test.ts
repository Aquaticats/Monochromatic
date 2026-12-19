/**
 Unit tests for the encrypted-store credential reader: environment precedence,
 the names each backend requests, the absence of any process environment
 mutation, and the message a missing credential carries. Every store read here
 is a stand-in; the repository's own store is never opened.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  credentialStoreFailureText,
  credentialValueOf,
  forgetStoredCredentials,
  loadBackendCredentials,
  NO_CREDENTIAL_STORE_FAILURE,
  NO_CREDENTIAL_VALUE,
  requireCredentials,
  requireToken,
  selectBackendWithStoredCredentials,
} from '../../dist/final/node/index.mjs';

/**
 Clears stored credentials before and after one case so cases share no fill-in.

 @returns disposer clearing the module's stored values

 @example
 ```ts
 using _credentials = cleanStoredCredentials();
 ```
 */
function cleanStoredCredentials(): Disposable {
  forgetStoredCredentials();
  return {
    [Symbol.dispose]() {
      forgetStoredCredentials();
    },
  };
}

/**
 Removes the named process environment variables for one case, restoring them
 after.

 @param names - environment variable names the case leaves absent

 @returns disposer restoring every name to its previous presence and value

 @example
 ```ts
 using _env = withoutEnvironmentNames(['HCLOUD_TOKEN']);
 ```
 */
function withoutEnvironmentNames(names: readonly string[],): Disposable {
  /**
   Original presence and value of each removed name.
   */
  const prior = names.map(function capture(name: string,) {
    return {
      name,
      value: process.env[name],
    };
  },);
  for (const name of names) {
    Reflect.deleteProperty(
      process.env,
      name,
    );
  }
  return {
    [Symbol.dispose]() {
      for (const entry of prior) {
        if (entry.value === undefined) {
          Reflect.deleteProperty(
            process.env,
            entry.name,
          );
        }
        else {
          process.env[entry.name] = entry.value;
        }
      }
    },
  };
}

await describe({
  name: 'credentials from the store',
  concurrency: 1,
  children: [
    it({
      name: 'reads only the names the environment lacks and keeps process.env unchanged',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        /**
         Environment missing the Hetzner token.
         */
        const env: Readonly<NodeJS.ProcessEnv> = {};
        /**
         Requests handed to the injected store reader.
         */
        const requests: {
          readonly keys: readonly string[];
          readonly cwd?: string;
          readonly env?: Readonly<NodeJS.ProcessEnv>;
        }[] = [];
        /**
         Whether process.env already held HCLOUD_TOKEN.
         */
        const hadToken = Object.hasOwn(
          process.env,
          'HCLOUD_TOKEN',
        );
        /**
         Original process.env value, for a key that existed.
         */
        const originalToken = process.env.HCLOUD_TOKEN;
        await loadBackendCredentials({
          kind: 'hetzner',
          cwd: '/fixture/repository',
          env,
          readStore: async function readStore(options,) {
            requests.push(options,);
            return { values: { HCLOUD_TOKEN: 'standin-store-token', }, };
          },
        },);
        expect(requests,).toEqual([{
          keys: ['HCLOUD_TOKEN',],
          cwd: '/fixture/repository',
          env,
        },],);
        expect(credentialValueOf({
          env,
          name: 'HCLOUD_TOKEN',
        },),).toBe('standin-store-token',);
        expect(credentialValueOf({
          env: { HCLOUD_TOKEN: '', },
          name: 'HCLOUD_TOKEN',
        },),).toBe('standin-store-token',);
        expect(Object.hasOwn(
          process.env,
          'HCLOUD_TOKEN',
        ),).toBe(hadToken,);
        expect(process.env.HCLOUD_TOKEN,).toBe(originalToken,);
      },
    },),
    it({
      name: 'requests only the names a partly supplied environment lacks',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        /**
         Environment supplying every OVH name but the project identifier.
         */
        const env: Readonly<NodeJS.ProcessEnv> = {
          OVH_ENDPOINT: 'ovh-ca',
          OVH_APPLICATION_KEY: 'standin-application-key',
          OVH_APPLICATION_SECRET: 'standin-application-secret',
          OVH_CONSUMER_KEY: 'standin-consumer-key',
        };
        /**
         Keys the injected reader was asked for.
         */
        let requested: readonly string[] = [];
        await loadBackendCredentials({
          kind: 'ovh',
          env,
          readStore: async function readStore({ keys, },) {
            requested = keys;
            return { values: { MVM_OVH_PROJECT_ID: 'standin-project', }, };
          },
        },);
        expect(requested,).toEqual(['MVM_OVH_PROJECT_ID',],);
        expect(credentialValueOf({
          env,
          name: 'MVM_OVH_PROJECT_ID',
        },),).toBe('standin-project',);
        expect(credentialValueOf({
          env,
          name: 'OVH_APPLICATION_KEY',
        },),).toBe('standin-application-key',);
      },
    },),
    it({
      name: 'does not read the store when the environment supplies every name',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        /**
         Environment supplying every OVH name.
         */
        const env: Readonly<NodeJS.ProcessEnv> = {
          OVH_ENDPOINT: 'ovh-eu',
          OVH_APPLICATION_KEY: 'standin-application-key',
          OVH_APPLICATION_SECRET: 'standin-application-secret',
          OVH_CONSUMER_KEY: 'standin-consumer-key',
          MVM_OVH_PROJECT_ID: 'standin-project',
        };
        await loadBackendCredentials({
          kind: 'ovh',
          env,
          readStore: async function readStore() {
            throw new Error('the store must not be read when every name is set',);
          },
        },);
        expect(credentialValueOf({
          env,
          name: 'OVH_ENDPOINT',
        },),).toBe('ovh-eu',);
      },
    },),
    it({
      name: 'reads no store for a backend without credentials',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        /**
         Kinds whose backends need no credential from the repository store.
         */
        const kinds = [
          'libvirt',
          'beam',
        ] as const;
        await Promise.all(kinds.map(function load(kind,) {
          return loadBackendCredentials({
            kind,
            readStore: async function readStore() {
              throw new Error(`the store must not be read for ${kind}`,);
            },
          },);
        },),);
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe(NO_CREDENTIAL_VALUE,);
      },
    },),
    it({
      name: 'selectBackendWithStoredCredentials selects a backend whose kind reads no stored credential',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        const backend = await selectBackendWithStoredCredentials('beam',);
        expect(backend.list,).toBeTypeOf('function',);
      },
    },),
    it({
      name: 'environment value wins over a stored value and blank stored values are ignored',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            return { values: { HCLOUD_TOKEN: 'standin-store-token', }, };
          },
        },);
        expect(credentialValueOf({
          env: { HCLOUD_TOKEN: 'standin-env-token', },
          name: 'HCLOUD_TOKEN',
        },),).toBe('standin-env-token',);
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            return { values: { HCLOUD_TOKEN: '', }, };
          },
        },);
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe(NO_CREDENTIAL_VALUE,);
      },
    },),
    it({
      name: 'remembers a store failure without loading a value, and a later success clears it',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            throw new Error('standin store failure',);
          },
        },);
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe(NO_CREDENTIAL_VALUE,);
        expect(credentialStoreFailureText({ kind: 'hetzner', },),).toContain('standin store failure',);
        expect(credentialStoreFailureText({ kind: 'ovh', },),).toBe(NO_CREDENTIAL_STORE_FAILURE,);
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            return { values: { HCLOUD_TOKEN: 'standin-store-token', }, };
          },
        },);
        expect(credentialStoreFailureText({ kind: 'hetzner', },),).toBe(NO_CREDENTIAL_STORE_FAILURE,);
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe('standin-store-token',);
      },
    },),
    it({
      name: 'a missing credential names the store failure when the store could not supply it',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        using _env = withoutEnvironmentNames([
          'HCLOUD_TOKEN',
          'OVH_APPLICATION_KEY',
          'OVH_APPLICATION_SECRET',
          'OVH_CONSUMER_KEY',
          'MVM_OVH_PROJECT_ID',
        ],);
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            throw new Error('standin store failure',);
          },
        },);
        /**
         Error thrown by requireToken for the missing token.
         */
        let tokenError: unknown;
        try {
          requireToken();
        }
        catch (error: unknown) {
          tokenError = error;
        }
        expect(tokenError,).toBeInstanceOf(Error,);
        expect((tokenError as Error).message,).toContain('HCLOUD_TOKEN',);
        expect((tokenError as Error).message,).toContain('standin store failure',);
        await loadBackendCredentials({
          kind: 'ovh',
          env: {},
          readStore: async function readStore() {
            throw new Error('standin store failure',);
          },
        },);
        /**
         Error thrown by requireCredentials for the missing application key.
         */
        let credentialsError: unknown;
        try {
          requireCredentials();
        }
        catch (error: unknown) {
          credentialsError = error;
        }
        expect(credentialsError,).toBeInstanceOf(Error,);
        expect((credentialsError as Error).message,).toContain('OVH_APPLICATION_KEY',);
        expect((credentialsError as Error).message,).toContain('standin store failure',);
      },
    },),
    it({
      name: 'forgetStoredCredentials clears every loaded value',
      fn: async () => {
        using _credentials = cleanStoredCredentials();
        await loadBackendCredentials({
          kind: 'hetzner',
          env: {},
          readStore: async function readStore() {
            return { values: { HCLOUD_TOKEN: 'standin-store-token', }, };
          },
        },);
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe('standin-store-token',);
        forgetStoredCredentials();
        expect(credentialValueOf({
          env: {},
          name: 'HCLOUD_TOKEN',
        },),).toBe(NO_CREDENTIAL_VALUE,);
      },
    },),
  ],
},);
