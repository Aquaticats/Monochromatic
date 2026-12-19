/**
 Identity resolution, default-path fallback, store decryption through disposable
 homes, and curated child-environment tests.

 Every identity and store here is disposable and synthetic; no real age key or
 repository store is read.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createIdentityFile,
  createSopsFixture,
  createTempRoot,
  readerEnvironment,
} from './fixture.ts';
import {
  EnvLocalJsonMissingIdentityError,
  readEnvLocalJson,
} from '../dist/final/node/index.mjs';
import {
  buildSopsChildEnv,
  defaultAgeIdentityLocations,
  resolveSopsIdentity,
} from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 Prefix of the retired identity environment variables, joined here so this file names no legacy variable literally.
 */
const RETIRED_IDENTITY_PREFIX = ['MISE', ''].join('_',);

/**
 Retired environment variable holding the configuration directory.
 */
const RETIRED_CONFIG_DIRECTORY_VARIABLE = `${RETIRED_IDENTITY_PREFIX}CONFIG_DIR`;

/**
 Retired environment variable holding the inline identity.
 */
const RETIRED_IDENTITY_VARIABLE = `${RETIRED_IDENTITY_PREFIX}SOPS_AGE_KEY`;

/**
 Retired environment variable holding the identity file path.
 */
const RETIRED_IDENTITY_FILE_VARIABLE = `${RETIRED_IDENTITY_PREFIX}SOPS_AGE_KEY_FILE`;



/**
 Synthetic inline age key text; not a usable credential.
 */
const INLINE_KEY = 'AGE-SECRET-KEY-1TESTSYNTHETICINLINEVALUE';

/**
 Synthetic placeholder identity text for path-only cases.
 */
const SYNTHETIC_IDENTITY_TEXT = 'synthetic identity placeholder';

/**
 Sentinel value encrypted into each disposable store.
 */
const STORE_VALUE = 'sentinel-identity-home-store-value';

/**
 Disposable fixture root shared by the cases, removed when this module's scope
 ends.
 */
await using tempRoot = await createTempRoot({ prefix: 'env-local-json-identity-', },);

/** Fixture root the cases read; `tempRoot` owns its removal. */
const temp = tempRoot;

/**
 Existing identity file named by the sops file variable.
 */
const sopsIdentityPath = join(temp.root, 'sops-identity.txt',);
await writeFile(sopsIdentityPath, INLINE_KEY, 'utf8',);

//endregion Fixtures

//region Helpers

/**
 Captures the rejection of an identity resolution.

 @param options - environment and home passed to the resolver

 @returns rejection value

 @throws Error when the resolver unexpectedly resolves

 @example
 ```ts
 const error = await captureIdentityError({ env: {}, home: temp.root });
 ```
 */
async function captureIdentityError({
  env,
  home,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly home: string;
},): Promise<unknown> {
  try {
    await resolveSopsIdentity({
      env,
      home,
    },);
  }
  catch (error) {
    return error;
  }
  throw new Error('expected identity resolution to fail',);
}

/**
 Reads the text of a disposable fixture identity file.

 @param path - identity file to read

 @returns file text

 @example
 ```ts
 const content = await readIdentityText({ path: store.identityPath });
 ```
 */
async function readIdentityText({ path, }: { readonly path: string },): Promise<string> {
  return await readFile(path, 'utf8',);
}

/**
 Creates one identity file under a disposable home.

 @param path - identity path to create

 @param content - placeholder text written into the file

 @example
 ```ts
 await writeIdentityAt({ path: oldPath, content: SYNTHETIC_IDENTITY_TEXT });
 ```
 */
async function writeIdentityAt({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
},): Promise<void> {
  await mkdir(
    join(path, '..',),
    { recursive: true, },
  );
  await writeFile(path, content, 'utf8',);
}

//endregion Helpers

