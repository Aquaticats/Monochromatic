/**
 Importing the release signing key into a throwaway GnuPG home, listing the
 secret key fingerprints to sign with, and exporting their public keys for the
 repository description files.

 @module
 */

import { spawn, } from 'node:child_process';
import { mkdir, } from 'node:fs/promises';

import { runProgram, } from './github-actions-step-support.ts';
import {
  assertReleaseKeysMatchRepositoryPublicKey,
  RELEASE_SIGNING_PUBLIC_KEY_PATH,
} from './music-player-flatpak-repository-signing-key.ts';

/**
 Header of one armored private key block.
 */
const ARMOR_HEADER = '-----BEGIN PGP PRIVATE KEY BLOCK-----';

/**
 Footer of one armored private key block.
 */
const ARMOR_FOOTER = '-----END PGP PRIVATE KEY BLOCK-----';

/**
 Column that holds the fingerprint in a `--with-colons` fingerprint record.
 */
const FINGERPRINT_COLUMN = 9;

/**
 Exit status of a program that succeeded.
 */
const SUCCESS_STATUS = 0;



/**
 Signing keys imported for one release run.
 */
export type ReleaseKeySet = {
  readonly fingerprints: readonly string[];
  readonly publicKeys: readonly Buffer[];
};

/**
 Split concatenated armored private key blocks into one block per key.

 @param armoredKeys - secret text from the workflow secret

 @returns the blocks in their input order

 @throws {@link Error} When the text holds no complete key block

 @example
 ```ts
 const blocks = armoredKeyBlocks(secretText);
 ```
 */
function armoredKeyBlocks(armoredKeys: string,): readonly string[] {
  /**
   Blocks found so far.
   */
  const blocks: string[] = [];
  /**
   Where the search continues.
   */
  let position = 0;
  while (position < armoredKeys.length) {
    /**
     Start of the next key block.
     */
    const headerStart = armoredKeys.indexOf(
      ARMOR_HEADER,
      position,
    );
    if (headerStart === (-1)) break;
    /**
     End of that key block.
     */
    const footerStart = armoredKeys.indexOf(
      ARMOR_FOOTER,
      headerStart,
    );
    if (footerStart === (-1)) {
      throw new Error('The FLATPAK_GPG_PRIVATE_KEY secret has a PGP private key header without its end line. Restore the full armored key from the encrypted backup.',);
    }
    /**
     Index just after that key block's end line.
     */
    const footerEnd = footerStart + ARMOR_FOOTER.length;
    blocks.push(armoredKeys.slice(
      headerStart,
      footerEnd,
    ),);
    position = footerEnd;
  }
  if (blocks.length === 0) {
    throw new Error('The FLATPAK_GPG_PRIVATE_KEY secret holds no armored PGP private key block. Put the armored private key, including its BEGIN and END lines, into the secret.',);
  }
  return blocks;
}

/* oxlint-disable promise/avoid-new -- node:child_process exposes binary output only through event streams, so one Promise bridges them. */
/**
 Run a program whose standard output is binary and return those bytes.

 @param file - program name on `PATH`

 @param args - arguments passed with no shell between them

 @returns standard output as bytes

 @throws {@link Error} When the program cannot start or ends with a non-zero status

 @example
 ```ts
 const publicKey = await runBinaryProgram({ file: 'gpg', args: ['--export', fingerprint] });
 ```
 */
function runBinaryProgram({
  file,
  args,
}: {
  readonly file: string;
  readonly args: readonly string[];
}): Promise<Buffer> {
  return new Promise(
    function collectBinary(
      resolve: (value: Buffer,) => void,
      reject: (reason: Error,) => void,
    ): void {
      /**
       Child process running the program.
       */
      const child = spawn(
        file,
        [...args,],
        { stdio: [
          'pipe',
          'pipe',
          'pipe',
        ], },
      );
      /**
       Pieces of standard output.
       */
      const output: Buffer[] = [];
      /**
       Pieces of standard error.
       */
      const errors: string[] = [];
      child.stdout
        .on(
        'data',
        function collectOutput(chunk: Buffer,): void {
          output.push(chunk,);
        },
        );
      child.stderr
        .setEncoding('utf8',);
      child.stderr
        .on(
        'data',
        function collectError(chunk: string,): void {
          errors.push(chunk,);
        },
        );
      child.on(
        'error',
        function reportStartFailure(error: Error,): void {
          reject(new Error(`The program ${file} could not be started (${String(error,)}). Install it on the runner or put it on PATH before this step.`,),);
        },
      );
      child.on(
        'close',
        function reportExit(
          // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Node's child_process close event reports null when a signal ended the child.
          status: number | null,
        ): void {
          if (status !== SUCCESS_STATUS) {
            reject(new Error(`The program ${file} ended with status ${String(status,)} (${errors.join('',)
              .trim()}).`,),);
            return;
          }
          resolve(Buffer.concat(output,),);
        },
      );
      child.stdin
        .end();
    },
  );
}

