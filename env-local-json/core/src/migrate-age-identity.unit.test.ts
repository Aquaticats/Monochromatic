/**
 Age identity migration tests: the legacy copy is copied with its mode, the old
 file is left in place, an existing new file is never overwritten, and failures
 name paths only.

 Every home and identity here is disposable and synthetic; no real age key is
 read or written.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  readFile,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createTempRoot, } from './fixture.ts';
import {
  EnvLocalJsonAgeIdentityMigrationError,
  migrateAgeIdentity,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Synthetic legacy identity text; not a usable credential.
 */
const SYNTHETIC_IDENTITY_TEXT = 'synthetic legacy identity placeholder';

/**
 Synthetic destination identity text used by the no-overwrite case.
 */
const DESTINATION_IDENTITY_TEXT = 'synthetic destination identity placeholder';

/**
 Mode a generated age identity normally has.
 */
const IDENTITY_MODE = 0o600;

/**
 Another mode whose preservation the migration proves.
 */
const OTHER_IDENTITY_MODE = 0o640;

/**
 Built CLI entry point used by the user-boundary case.
 */
const BUILT_BIN = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'bin.mjs',
);

//endregion Constants

//region Fixtures

/**
 Disposable fixture root shared by the cases, removed when this module's scope
 ends.
 */
await using tempRoot = await createTempRoot({ prefix: 'env-local-json-migration-', },);

/** Fixture root the cases read; `tempRoot` owns its removal. */
const temp = tempRoot;

//endregion Fixtures

//region Helpers

/**
 Creates one identity file with a chosen mode.

 @param path - identity path to create

 @param content - placeholder text written into the file

 @param mode - file mode to set

 @example
 ```ts
 await writeIdentity({ path: oldPath, content: SYNTHETIC_IDENTITY_TEXT, mode: IDENTITY_MODE });
 ```
 */
async function writeIdentity({
  path,
  content,
  mode,
}: {
  readonly path: string;
  readonly content: string;
  readonly mode: number;
},): Promise<void> {
  await mkdir(
    join(path, '..',),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
    {
      encoding: 'utf8',
      mode,
    },
  );
  await chmod(path, mode,);
}

/**
 Reads a file's mode bits.

 @param path - file path

 @returns permission bits of the file

 @example
 ```ts
 const mode = await modeOf(newPath);
 ```
 */
async function modeOf(path: string,): Promise<number> {
  /**
   Metadata of the file.
   */
  const metadata = await stat(path,);
  return metadata.mode & 0o777;
}

/**
 Captures the rejection of a migration call.

 @param options - environment and home passed to the migration

 @returns rejection value

 @throws Error when the migration unexpectedly resolves

 @example
 ```ts
 const error = await captureMigrationError({ env: {}, home });
 ```
 */
async function captureMigrationError({
  env,
  home,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly home: string;
},): Promise<unknown> {
  try {
    await migrateAgeIdentity({
      env,
      home,
    },);
  }
  catch (error) {
    return error;
  }
  throw new Error('expected the identity migration to fail',);
}

//endregion Helpers

//region Migration