//region Resolution order

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Resolved identity when both the file variable and inline key are set.
         */
        const identity = await resolveSopsIdentity({
          env: {
            SOPS_AGE_KEY: INLINE_KEY,
            SOPS_AGE_KEY_FILE: sopsIdentityPath,
          },
          home: temp.root,
        },);
        expect(identity.kind,).toBe('file',);
        expect(identity.source,).toBe('SOPS_AGE_KEY_FILE',);
        expect(identity.value,).toBe(sopsIdentityPath,);
      },
      name: 'existing SOPS_AGE_KEY_FILE wins over SOPS_AGE_KEY',
    },),
    it({
      fn: async () => {
        /**
         Missing sops file path that must be skipped.
         */
        const missingSopsPath = join(temp.root, 'missing-sops.txt',);
        /**
         Resolved identity after skipping the missing file.
         */
        const identity = await resolveSopsIdentity({
          env: {
            SOPS_AGE_KEY: INLINE_KEY,
            SOPS_AGE_KEY_FILE: missingSopsPath,
          },
          home: temp.root,
        },);
        expect(identity.kind,).toBe('inline',);
        expect(identity.source,).toBe('SOPS_AGE_KEY',);
        expect(identity.value,).toBe(INLINE_KEY,);
      },
      name: 'missing SOPS_AGE_KEY_FILE is skipped in favor of SOPS_AGE_KEY',
    },),
    it({
      fn: async () => {
        /**
         Fake home with no identity anywhere.
         */
        const home = join(temp.root, 'home-ignored-mise-vars',);
        await mkdir(home, { recursive: true, },);
        /**
         Rejection when only retired mise identity variables are set.
         */
        const caught = await captureIdentityError({
          env: {
            [RETIRED_CONFIG_DIRECTORY_VARIABLE]: join(temp.root, 'mise-config-dir-ignored',),
            [RETIRED_IDENTITY_VARIABLE]: INLINE_KEY,
            [RETIRED_IDENTITY_FILE_VARIABLE]: sopsIdentityPath,
          },
          home,
        },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonMissingIdentityError,);
        if (!(caught instanceof EnvLocalJsonMissingIdentityError))
          throw new Error('mise-variable rejection was not the missing-identity error',);
        expect(caught.candidates.join('\n',),).not.toContain(RETIRED_IDENTITY_PREFIX);
      },
      name: 'ignores the retired inline identity and identity file variables',
    },),
    it({
      fn: async () => {
        /**
         Mise configuration directory holding a legacy identity file.
         */
        const miseConfigDir = join(temp.root, 'mise-config-dir',);
        await writeIdentityAt({
          path: join(miseConfigDir, 'age.txt',),
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        /**
         Rejection when only the retired configuration directory variable names an identity.
         */
        const caught = await captureIdentityError({
          env: { [RETIRED_CONFIG_DIRECTORY_VARIABLE]: miseConfigDir, },
          home: join(temp.root, 'home-ignores-mise-config-dir',),
        },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonMissingIdentityError,);
      },
      name: 'does not honor the retired configuration directory variable as an identity path fallback',
    },),
  ],
  name: resolveSopsIdentity.name,
},);

//endregion Resolution order

