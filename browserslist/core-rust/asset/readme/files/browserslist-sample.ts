/**
 Builds the sample cache and lock before the first prompt for this package's
 README recordings.

 The two base64 sample files beside this module are npm-shaped gzip tarballs of
 the crate's committed caniuse-lite and node-releases data files.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';

/**
 Version of caniuse-lite pinned in `browserslist-data.lock.json`.
 */
const CANIUSE_VERSION = '1.0.30001835';

/**
 Version of node-releases pinned in `browserslist-data.lock.json`.
 */
const NODE_RELEASES_VERSION = '2.0.69';

/**
 Firefox ESR value pinned in `browserslist-data.lock.json`.
 */
const FIREFOX_ESR = '153.9.0esr';

/**
 Lock format version the crate reads and writes.
 */
const LOCK_VERSION = 1;

/**
 Indentation of rendered JSON files.
 */
const JSON_INDENT = 2;

/**
 Decodes one sample tarball into the cache and returns its npm integrity.

 @param home - invented home folder

 @param homeFile - base64 sample tarball file name under `sample-data`

 @returns `sha512-<base64>` integrity of the tarball

 @throws when the sample file cannot be read or the cache cannot be written
 */
async function placeTarball({
  home,
  homeFile,
}: {
  readonly home: string;
  readonly homeFile: string;
},): Promise<string> {
  /**
   User cache folder for browserslist.
   */
  const cacheDirectory = `${home}/.cache/browserslist`;
  await mkdir(
    cacheDirectory,
    { recursive: true, },
  );
  /**
   Base64 text of the tarball.
   */
  const encoded = await readFile(
    `${home}/sample-data/${homeFile}`,
    'utf8',
  );
  /**
   Tarball bytes.
   */
  const bytes = Buffer.from(
    encoded,
    'base64',
  );
  /**
   SHA-512 digest of the tarball.
   */
  const digest = createHash('sha512',)
    .update(bytes,)
    .digest();
  await writeFile(
    `${cacheDirectory}/${digest.toString('hex',)}.tgz`,
    bytes,
  );
  return `sha512-${digest.toString('base64',)}`;
}

/**
 Invented home folder the recording starts in.
 */
const home = homedir();
/**
 Integrity of the caniuse-lite tarball.
 */
const caniuseIntegrity = await placeTarball({
  home,
  homeFile: 'caniuse-lite-1.0.30001835.tgz.base64.txt',
},);
/**
 Integrity of the node-releases tarball.
 */
const nodeReleasesIntegrity = await placeTarball({
  home,
  homeFile: 'node-releases-2.0.69.tgz.base64.txt',
},);
/**
 Lock document matching the committed lock's layout.
 */
const lock = {
  'caniuse-lite': {
    integrity: caniuseIntegrity,
    version: CANIUSE_VERSION,
  },
  firefoxEsr: FIREFOX_ESR,
  lockVersion: LOCK_VERSION,
  'node-releases': {
    integrity: nodeReleasesIntegrity,
    version: NODE_RELEASES_VERSION,
  },
};
await writeFile(
  `${home}/browserslist-data.lock.json`,
  `${JSON.stringify(
    lock,
    null,
    JSON_INDENT,
  )}\n`,
);