await describe({
  children: [
    it({
      fn: async () => {
        /**
         Disposable home holding the legacy identity.
         */
        const home = join(temp.root, 'home-copy-0600',);
        /**
         Legacy identity path.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        /**
         New identity path.
         */
        const newPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: SYNTHETIC_IDENTITY_TEXT,
          mode: IDENTITY_MODE,
        },);
        /**
         Outcome of the migration.
         */
        const outcome = await migrateAgeIdentity({
          env: {},
          home,
        },);
        expect(outcome,).toEqual({
          from: oldPath,
          status: 'copied',
          to: newPath,
        },);
        expect(await readFile(newPath, 'utf8',),).toBe(SYNTHETIC_IDENTITY_TEXT,);
        expect(await readFile(oldPath, 'utf8',),).toBe(SYNTHETIC_IDENTITY_TEXT,);
        expect(await modeOf(newPath,),).toBe(IDENTITY_MODE,);
        expect(await modeOf(oldPath,),).toBe(IDENTITY_MODE,);
      },
      name: 'copies the legacy identity with mode 0600 and leaves the old copy in place',
    },),
    it({
      fn: async () => {
        /**
         Disposable home holding an identity with another mode.
         */
        const home = join(temp.root, 'home-copy-0640',);
        /**
         Legacy identity path.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        /**
         New identity path.
         */
        const newPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: SYNTHETIC_IDENTITY_TEXT,
          mode: OTHER_IDENTITY_MODE,
        },);
        await migrateAgeIdentity({
          env: {},
          home,
        },);
        expect(await modeOf(newPath,),).toBe(OTHER_IDENTITY_MODE,);
        expect(await modeOf(oldPath,),).toBe(OTHER_IDENTITY_MODE,);
      },
      name: 'preserves the legacy identity file mode',
    },),
    it({
      fn: async () => {
        /**
         Disposable home holding both identity files.
         */
        const home = join(temp.root, 'home-destination-exists',);
        /**
         Legacy identity path.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        /**
         New identity path.
         */
        const newPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: SYNTHETIC_IDENTITY_TEXT,
          mode: IDENTITY_MODE,
        },);
        await writeIdentity({
          path: newPath,
          content: DESTINATION_IDENTITY_TEXT,
          mode: IDENTITY_MODE,
        },);
        /**
         Outcome when the new file already exists.
         */
        const outcome = await migrateAgeIdentity({
          env: {},
          home,
        },);
        expect(outcome,).toEqual({
          from: oldPath,
          status: 'destination-exists',
          to: newPath,
        },);
        expect(await readFile(newPath, 'utf8',),).toBe(DESTINATION_IDENTITY_TEXT,);
        expect(await readFile(oldPath, 'utf8',),).toBe(SYNTHETIC_IDENTITY_TEXT,);
      },
      name: 'leaves an existing new identity and the legacy copy unchanged',
    },),
    it({
      fn: async () => {
        /**
         Disposable home with no legacy identity.
         */
        const home = join(temp.root, 'home-legacy-absent',);
        await mkdir(home, { recursive: true, },);
        /**
         Outcome when there is nothing to copy.
         */
        const outcome = await migrateAgeIdentity({
          env: {},
          home,
        },);
        expect(outcome.status,).toBe('legacy-absent',);
        expect(outcome.to,).toBe(
          join(
            home,
            '.config',
            'monochromatic-dev',
            'age.txt',
          ),
        );
      },
      name: 'reports an absent legacy identity without creating the new path',
    },),
    it({
      fn: async () => {
        /**
         Disposable home whose legacy identity path is a directory.
         */
        const home = join(temp.root, 'home-legacy-directory',);
        /**
         Legacy path that is a folder instead of a file.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        await mkdir(oldPath, { recursive: true, },);
        /**
         Rejection raised for a non-file legacy path.
         */
        const caught = await captureMigrationError({
          env: {},
          home,
        },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonAgeIdentityMigrationError,);
        if (!(caught instanceof EnvLocalJsonAgeIdentityMigrationError))
          throw new Error('directory legacy path rejection was not the migration error',);
        expect(caught.reason,).toBe('legacy-not-a-file',);
        expect(caught.message,).not.toContain(SYNTHETIC_IDENTITY_TEXT,);
      },
      name: 'refuses a legacy identity path that is not a regular file',
    },),
    it({
      fn: async () => {
        /**
         Disposable home whose legacy identity path is a symlink loop.
         */
        const home = join(temp.root, 'home-legacy-loop',);
        /**
         Legacy path holding a self-referential symlink.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        await mkdir(
          join(oldPath, '..',),
          { recursive: true, },
        );
        await symlink('age.txt', oldPath,);
        /**
         Rejection raised when the legacy path cannot be inspected.
         */
        const caught = await captureMigrationError({
          env: {},
          home,
        },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonAgeIdentityMigrationError,);
        if (!(caught instanceof EnvLocalJsonAgeIdentityMigrationError))
          throw new Error('unreadable legacy path rejection was not the migration error',);
        expect(caught.reason,).toBe('legacy-unreadable',);
      },
      name: 'refuses an unreadable legacy identity path',
    },),
    it({
      fn: async () => {
        /**
         Disposable home whose destination directory name is occupied by a file.
         */
        const home = join(temp.root, 'home-destination-blocked',);
        /**
         Legacy identity path.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: SYNTHETIC_IDENTITY_TEXT,
          mode: IDENTITY_MODE,
        },);
        await writeFile(
          join(
            home,
            '.config',
            'monochromatic-dev',
          ),
          'not a directory',
          'utf8',
        );
        /**
         Rejection raised for an unusable destination path.
         */
        const caught = await captureMigrationError({
          env: {},
          home,
        },);
        expect(caught,).toBeInstanceOf(EnvLocalJsonAgeIdentityMigrationError,);
        if (!(caught instanceof EnvLocalJsonAgeIdentityMigrationError))
          throw new Error('blocked destination rejection was not the migration error',);
        expect(caught.reason,).toBe('destination-unusable',);
      },
      name: 'reports a destination path that cannot be created',
    },),
    it({
      fn: async () => {
        /**
         Disposable home where the built CLI copies the identity.
         */
        const home = join(temp.root, 'home-cli',);
        /**
         Legacy identity path.
         */
        const oldPath = join(
          home,
          '.config',
          'mise',
          'age.txt',
        );
        /**
         New identity path.
         */
        const newPath = join(
          home,
          '.config',
          'monochromatic-dev',
          'age.txt',
        );
        await writeIdentity({
          path: oldPath,
          content: SYNTHETIC_IDENTITY_TEXT,
          mode: IDENTITY_MODE,
        },);
        /**
         Built CLI run with a disposable home and no XDG override.
         */
        const run = spawnSync(
          process.execPath,
          [BUILT_BIN, 'migrate-age-identity',],
          {
            encoding: 'utf8',
            env: {
              HOME: home,
              PATH: process.env.PATH
                ?? '',
            },
          },
        );
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(oldPath,);
        expect(run.stdout,).toContain(newPath,);
        expect(run.stdout,).not.toContain(SYNTHETIC_IDENTITY_TEXT,);
        expect(await readFile(newPath, 'utf8',),).toBe(SYNTHETIC_IDENTITY_TEXT,);
        expect(await readFile(oldPath, 'utf8',),).toBe(SYNTHETIC_IDENTITY_TEXT,);
      },
      name: 'copies through the built CLI and prints paths without the identity text',
    },),
    it({
      fn: async () => {
        /**
         Built CLI run with an extra migrate argument.
         */
        const run = spawnSync(
          process.execPath,
          [BUILT_BIN, 'migrate-age-identity', 'unexpected',],
          {
            encoding: 'utf8',
            env: {
              HOME: temp.root,
              PATH: process.env.PATH
                ?? '',
            },
          },
        );
        expect(run.status,).toBe(2,);
        expect(run.stdout,).toBe('',);
        expect(run.stderr,).toContain('usage: env-local-json edit <file>',);
        expect(run.stderr,).toContain('env-local-json exec --keys <names> -- <program>',);
        expect(run.stderr,).toContain('env-local-json migrate-age-identity',);
      },
      name: 'rejects extra migrate arguments with one usage naming edit, exec and migrate',
    },),
  ],
  name: migrateAgeIdentity.name,
},);

//endregion Migration