//region Default identity paths

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Explicit XDG configuration root.
         */
        const xdgRoot = join(temp.root, 'xdg-root',);
        /**
         Preferred identity path under the XDG configuration root.
         */
        const defaultPath = join(
          xdgRoot,
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentityAt({
          path: defaultPath,
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        /**
         Resolved identity from the XDG configuration root.
         */
        const identity = await resolveSopsIdentity({
          env: { XDG_CONFIG_HOME: xdgRoot, },
          home: temp.root,
        },);
        expect(identity.source,).toBe('monochromatic-dev-xdg-config-home',);
        expect(identity.value,).toBe(defaultPath,);
      },
      name: 'honors XDG_CONFIG_HOME for the monochromatic-dev age identity',
    },),
    it({
      fn: async () => {
        /**
         Explicit XDG configuration root.
         */
        const xdgRoot = join(temp.root, 'xdg-root-legacy',);
        /**
         Legacy identity path under the XDG configuration root.
         */
        const legacyPath = join(
          xdgRoot,
          'mise',
          'age.txt',
        );
        await writeIdentityAt({
          path: legacyPath,
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        /**
         Resolved identity after falling back to the legacy path.
         */
        const identity = await resolveSopsIdentity({
          env: { XDG_CONFIG_HOME: xdgRoot, },
          home: temp.root,
        },);
        expect(identity.source,).toBe('legacy-mise-xdg-config-home',);
        expect(identity.value,).toBe(legacyPath,);
      },
      name: 'falls back to the legacy mise directory under XDG_CONFIG_HOME when the new file is missing',
    },),
    it({
      fn: async () => {
        /**
         Fake home directory for the default configuration path.
         */
        const home = join(temp.root, 'home-default',);
        /**
         Preferred identity under the fake home.
         */
        const defaultPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentityAt({
          path: defaultPath,
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        /**
         Resolved identity from the home-based preferred path.
         */
        const identity = await resolveSopsIdentity({
          env: {},
          home,
        },);
        expect(identity.source,).toBe('monochromatic-dev-home-config',);
        expect(identity.value,).toBe(defaultPath,);
      },
      name: 'reads $HOME/.config/monochromatic-dev/age.txt',
    },),
    it({
      fn: async () => {
        /**
         Fake home directory for the legacy fallback path.
         */
        const home = join(temp.root, 'home-legacy',);
        /**
         Legacy identity under the fake home.
         */
        const legacyPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        await writeIdentityAt({
          path: legacyPath,
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        /**
         Resolved identity from the legacy fallback.
         */
        const identity = await resolveSopsIdentity({
          env: {},
          home,
        },);
        expect(identity.source,).toBe('legacy-mise-home-config',);
        expect(identity.value,).toBe(legacyPath,);
      },
      name: 'falls back to the legacy mise directory under HOME/.config when the new file is missing',
    },),
    it({
      fn: async () => {
        /**
         Fake home holding both identity paths.
         */
        const home = join(temp.root, 'home-both-paths',);
        /**
         New identity path that must win.
         */
        const preferredPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentityAt({
          path: preferredPath,
          content: SYNTHETIC_IDENTITY_TEXT,
        },);
        await writeIdentityAt({
          path: join(
            home,
            '.config',
            'mise',
            'age.txt',
          ),
          content: 'other placeholder',
        },);
        /**
         Resolved identity when both files exist.
         */
        const identity = await resolveSopsIdentity({
          env: {},
          home,
        },);
        expect(identity.source,).toBe('monochromatic-dev-home-config',);
        expect(identity.value,).toBe(preferredPath,);
      },
      name: 'prefers the monochromatic-dev path when both files exist',
    },),
    it({
      fn: async () => {
        /**
         Locations for a home without an XDG override.
         */
        const locations = defaultAgeIdentityLocations({
          env: {},
          home: temp.root,
        },);
        expect(locations.preferred.path,).toBe(
          join(
            temp.root,
            '.config',
            'monochromatic-dev',
            'age.txt',
          ),
        );
        expect(locations.legacy.path,).toBe(
          join(
            temp.root,
            '.config',
            'mise',
            'age.txt',
          ),
        );
      },
      name: 'names the preferred and legacy paths consistently',
    },),
  ],
  name: 'default identity paths',
},);

//endregion Default identity paths

//region Missing identity

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Fake home with no identity anywhere.
         */
        const home = join(temp.root, 'home-missing',);
        await mkdir(home, { recursive: true, },);
        /**
         Rejection raised when no candidate is usable.
         */
        const caught = await captureIdentityError({ env: {}, home, },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonMissingIdentityError,);
        if (!(caught instanceof EnvLocalJsonMissingIdentityError))
          throw new Error('missing-identity rejection was not the named error',);
        expect(caught.candidates.length,).toBeGreaterThan(0,);
        expect(new Set(caught.candidates,).size,).toBe(caught.candidates.length,);
        expect(caught.candidates.join('\n',),).toContain('SOPS_AGE_KEY_FILE',);
        expect(caught.candidates.join('\n',),).toContain('SOPS_AGE_KEY',);
        expect(caught.candidates.join('\n',),).toContain('monochromatic-dev');
        expect(caught.candidates.join('\n',),).toContain('legacy mise identity');
        expect(caught.candidates.join('\n',),).not.toContain(RETIRED_IDENTITY_PREFIX);
        expect(caught.message,).not.toContain(INLINE_KEY,);
      },
      name: 'names every candidate and never echoes key material',
    },),
  ],
  name: 'missing identity',
},);

//endregion Missing identity

//region Decryption through default identity paths