/* oxlint-enable promise/avoid-new */

/**
 Run a GnuPG program that must succeed.

 @param args - GnuPG arguments, without the program name

 @param input - text for standard input, if any

 @returns standard output text

 @throws {@link Error} When GnuPG cannot start or ends with a non-zero status

 @example
 ```ts
 await runGpgChecked({ args: ['--homedir', home, '--batch', '--import'], input: block });
 ```
 */
async function runGpgChecked({
  args,
  input,
}: {
  readonly args: readonly string[];
  readonly input?: string;
}): Promise<string> {
  /**
   GnuPG result.
   */
  const result = await runProgram({
    file: 'gpg',
    args,
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    ...(input === undefined ? {} : { input, }),
  },);
  if (result.status !== SUCCESS_STATUS) {
    throw new Error(`gpg ${args.join(' ',)} ended with status ${String(result.status,)} (${result.stderr
      .trim()}). The FLATPAK_GPG_PRIVATE_KEY secret must hold a complete armored private key with no passphrase.`,);
  }
  return result.stdout;
}

/**
 Create an empty GnuPG home directory only this run reads.

 @param gnupgHome - directory to create

 @example
 ```ts
 await prepareGnupgHome(join(workDirectory, 'gnupg'));
 ```
 */
export async function prepareGnupgHome(gnupgHome: string,): Promise<void> {
  await mkdir(
    gnupgHome,
    {
      recursive: true,
      mode: 0o700,
    },
  );
}

/**
 Extract the primary-key fingerprints from a GnuPG `--with-colons --list-secret-keys` or `--show-keys` listing.

 @param listing - Colon-separated GnuPG output

 @param recordPrefixes - Record prefixes that mark a primary key, such as `sec:` or `pub:`

 @returns fingerprints in listing order

 @example
 ```ts
 primaryFingerprintsFromListing({ listing, recordPrefixes: ['sec:', 'sec#:',], });
 ```
 */
function primaryFingerprintsFromListing({
  listing,
  recordPrefixes,
}: {
  readonly listing: string;
  readonly recordPrefixes: readonly string[];
}): readonly string[] {
  /**
   Lines of the GnuPG listing.
   */
  const listingLines = listing.split('\n',);
  return listingLines.flatMap(function fingerprintOf(
    line: string,
    index: number,
  ): readonly string[] {
    if (!line.startsWith('fpr:',)) return [];
    /**
     Record directly before this fingerprint record.
     */
    const previous = listingLines[index - 1] ?? '';
    if (!recordPrefixes.some(function holdsPrefix(prefix: string,): boolean {
      return previous.startsWith(prefix,);
    },)) return [];
    /**
     Fingerprint from this record.
     */
    const fingerprint = line.split(':',)[FINGERPRINT_COLUMN] ?? '';
    return fingerprint === '' ? [] : [fingerprint];
  },);
}

/**
 Read the public key fingerprints from an armored or binary public key file.

 @param gnupgHome - throwaway GnuPG home the key is checked in

 @param publicKeyPath - path of the public key file

 @returns primary-key fingerprints in file order

 @throws {@link Error} When GnuPG cannot read the file or it holds no public key

 @example
 ```ts
 const fingerprints = await publicKeyFingerprintsOfFile({ gnupgHome, publicKeyPath });
 ```
 */
