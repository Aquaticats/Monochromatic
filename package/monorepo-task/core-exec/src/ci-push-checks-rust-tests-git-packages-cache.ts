/**
 The key, folder, and checksum manifest of the Git packages the Rust tests prepare-runner keeps in the job's cache.

 The key holds the Git release the leg asks for, the Ubuntu release, and a digest of the runner image's installed
 packages, so a cache entry is used only on an image whose packages match the ones the cached set was made against; a
 newer image restores the family's newest entry through its prefix, falls back to the archive when that set cannot
 install, and saves the renewed set under the new image's key. The manifest records the SHA-256 checksum of every cached
 `.deb` package; a file that is missing or no longer matches its recorded checksum is never installed.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
  readdir,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  failWith,
  runProgram,
} from './github-actions-step-support.ts';

//region Constants

/**
 The family prefix of the cache keys of Git's Ubuntu packages.
 */
export const GIT_PACKAGES_CACHE_FAMILY = 'git-apt-packages-v1';

/**
 The environment variable that names the folder the job restores and saves the Git packages in.
 */
export const GIT_PACKAGES_CACHE_FOLDER_VARIABLE = 'GIT_APT_CACHE_FOLDER';

/**
 The file in the cache folder that records every package's SHA-256 checksum.
 */
export const GIT_PACKAGES_CHECKSUMS_FILE_NAME = 'sha256sums';

/**
 Number of hexadecimal characters in a SHA-256 checksum.
 */
const SHA256_HEX_LENGTH = 64;

/**
 The characters a lowercase hexadecimal checksum uses.
 */
const SHA256_HEX_CHARACTERS = '0123456789abcdef';

/**
 The separator between a checksum and a file name in the manifest, as `sha256sum` writes it.
 */
const CHECKSUM_SEPARATOR = '  ';

/**
 Answer of {@link readChecksumManifest} when no valid manifest lies in the folder.
 */
const NO_CHECKSUM_MANIFEST: unique symbol = Symbol('the folder holds no valid Git package checksum manifest',);

//endregion Constants

//region Key and Ubuntu release

/**
 The cache key of Git's packages for one Git release on one Ubuntu release on one runner image.

 @param git - The Git release the leg asks for, such as `2.56.0`

 @param ubuntuRelease - The Ubuntu codename, such as `resolute`

 @param imageDigest - Digest of the runner image's installed packages, from {@link runnerImageDigestOf}

 @returns The cache key

 @throws {@link Error} When any part is empty

 @example
 ```ts
 gitPackagesCacheKey({ git: '2.56.0', ubuntuRelease: 'resolute', imageDigest: digest });
 ```
 */
export function gitPackagesCacheKey({
  git,
  ubuntuRelease,
  imageDigest,
}: {
  readonly git: string;
  readonly ubuntuRelease: string;
  readonly imageDigest: string;
},): string {
  if (
    (git === '')
      || (ubuntuRelease === '')
      || (imageDigest === '')
  )
    throw new Error('the Git package cache key needs a Git release, an Ubuntu release and a runner image digest',);
  return `${GIT_PACKAGES_CACHE_FAMILY}-${git}-${ubuntuRelease}-${imageDigest}`;
}

/**
 The cache key prefix of Git's packages for one Git release on one Ubuntu release, across runner images.

 @param git - The Git release the leg asks for

 @param ubuntuRelease - The Ubuntu codename

 @returns The restore prefix, ending in `-`

 @example
 ```ts
 gitPackagesCacheKeyPrefix({ git: '2.56.0', ubuntuRelease: 'resolute' });
 // 'git-apt-packages-v1-2.56.0-resolute-'
 ```
 */
export function gitPackagesCacheKeyPrefix({
  git,
  ubuntuRelease,
}: {
  readonly git: string;
  readonly ubuntuRelease: string;
},): string {
  if ((git === '') || (ubuntuRelease === ''))
    throw new Error('the Git package cache key prefix needs both a Git release and an Ubuntu release',);
  return `${GIT_PACKAGES_CACHE_FAMILY}-${git}-${ubuntuRelease}-`;
}

