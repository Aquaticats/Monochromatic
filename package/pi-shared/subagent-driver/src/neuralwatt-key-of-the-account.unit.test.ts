/**
 The three homes the driver reads its Neuralwatt key from, in the Neuralwatt plugin's own order, and the rule that no value reaches a
 caller that writes.

 No home here is this account's: Pi's credential file, the store and the environment are all read through readers injected by this
 file, so no test reads `~/.pi/agent/auth.json` and none decrypts the store.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  NEURALWATT_KEY_VARIABLE,
  NEURALWATT_PROVIDER,
  resolveNeuralwattKey,
} from '../dist/final/node/index.mjs';

/**
 The stand-in key the tests resolve, which no real account holds.
 */
const A_STAND_IN_KEY = 'sk-stand-in-for-a-test';

/**
 The stand-in key the store holds, which is a second value so a test can tell the two homes apart.
 */
const A_STORE_KEY = 'sk-from-the-store';

/**
 A home that answers with a key, which is what a home with a credential is.

 @param key - the key it answers

 @returns the reader of that home

 @example
 ```ts
 const read = answeringWith(A_STAND_IN_KEY);
 ```
 */
function answeringWith({ key, }: { readonly key: string },): () => Promise<{ readonly key: string }> {
  return function readTheHome() {
    return Promise.resolve({ key, },);
  };
}

/**
 A home that holds no credential.

 @returns the reader of that home

 @example
 ```ts
 const read = holdingNone();
 ```
 */
function holdingNone(): () => Promise<{ readonly none: true }> {
  return function readTheHome() {
    return Promise.resolve({ none: true, },);
  };
}

/**
 A home that is there and cannot be read.

 @param cause - why it cannot be read, in words that hold no value

 @returns the reader of that home

 @example
 ```ts
 const read = unreadable({ cause: 'the read failed with EnvLocalJsonDecryptError' });
 ```
 */
function unreadable({ cause, }: { readonly cause: string },): () => Promise<{ readonly cause: string }> {
  return function readTheHome() {
    return Promise.resolve({ cause, },);
  };
}

/**
 A folder a test throws away, which stands for a home and for the checkout whose store is read.

 @returns the folder

 @example
 ```ts
 await using folder = await makeAFolder();
 ```
 */
async function makeAFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder this test owns.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-neuralwatt-key-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

