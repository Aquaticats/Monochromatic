/**
 The driver's age identity reading follows the moved monochromatic-dev path,
 falls back to the legacy mise path when the new file is missing, prefers the
 new file when both exist, and ignores the retired MISE_* identity variables.

 Every identity here is synthetic and disposable; no real age key or store is
 read or printed.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createTempRoot, } from '@monochromatic-dev/env-local-json-core/ts/fixture.ts';

import {
  valuesInTheAgeIdentity,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Synthetic age secret key text for the preferred path; built from parts so no
 file holds a continuous key-shaped string, and not a usable credential.
 */
const NEW_IDENTITY_TEXT: string = `${['AGE', 'SECRET', 'KEY',].join('-',)}-1${'A'.repeat(58,)}`.concat(
  String.fromCodePoint(10,),
);

/**
 Synthetic age secret key text for the legacy path; not a usable credential.
 */
const OLD_IDENTITY_TEXT: string = `${['AGE', 'SECRET', 'KEY',].join('-',)}-1${'B'.repeat(58,)}`.concat(
  String.fromCodePoint(10,),
);

//endregion Constants

//region Helpers

/**
 Writes one synthetic identity file under a disposable home.

 @param path - identity path to create

 @param content - synthetic identity text

 @example
 ```ts
 await writeIdentity({ path: newPath, content: NEW_IDENTITY_TEXT });
 ```
 */
async function writeIdentity({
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

/**
 Reads the identity values for one disposable home.

 @param home - disposable home directory

 @param environment - identity environment layered over an empty environment

 @returns what the age identity reader answered

 @example
 ```ts
 const answer = await readIdentity({ home, environment: {} });
 ```
 */
async function readIdentity({
  home,
  environment = {},
}: {
  readonly home: string;
  readonly environment?: Readonly<Record<string, string>>;
},) {
  return await valuesInTheAgeIdentity({
    environment,
    home,
  },);
}

//endregion Helpers

await describe({
  name: 'age identity default paths',
  children: [
    it({
      name: 'reads the monochromatic-dev path when only it exists',
      fn: async () => {
        await using home = await createTempRoot({ prefix: 'pi-age-identity-new-', },);
        await chmod(home.root, 0o700,);
        /**
         Preferred identity path under the disposable home.
         */
        const newPath = join(
          home.root,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: newPath,
          content: NEW_IDENTITY_TEXT,
        },);
        /**
         What the reader answered.
         */
        const answer = await readIdentity({ home: home.root, },);
        if (!('values' in answer))
          throw new Error('expected the new identity file to be read',);
        expect(answer.source,).toContain(newPath,);
        expect(answer.values.map(function valueOf(value,) {
          return value.value;
        },),).toEqual([NEW_IDENTITY_TEXT.trim(),],);
      },
    },),
    it({
      name: 'falls back to the legacy mise path when only it exists',
      fn: async () => {
        await using home = await createTempRoot({ prefix: 'pi-age-identity-old-', },);
        await chmod(home.root, 0o700,);
        /**
         Legacy identity path under the disposable home.
         */
        const oldPath = join(
          home.root,
          '.config',
          'mise',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: OLD_IDENTITY_TEXT,
        },);
        /**
         What the reader answered.
         */
        const answer = await readIdentity({ home: home.root, },);
        if (!('values' in answer))
          throw new Error('expected the legacy identity file to be read',);
        expect(answer.source,).toContain(oldPath,);
        expect(answer.values.map(function valueOf(value,) {
          return value.value;
        },),).toEqual([OLD_IDENTITY_TEXT.trim(),],);
      },
    },),
    it({
      name: 'prefers the monochromatic-dev path when both files exist',
      fn: async () => {
        await using home = await createTempRoot({ prefix: 'pi-age-identity-both-', },);
        await chmod(home.root, 0o700,);
        /**
         Preferred identity path under the disposable home.
         */
        const newPath = join(
          home.root,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: newPath,
          content: NEW_IDENTITY_TEXT,
        },);
        await writeIdentity({
          path: join(
            home.root,
            '.config',
            'mise',
            'age.txt',
          ),
          content: OLD_IDENTITY_TEXT,
        },);
        /**
         What the reader answered.
         */
        const answer = await readIdentity({ home: home.root, },);
        if (!('values' in answer))
          throw new Error('expected the preferred identity file to be read',);
        expect(answer.source,).toContain(newPath,);
        expect(answer.values.map(function valueOf(value,) {
          return value.value;
        },),).toEqual([NEW_IDENTITY_TEXT.trim(),],);
      },
    },),
    it({
      name: 'treats the retired MISE_* identity variables as no declaration',
      fn: async () => {
        await using home = await createTempRoot({ prefix: 'pi-age-identity-mise-vars-', },);
        await chmod(home.root, 0o700,);
        /**
         What the reader answered with only retired mise variables set.
         */
        const answer = await readIdentity({
          home: home.root,
          environment: {
            MISE_CONFIG_DIR: join(home.root, 'mise-config',),
            MISE_SOPS_AGE_KEY: NEW_IDENTITY_TEXT.trim(),
            MISE_SOPS_AGE_KEY_FILE: join(home.root, 'mise-identity.txt',),
          },
        },);
        expect(('absent' in answer) && answer.absent,).toBe(true,);
      },
    },),
    it({
      name: 'reports an unreadable preferred identity path as declared and unreadable',
      fn: async () => {
        await using home = await createTempRoot({ prefix: 'pi-age-identity-unreadable-', },);
        await chmod(home.root, 0o700,);
        /**
         Directory standing where the preferred identity file belongs.
         */
        const newPath = join(
          home.root,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await mkdir(newPath, { recursive: true, },);
        /**
         What the reader answered.
         */
        const answer = await readIdentity({ home: home.root, },);
        expect(('unreadable' in answer) && answer.unreadable,).toBe(true,);
      },
    },),
  ],
},);