/**
 A digest of the runner's installed package list and image version, which changes when the image's dependencies do.

 Reads `/var/lib/dpkg/status` and the `ImageVersion` variable. The cached Git packages install on an image only while its
 installed package versions match the ones the set was downloaded against; a dependency missing or newer on a new image
 changes this digest, so the renewed set is saved under a new key.

 @returns A lowercase SHA-256 digest

 @example
 ```ts
 const digest = await runnerImageDigestOf({ cwd: process.cwd() });
 ```
 */
export async function runnerImageDigestOf({ cwd: _cwd }: { readonly cwd: string; },): Promise<string> {
  /**
   The installed package list the image carries.
   */
  const status = await readFile('/var/lib/dpkg/status',);
  /**
   The image version the runner names, empty when none.
   */
  const { ImageVersion: imageVersion = '', } = process.env;
  return createHash('sha256',)
    .update(imageVersion,)
    .update('\0',)
    .update(status,)
    .digest('hex',);
}

/**
 Ubuntu's release codename, which is also the suite of Git's archive.

 @param cwd - Folder to run `lsb_release` in

 @returns The codename, such as `resolute`

 @throws {@link StepExitError} When `lsb_release` names no release

 @example
 ```ts
 const release = await ubuntuReleaseCodenameOf({ cwd: process.cwd() });
 ```
 */