await describe({
  name: resolveNeuralwattKey.name,
  children: [
    it({
      name: 'reads Pi\'s own credential first, which is the plugin\'s first home',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         What the resolution answered.
         */
        const found = await resolveNeuralwattKey({
          environment: { [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY, },
          home: folder.path,
          checkoutFolder: folder.path,
          readPiCredential: answeringWith({ key: 'sk-from-pis-file', },),
          readStore: answeringWith({ key: A_STORE_KEY, },),
        },);
        expect(found,).toEqual({
          key: 'sk-from-pis-file',
          home: 'pi-credential',
        },);
      },
    },),
    it({
      name: 'reads the checkout\'s encrypted store second, when Pi holds no credential for this provider',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         What the resolution answered.
         */
        const found = await resolveNeuralwattKey({
          environment: { [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY, },
          home: folder.path,
          checkoutFolder: folder.path,
          readPiCredential: holdingNone(),
          readStore: answeringWith({ key: A_STORE_KEY, },),
        },);
        expect(found,).toEqual({
          key: A_STORE_KEY,
          home: 'encrypted-store',
        },);
      },
    },),
    it({
      name: 'reads the environment last, which is the launch-time fallback',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         What the resolution answered.
         */
        const found = await resolveNeuralwattKey({
          environment: { [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY, },
          home: folder.path,
          checkoutFolder: folder.path,
          readPiCredential: holdingNone(),
          readStore: holdingNone(),
        },);
        expect(found,).toEqual({
          key: A_STAND_IN_KEY,
          home: 'environment',
        },);
      },
    },),
    it({
      name: 'answers why no home answered, naming them in the order it asked, when none holds a key',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         What the resolution answered.
         */
        const found = await resolveNeuralwattKey({
          environment: {},
          home: folder.path,
          checkoutFolder: folder.path,
          readPiCredential: holdingNone(),
          readStore: holdingNone(),
        },);
        expect(found,).toEqual({
          absent: `no Pi credential for ${NEURALWATT_PROVIDER}, no ${NEURALWATT_KEY_VARIABLE} in the store, and none in the environment`,
        },);
      },
    },),
    it({
      name: 'tells a home that could not be read from one that holds nothing, and names the fault',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         What the resolution answered.
         */
        const found = await resolveNeuralwattKey({
          environment: {},
          home: folder.path,
          checkoutFolder: folder.path,
          readPiCredential: unreadable({ cause: 'the read failed with SecretEnvironmentUnreadableError', },),
          readStore: unreadable({ cause: 'the read failed with EnvLocalJsonDecryptError', },),
        },);
        expect(found,).toEqual({
          absent: 'no home answered a key, and auth.json: the read failed with SecretEnvironmentUnreadableError; the store: the read failed with EnvLocalJsonDecryptError',
        },);
      },
    },),
    it({
      name: 'reads the key Pi keeps for the provider out of its credential file, and no other provider\'s',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         Where Pi keeps its own configuration, under this test's home.
         */
        const agentFolder = join(
          folder.path,
          '.pi',
          'agent',
        );
        await mkdir(agentFolder, { recursive: true, },);
        await writeFile(
          join(agentFolder, 'auth.json',),
          JSON.stringify({
            opencode: { type: 'api_key', key: 'sk-another-provider', },
            [NEURALWATT_PROVIDER]: { type: 'api_key', key: A_STAND_IN_KEY, },
          },),
        );
        /**
         What the resolution answered, with the store holding nothing so the file is what answers.
         */
        const found = await resolveNeuralwattKey({
          environment: {},
          home: folder.path,
          checkoutFolder: folder.path,
          readStore: holdingNone(),
        },);
        expect(found,).toEqual({
          key: A_STAND_IN_KEY,
          home: 'pi-credential',
        },);
      },
    },),
    it({
      name: 'answers nothing for a key Pi writes as a command, because a configuration file names no command this runs',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         Where Pi keeps its own configuration, under this test's home.
         */
        const agentFolder = join(
          folder.path,
          '.pi',
          'agent',
        );
        await mkdir(agentFolder, { recursive: true, },);
        await writeFile(
          join(agentFolder, 'auth.json',),
          JSON.stringify({
            [NEURALWATT_PROVIDER]: { type: 'api_key', key: '!secret-tool print neuralwatt', },
          },),
        );
        /**
         What the resolution answered, with the store holding the value the environment does not.
         */
        const found = await resolveNeuralwattKey({
          environment: {},
          home: folder.path,
          checkoutFolder: folder.path,
          readStore: answeringWith({ key: A_STORE_KEY, },),
        },);
        expect(found,).toEqual({
          key: A_STORE_KEY,
          home: 'encrypted-store',
        },);
      },
    },),
    it({
      name: 'answers nothing for a key Pi writes as a reference, which is Pi\'s own to resolve',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         Where Pi keeps its own configuration, under this test's home.
         */
        const agentFolder = join(
          folder.path,
          '.pi',
          'agent',
        );
        await mkdir(agentFolder, { recursive: true, },);
        await writeFile(
          join(agentFolder, 'auth.json',),
          JSON.stringify({
            [NEURALWATT_PROVIDER]: { type: 'api_key', key: `\${${NEURALWATT_KEY_VARIABLE}}`, },
          },),
        );
        /**
         What the resolution answered, with the environment holding a value the file's reference could reach.
         */
        const found = await resolveNeuralwattKey({
          environment: { [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY, },
          home: folder.path,
          checkoutFolder: folder.path,
          readStore: holdingNone(),
        },);
        expect(found,).toEqual({
          key: A_STAND_IN_KEY,
          home: 'environment',
        },);
      },
    },),
    it({
      name: 'answers nothing for a home whose file is not JSON, and names it',
      fn: async () => {
        await using folder = await makeAFolder();
        /**
         Where Pi keeps its own configuration, under this test's home.
         */
        const agentFolder = join(
          folder.path,
          '.pi',
          'agent',
        );
        await mkdir(agentFolder, { recursive: true, },);
        await writeFile(join(agentFolder, 'auth.json',), '{ this is no JSON',);
        /**
         What the resolution answered, with the store answering so the file's fault is not the whole answer.
         */
        const found = await resolveNeuralwattKey({
          environment: {},
          home: folder.path,
          checkoutFolder: folder.path,
          readStore: answeringWith({ key: A_STORE_KEY, },),
        },);
        expect(found,).toEqual({
          key: A_STORE_KEY,
          home: 'encrypted-store',
        },);
      },
    },),
  ],
},);