export async function publicKeyFingerprintsOfFile({
  gnupgHome,
  publicKeyPath,
}: {
  readonly gnupgHome: string;
  readonly publicKeyPath: string;
}): Promise<readonly string[]> {
  /**
   GnuPG result listing the keys in the file without importing them.
   */
  const result = await runProgram({
    file: 'gpg',
    args: [
      '--homedir',
      gnupgHome,
      '--batch',
      '--with-colons',
      '--show-keys',
      publicKeyPath,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (result.status !== SUCCESS_STATUS) {
    throw new Error(`The Flatpak repository public key file ${publicKeyPath} could not be read by gpg (${result.stderr
      .trim()}). Renew that file from the encrypted backup of MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY and rerun the release.`,);
  }
  /**
   Fingerprints of the primary public keys in the file.
   */
  const fingerprints = primaryFingerprintsFromListing({
    listing: result.stdout,
    recordPrefixes: [
      'pub:',
      'pub#:',
    ],
  },);
  if (fingerprints.length === 0) {
    throw new Error(`The Flatpak repository public key file ${publicKeyPath} holds no public key that gpg can read. Renew ${publicKeyPath} from the encrypted backup of MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY and rerun the release.`,);
  }
  return fingerprints;
}

/**
 Check that the release secret's public halves are the committed public key file the single file embeds.

 @param gnupgHome - throwaway GnuPG home holding the imported release keys

 @param releaseKeyFingerprints - fingerprints of the private keys in the secret

 @throws {@link Error} When the secret and the committed public key file hold different keys

 @example
 ```ts
 await assertReleaseKeysMatchRepositoryPublicKeyFile({ gnupgHome, releaseKeyFingerprints: keys.fingerprints });
 ```
 */
export async function assertReleaseKeysMatchRepositoryPublicKeyFile({
  gnupgHome,
  releaseKeyFingerprints,
}: {
  readonly gnupgHome: string;
  readonly releaseKeyFingerprints: readonly string[];
}): Promise<void> {
  assertReleaseKeysMatchRepositoryPublicKey({
    releaseKeyFingerprints,
    repositoryKeyFingerprints: await publicKeyFingerprintsOfFile({
      gnupgHome,
      publicKeyPath: RELEASE_SIGNING_PUBLIC_KEY_PATH,
    },),
  },);
}

/**
 Import the workflow's private key, list its secret fingerprints and export
 the matching public keys.

 @param gnupgHome - throwaway GnuPG home

 @param armoredKeys - secret text from the workflow secret

 @returns fingerprints to sign with and one binary public key per fingerprint

 @throws {@link Error} When the key cannot be imported or has no secret key

 @example
 ```ts
 const keys = await importReleaseKeys({ gnupgHome, armoredKeys });
 ```
 */
export async function importReleaseKeys({
  gnupgHome,
  armoredKeys,
}: {
  readonly gnupgHome: string;
  readonly armoredKeys: string;
}): Promise<ReleaseKeySet> {
  await runGpgChecked({
    args: [
      '--homedir',
      gnupgHome,
      '--batch',
      '--import',
    ],
    input: `${armoredKeyBlocks(armoredKeys,)
      .join('\n',)}\n`,
  },);
  /**
   Colon-separated listing of secret keys.
   */
  const listing = await runGpgChecked({
    args: [
      '--homedir',
      gnupgHome,
      '--batch',
      '--with-colons',
      '--list-secret-keys',
    ],
  },);
  /**
   Primary secret key fingerprints in listing order.
   */
  const fingerprints = primaryFingerprintsFromListing({
    listing,
    recordPrefixes: [
      'sec:',
      'sec#:',
    ],
  },);
  if (fingerprints.length === 0) {
    throw new Error('The imported FLATPAK_GPG_PRIVATE_KEY holds no secret signing key, so the release step cannot sign the repository. Import the armored private key, not only the public key.',);
  }
  /**
   Exported binary public keys in fingerprint order.
   */
  const publicKeys = await Promise.all(fingerprints.map(async function publicKeyOf(fingerprint: string,): Promise<Buffer> {
    return await runBinaryProgram({
      file: 'gpg',
      args: [
        '--homedir',
        gnupgHome,
        '--batch',
        '--export',
        fingerprint,
      ],
    },);
  },));
  return {
    fingerprints,
    publicKeys,
  };
}

/**
 Stop the throwaway GnuPG agent so the temporary home can be removed without a
 running helper behind it.

 @param gnupgHome - throwaway GnuPG home

 @example
 ```ts
 await stopGnupgAgent(gnupgHome);
 ```
 */
export async function stopGnupgAgent(gnupgHome: string,): Promise<void> {
  await runProgram({
    file: 'gpgconf',
    args: [
      '--homedir',
      gnupgHome,
      '--kill',
      'gpg-agent',
    ],
    discardStderr: true,
    reportStartFailure: false,
    cwd: process.cwd(),
  },);
}
