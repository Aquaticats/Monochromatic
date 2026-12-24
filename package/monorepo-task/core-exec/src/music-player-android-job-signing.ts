/**
 The signing-key steps of the Android job of `.github/workflows/music-player-release.yml`: the project release key from
 the repository secrets, which only a run on `main` reads, and a key made for this run only everywhere else.

 Neither step prints a secret: the release values are written to `GITHUB_ENV` as they arrive, and the generated password
 is masked before the first program that receives it runs.

 Imports only `node:` modules and sibling files that do, because a step runs before any workspace dependency is
 installed.

 @module
 */

import { randomBytes, } from 'node:crypto';
import { open, } from 'node:fs/promises';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

//region Names

/**
 File name of the restored release keystore in `RUNNER_TEMP`; the workflow's "Delete the key material" step removes it.
 */
const RELEASE_KEYSTORE_FILE = 'music-player-release.p12';

/**
 File name of the throwaway keystore in `RUNNER_TEMP`; the workflow's "Delete the key material" step removes it.
 */
const THROWAWAY_KEYSTORE_FILE = 'throwaway.p12';

/**
 Alias of the throwaway key.
 */
const THROWAWAY_ALIAS = 'throwaway';

/**
 The mask that keeps every file these steps make readable by the runner's user only, as `umask 077` does.
 */
const PRIVATE_UMASK = 0o077;

/**
 Permissions of a keystore file: read and write for its owner.
 */
const KEYSTORE_MODE = 0o600;

/**
 How many random bytes the throwaway password is made of.
 */
const PASSWORD_BYTES = 24;

/**
 Base64 characters removed from the password, so it is safe in every place Gradle and `keytool` take it.
 */
const PASSWORD_REMOVED_CHARACTERS = [
  '/',
  '+',
  '=',
] as const;

//endregion Names

/**
 Hands the four signing values to the later steps of the job through `GITHUB_ENV`.

 @param keystore - Path of the keystore

 @param storePassword - Keystore password

 @param alias - Key alias

 @param keyPassword - Key password

 @example
 ```ts
 await exportSigningValues({ keystore: '/tmp/a.p12', storePassword: 'p', alias: 'a', keyPassword: 'p', },);
 ```
 */
async function exportSigningValues(
  {
    keystore,
    storePassword,
    alias,
    keyPassword,
  }: {
    readonly keystore: string;
    readonly storePassword: string;
    readonly alias: string;
    readonly keyPassword: string;
  },
): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: [
      `MUSIC_PLAYER_KEYSTORE_FILE=${keystore}`,
      `MUSIC_PLAYER_KEYSTORE_PASSWORD=${storePassword}`,
      `MUSIC_PLAYER_KEY_ALIAS=${alias}`,
      `MUSIC_PLAYER_KEY_PASSWORD=${keyPassword}`,
      '',
    ].join('\n',),
  },);
}

/**
 The "Restore the project release key" step: decodes the keystore secret into `RUNNER_TEMP` with `base64 --decode` and
 exports the signing values.

 `base64` does the decoding, because it refuses text that is not base64 where `Buffer.from` would silently skip it.

 @throws {@link StepExitError} With status 1 when a variable is not set, and with `base64`'s status when the secret does
 not decode

 @example
 ```ts
 await restoreReleaseKey();
 ```
 */
export async function restoreReleaseKey(): Promise<void> {
  process.umask(PRIVATE_UMASK,);
  /**
   The encoded keystore.
   */
  const encoded = requiredEnvironment('KEYSTORE_BASE64',);
  /**
   Keystore password.
   */
  const storePassword = requiredEnvironment('KEYSTORE_PASSWORD',);
  /**
   Key alias.
   */
  const alias = requiredEnvironment('KEY_ALIAS',);
  /**
   Key password.
   */
  const keyPassword = requiredEnvironment('KEY_PASSWORD',);
  /**
   Where the keystore goes.
   */
  const keystore = `${requiredEnvironment('RUNNER_TEMP',)}/${RELEASE_KEYSTORE_FILE}`;
  {
    /**
     The keystore file, closed before the step goes on.
     */
    await using handle = await open(
      keystore,
      'w',
      KEYSTORE_MODE,
    );
    /**
     How the decoding ended.
     */
    const { status, } = await runProgram({
      file: 'base64',
      args: ['--decode',],
      input: encoded,
      stdoutFd: handle.fd,
      cwd: process.cwd(),
    },);
    if (status !== 0)
      throw new StepExitError(status,);
  }
  await exportSigningValues({
    keystore,
    storePassword,
    alias,
    keyPassword,
  },);
}

/**
 A password for a key that signs one run's APKs: random base64 without the characters that need quoting.

 @returns The password

 @example
 ```ts
 const password = throwawayPassword();
 ```
 */
function throwawayPassword(): string {
  return PASSWORD_REMOVED_CHARACTERS.reduce(
    function without(
      text: string,
      removed: string,
    ): string {
      return text.replaceAll(
        removed,
        '',
      );
    },
    randomBytes(PASSWORD_BYTES,)
      .toString('base64',),
  );
}

/**
 The "Create a throwaway key" step: a key generated for this run only, so an APK of any ref but `main` carries no
 project identity.

 @throws {@link StepExitError} With `keytool`'s status when it fails

 @example
 ```ts
 await createThrowawayKey();
 ```
 */
export async function createThrowawayKey(): Promise<void> {
  process.umask(PRIVATE_UMASK,);
  /**
   The password of both the store and the key.
   */
  const password = throwawayPassword();
  // Printed before keytool runs, so the runner masks the value in every later line of the log.
  say(`::add-mask::${password}`,);
  /**
   Where the keystore goes.
   */
  const keystore = `${requiredEnvironment('RUNNER_TEMP',)}/${THROWAWAY_KEYSTORE_FILE}`;
  await runProgramOrEnd({
    file: 'keytool',
    args: [
      '-genkeypair',
      '-alias',
      THROWAWAY_ALIAS,
      '-keyalg',
      'RSA',
      '-keysize',
      '2048',
      '-validity',
      '2',
      '-dname',
      'CN=Music Player throwaway, O=Monochromatic dry run',
      '-keystore',
      keystore,
      '-storetype',
      'PKCS12',
      '-storepass',
      password,
      '-keypass',
      password,
    ],
    cwd: process.cwd(),
  },);
  await exportSigningValues({
    keystore,
    storePassword: password,
    alias: THROWAWAY_ALIAS,
    keyPassword: password,
  },);
}