export async function ubuntuReleaseCodenameOf({ cwd, }: { readonly cwd: string; },): Promise<string> {
  /**
   What `lsb_release` answered.
   */
  const answer = await runProgram({
    file: 'lsb_release',
    args: [
      '--codename',
      '--short',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  /**
   The codename, empty when the program failed.
   */
  const suite = answer.status === 0 ? answer.stdout
    .trim() : '';
  if (suite === '') failWith({
    message: '::error::lsb_release named no Ubuntu release, so the suite of Git\'s Ubuntu packages is not known. This step is for the Ubuntu images of the push checks.',
    status: 1,
  },);
  return suite;
}

//endregion Key and Ubuntu release

//region The checksum manifest

/**
 Whether text is exactly a lowercase SHA-256 hexadecimal digest.

 @param text - Text to check

 @returns Whether it has 64 lowercase hexadecimal characters

 @example
 ```ts
 isSha256Hex('a'.repeat(64)); // true
 ```
 */
function isSha256Hex(text: string,): boolean {
  if (text.length !== SHA256_HEX_LENGTH) return false;
  for (const character of text) {
    if (!SHA256_HEX_CHARACTERS.includes(character,)) return false;
  }
  return true;
}

/**
 The SHA-256 checksum of one file.

 @param path - File to read

 @returns Its lowercase hexadecimal SHA-256 checksum

 @example
 ```ts
 const digest = await sha256OfFile(cacheFile);
 ```
 */
async function sha256OfFile(path: string,): Promise<string> {
  return createHash('sha256',)
    .update(await readFile(path,),)
    .digest('hex',);
}

/**
 Checks whether one manifest file name is a plain `.deb` file name.

 @param name - File name from the manifest

 @returns Whether it holds no folder part and ends in `.deb`

 @example
 ```ts
 isDebFileName('git_2.56.1_amd64.deb'); // true
 ```
 */
function isDebFileName(name: string,): boolean {
  return (name.length > '.deb'.length)
    && name.endsWith('.deb',)
    && (basename(name,) === name);
}

/**
 One cached package's recorded checksum.
 */
export type CachedPackageChecksum = {
  /**
   The `.deb` file name.
   */
  readonly name: string;
  /**
   Its lowercase hexadecimal SHA-256 checksum.
   */
  readonly digest: string;
};

/**
 Reads and parses the checksum manifest, answering nothing when it is absent or not valid manifest text.

 @param folder - Cache folder

 @returns The recorded checksums, or nothing when the manifest is missing or malformed

 @example
 ```ts
 const checksums = await readChecksumManifest({ folder });
 ```
 */
async function readChecksumManifest({
  folder,
}: {
  readonly folder: string;
},): Promise<readonly CachedPackageChecksum[] | typeof NO_CHECKSUM_MANIFEST> {
  /**
   Where the manifest should lie.
   */
  const manifestPath = join(
    folder,
    GIT_PACKAGES_CHECKSUMS_FILE_NAME,
  );
  /**
   What lies there, when anything does.
   */
  const facts = await stat(
    manifestPath,
    { throwIfNoEntry: false, },
  );
  if (facts?.isFile() !== true) return NO_CHECKSUM_MANIFEST;
  /**
   The manifest's text.
   */
  const text = await readFile(
    manifestPath,
    'utf8',
  );
  /**
   One checksum for each recorded file.
   */
  const checksums: CachedPackageChecksum[] = [];
  /**
   File names already seen, so a repeated name cannot hide a second package.
   */
  const seen = new Set<string>();
  for (const line of text.split('\n',)) {
    if (line === '') continue;
    /**
     Where the separator starts, after the digest.
     */
    const separatorAt = line.indexOf(CHECKSUM_SEPARATOR,);
    if (separatorAt !== SHA256_HEX_LENGTH) return NO_CHECKSUM_MANIFEST;
    /**
     The recorded digest.
     */
    const digest = line.slice(
      0,
      SHA256_HEX_LENGTH,
    );
    /**
     The recorded file name.
     */
    const name = line.slice(SHA256_HEX_LENGTH + CHECKSUM_SEPARATOR.length,);
    if (!isSha256Hex(digest,)) return NO_CHECKSUM_MANIFEST;
    if (!isDebFileName(name,)) return NO_CHECKSUM_MANIFEST;
    if (seen.has(name,)) return NO_CHECKSUM_MANIFEST;
    seen.add(name,);
    checksums.push({
      name,
      digest,
    },);
  }
  return checksums;
}

/**
 Records the checksums of the downloaded packages beside them in the cache folder.

 @param folder - Cache folder

 @param fileNames - The `.deb` files in the folder

 @throws {@link Error} When no package was downloaded

 @example
 ```ts
 await writeGitPackagesChecksums({ folder, fileNames });
 ```
 */
export async function writeGitPackagesChecksums({
  folder,
  fileNames,
}: {
  readonly folder: string;
  readonly fileNames: readonly string[];
},): Promise<void> {
  if (fileNames.length === 0) throw new Error('no Git package was downloaded to record checksums for',);
  /**
   The file names, sorted.
   */
  const sortedNames = [...fileNames,].toSorted();
  /**
   The checksum lines, sorted by file name.
   */
  const lines = await Promise.all(sortedNames.map(async function lineOf(fileName: string,): Promise<string> {
    /**
     The file's checksum.
     */
    const digest = await sha256OfFile(join(
      folder,
      fileName,
    ),);
    return `${digest}${CHECKSUM_SEPARATOR}${fileName}`;
  },),);
  await writeFile(
    join(
      folder,
      GIT_PACKAGES_CHECKSUMS_FILE_NAME,
    ),
    `${lines.join('\n',)}\n`,
    'utf8',
  );
}

/**
 What the cache folder holds: verified packages, no entry, or an entry whose files did not match the recorded checksums.
 */
export type VerifiedGitPackages = {
  /**
   Whether the cache is usable.
   */
  readonly kind: 'absent' | 'invalid' | 'valid';
  /**
   Why an entry was not usable, empty when it is absent or valid.
   */
  readonly reason: string;
  /**
   The verified `.deb` file names, sorted, empty unless `kind` is `valid`.
   */
  readonly files: readonly string[];
};

/**
 Checks that every package the manifest names is present and matches its recorded SHA-256 checksum.

 @param folder - Cache folder

 @returns Whether the cache is valid, absent, or invalid, with its verified file names or the reason it is unusable

 @example
 ```ts
 const cache = await verifiedGitPackagesOf({ folder });
 ```
 */
export async function verifiedGitPackagesOf({
  folder,
}: {
  readonly folder: string;
},): Promise<VerifiedGitPackages> {
  /**
   The checksums the manifest holds.
   */
  const checksums = await readChecksumManifest({ folder, },);
  if (checksums === NO_CHECKSUM_MANIFEST) return {
    kind: 'absent',
    reason: `no valid ${GIT_PACKAGES_CHECKSUMS_FILE_NAME} manifest lies in ${folder}`,
    files: [],
  };
  if (checksums.length === 0) return {
    kind: 'invalid',
    reason: `the ${GIT_PACKAGES_CHECKSUMS_FILE_NAME} manifest in ${folder} records no packages`,
    files: [],
  };
  /**
   What checking each recorded package found.
   */
  const checked = await Promise.all(checksums.map(async function check(checksum: CachedPackageChecksum,): Promise<VerifiedGitPackages> {
    /**
     Where the cached package should lie.
     */
    const path = join(
      folder,
      checksum.name,
    );
    /**
     What lies there.
     */
    const facts = await stat(
      path,
      { throwIfNoEntry: false, },
    );
    if (facts?.isFile() !== true) return {
      kind: 'invalid' as const,
      reason: `the cached Git package ${checksum.name} is missing from ${folder}`,
      files: [],
    };
    /**
     The checksum the file has now.
     */
    const actual = await sha256OfFile(path,);
    if (actual !== checksum.digest) return {
      kind: 'invalid' as const,
      reason: `the cached Git package ${checksum.name} has SHA-256 ${actual}, not the recorded ${checksum.digest}`,
      files: [],
    };
    return {
      kind: 'valid' as const,
      reason: '',
      files: [checksum.name,],
    };
  },),);
  /**
   The first package that failed its check, when one did.
   */
  const bad = checked.find(function isInvalid(entry,) {
    return entry.kind === 'invalid';
  },);
  if (bad !== undefined) return bad;
  return {
    kind: 'valid',
    reason: '',
    files: checked.flatMap(function namesOf(entry,) {
      return entry.files;
    },),
  };
}

//endregion The checksum manifest

//region The cache folder

/**
 Empties the cache folder and makes its `partial` folder ready for APT.

 @param folder - Cache folder

 @example
 ```ts
 await prepareEmptyGitPackagesCache({ folder });
 ```
 */
export async function prepareEmptyGitPackagesCache({ folder, }: { readonly folder: string; },): Promise<void> {
  await rm(
    folder,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    join(
      folder,
      'partial',
    ),
    { recursive: true, },
  );
}

/**
 Lists the `.deb` packages APT downloaded into the cache folder.

 @param folder - Cache folder

 @returns The `.deb` file names, sorted

 @example
 ```ts
 const packages = await packageArchiveFilesOf({ folder });
 ```
 */
export async function packageArchiveFilesOf({ folder, }: { readonly folder: string; },): Promise<readonly string[]> {
  /**
   What the folder holds.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   The `.deb` file names found.
   */
  const files: string[] = [];
  for (const entry of entries) {
    if (!entry.isFile()) continue;
    /**
     The entry's file name.
     */
    const { name, } = entry;
    if (!name.endsWith('.deb',)) continue;
    files.push(name,);
  }
  return files.toSorted();
}

/**
 Removes APT's root-only working files from the cache folder, so the job's cache tar can read the folder.

 @param folder - Cache folder

 @example
 ```ts
 await removeAptCacheWorkingFiles({ folder });
 ```
 */
export async function removeAptCacheWorkingFiles({ folder, }: { readonly folder: string; },): Promise<void> {
  await rm(
    join(
      folder,
      'partial',
    ),
    {
      recursive: true,
      force: true,
    },
  );
  await rm(
    join(
      folder,
      'lock',
    ),
    { force: true, },
  );
}

//endregion The cache folder