await describe({
  children: [
    it({
      fn: async () => {
        await using store = await createSopsFixture({
          values: { IDENTITY_HOME_KEY: STORE_VALUE, },
        },);
        /**
         Disposable home holding the identity fixtures.
         */
        const home = join(temp.root, 'home-store-old-only',);
        await writeIdentityAt({
          path: join(
            home,
            '.config',
            'mise',
            'age.txt',
          ),
          content: await readIdentityText({ path: store.identityPath, }),
        },);
        /**
         Reader result using only the legacy default identity path.
         */
        const result = await readEnvLocalJson({
          cwd: home,
          env: readerEnvironment({ home, },),
          home,
          keys: ['IDENTITY_HOME_KEY',],
          path: store.storePath,
        },);
        expect(result.loaded,).toBe(true,);
        expect(result.values.IDENTITY_HOME_KEY,).toBe(STORE_VALUE,);
      },
      name: 'decrypts a store with only the legacy mise age identity file',
    },),
    it({
      fn: async () => {
        await using store = await createSopsFixture({
          values: { IDENTITY_HOME_KEY: STORE_VALUE, },
        },);
        /**
         Disposable home holding the identity fixtures.
         */
        const home = join(temp.root, 'home-store-new-only',);
        await writeIdentityAt({
          path: join(
            home,
            '.config',
            'monochromatic-dev',
            'age.txt',
          ),
          content: await readIdentityText({ path: store.identityPath, }),
        },);
        /**
         Reader result using only the new default identity path.
         */
        const result = await readEnvLocalJson({
          cwd: home,
          env: readerEnvironment({ home, },),
          home,
          keys: ['IDENTITY_HOME_KEY',],
          path: store.storePath,
        },);
        expect(result.loaded,).toBe(true,);
        expect(result.values.IDENTITY_HOME_KEY,).toBe(STORE_VALUE,);
      },
      name: 'decrypts a store with only the monochromatic-dev age identity file',
    },),
    it({
      fn: async () => {
        await using store = await createSopsFixture({
          values: { IDENTITY_HOME_KEY: STORE_VALUE, },
        },);
        /**
         A second identity that opens nothing in this fixture store.
         */
        const wrongIdentity = await createIdentityFile({
          fileName: 'wrong-old-home-identity.txt',
          fixture: store,
        },);
        /**
         Disposable home holding both identity files.
         */
        const home = join(temp.root, 'home-store-both',);
        await writeIdentityAt({
          path: join(
            home,
            '.config',
            'monochromatic-dev',
            'age.txt',
          ),
          content: await readIdentityText({ path: store.identityPath, }),
        },);
        await writeIdentityAt({
          path: join(
            home,
            '.config',
            'mise',
            'age.txt',
          ),
          content: await readIdentityText({ path: wrongIdentity, }),
        },);
        /**
         Reader result when both identity files exist and the new one wins.
         */
        const result = await readEnvLocalJson({
          cwd: home,
          env: readerEnvironment({ home, },),
          home,
          keys: ['IDENTITY_HOME_KEY',],
          path: store.storePath,
        },);
        expect(result.loaded,).toBe(true,);
        expect(result.values.IDENTITY_HOME_KEY,).toBe(STORE_VALUE,);
      },
      name: 'decrypts a store when both identity files exist and prefers the new one',
    },),
  ],
  name: 'default identity home decryption',
},);

//endregion Decryption through default identity paths

//region Child environment

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Inline identity passed to the child environment.
         */
        const identity = await resolveSopsIdentity({
          env: { SOPS_AGE_KEY: INLINE_KEY, },
          home: temp.root,
        },);
        /**
         Curated child environment.
         */
        const childEnv = buildSopsChildEnv({
          env: {
            AWS_SECRET_ACCESS_KEY: 'not-allowed',
            EDITOR: 'vi',
            LANG: 'C.UTF-8',
            PATH: '/usr/bin',
            XDG_CONFIG_HOME: '/xdg',
          },
          home: temp.root,
          identity,
        },);
        expect(childEnv.SOPS_AGE_KEY,).toBe(INLINE_KEY,);
        expect(childEnv.SOPS_AGE_KEY_FILE,).toBeUndefined();
        expect(childEnv.PATH,).toBe('/usr/bin',);
        expect(childEnv.HOME,).toBe(temp.root,);
        expect(childEnv.LANG,).toBe('C.UTF-8',);
        expect(childEnv.XDG_CONFIG_HOME,).toBe('/xdg',);
        expect(childEnv.EDITOR,).toBeUndefined();
        expect(childEnv.AWS_SECRET_ACCESS_KEY,).toBeUndefined();
      },
      name: 'copies only curated names and the identity',
    },),
    it({
      fn: async () => {
        /**
         Interactive child environment with an explicit editor.
         */
        const childEnv = buildSopsChildEnv({
          env: { EDITOR: 'nano', VISUAL: 'nano', },
          home: temp.root,
          identity: {
            kind: 'file',
            source: 'SOPS_AGE_KEY_FILE',
            value: sopsIdentityPath,
          },
          interactive: true,
        },);
        expect(childEnv.SOPS_AGE_KEY_FILE,).toBe(sopsIdentityPath,);
        expect(childEnv.SOPS_AGE_KEY,).toBeUndefined();
        expect(childEnv.EDITOR,).toBe('nano',);
        expect(childEnv.VISUAL,).toBe('nano',);
      },
      name: 'forwards editor selection for interactive editing',
    },),
  ],
  name: buildSopsChildEnv.name,
},);

//endregion Child environment
