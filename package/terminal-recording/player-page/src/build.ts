/**
 Build script for the terminal recording player page.
 
 Verifies the copied asciinema-player assets against their pinned checksums,
 then assembles the static site under `dist/site/`: the HTML page, the client
 bundle, page styles, the player script and stylesheet, and the third-party
 notices.
 
 Requires `pants --no-pantsd export-codegen //package/terminal-recording/player-page:build.js.client`
 to have run first so `dist/client/main.js` exists.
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
  join,
} from 'node:path';

import {
  renderPage,
} from './page.ts';
import {
  ASCIINEMA_PLAYER_CSS_SHA256,
  ASCIINEMA_PLAYER_MIN_JS_SHA256,
  ASCIINEMA_PLAYER_SCRIPT_FILE,
  ASCIINEMA_PLAYER_STYLESHEET_FILE,
  ASCIINEMA_PLAYER_VERSION,
  THIRD_PARTY_NOTICES_FILE,
} from './vendor.ts';

/**
 Absolute path to this package's root directory.
 */
const PACKAGE_DIR: string = new URL(
  '..',
  import.meta.url,
)
  .pathname;

/**
 Output directory for the static GitHub Pages site.
 */
const SITE_DIR = join(
  PACKAGE_DIR,
  'dist',
  'site',
);

/**
 Computes the lowercase hex SHA-256 digest of one byte buffer.
 
 @param bytes - bytes to hash
 
 @returns lowercase hex digest
 
 @example
 ```ts
 sha256Hex(Buffer.from('abc'));
 ```
 */
function sha256Hex(bytes: Uint8Array,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Refuses a copied player asset whose bytes differ from the pinned checksum.
 
 @param fileName - asset file name reported in the failure
 
 @param bytes - asset bytes to hash
 
 @param expectedSha256 - pinned SHA-256 digest for the asset
 
 @throws Error when the bytes differ from the pinned digest
 */
function verifyAsset({
  fileName,
  bytes,
  expectedSha256,
}: {
  readonly fileName: string;
  readonly bytes: Uint8Array;
  readonly expectedSha256: string;
},): void {
  /**
   Digest of the copied bytes.
   */
  const actualSha256 = sha256Hex(bytes,);
  if (actualSha256 !== expectedSha256) {
    throw new Error(
      `${fileName} does not match the pinned asciinema-player ${ASCIINEMA_PLAYER_VERSION} checksum: expected ${expectedSha256}, got ${actualSha256}.`,
    );
  }
}

/**
 Reads the copied player script and stylesheet and checks both checksums.
 
 @returns verified script and stylesheet bytes
 */
async function readVerifiedPlayerAssets(): Promise<{
  readonly script: Uint8Array;
  readonly stylesheet: Uint8Array;
}> {
  /**
   Copied standalone player script bytes.
   */
  const script = await readFile(
    join(
      PACKAGE_DIR,
      'src',
      'vendor',
      ASCIINEMA_PLAYER_SCRIPT_FILE,
    ),
  );
  /**
   Copied player stylesheet bytes.
   */
  const stylesheet = await readFile(
    join(
      PACKAGE_DIR,
      'src',
      'vendor',
      ASCIINEMA_PLAYER_STYLESHEET_FILE,
    ),
  );
  verifyAsset({
    fileName: ASCIINEMA_PLAYER_SCRIPT_FILE,
    bytes: script,
    expectedSha256: ASCIINEMA_PLAYER_MIN_JS_SHA256,
  },);
  verifyAsset({
    fileName: ASCIINEMA_PLAYER_STYLESHEET_FILE,
    bytes: stylesheet,
    expectedSha256: ASCIINEMA_PLAYER_CSS_SHA256,
  },);
  return {
    script,
    stylesheet,
  };
}

console.error('[player-page] building...',);

/**
 Verified vendor player assets.
 */
const assets = await readVerifiedPlayerAssets();

/**
 Client bundle assembled by the client rolldown step.
 */
const appJs = await readFile(
  join(
    PACKAGE_DIR,
    'dist',
    'client',
    'main.js',
  ),
  'utf8',
);

/**
 Hand-written page stylesheet.
 */
const pageCss = await readFile(
  join(
    PACKAGE_DIR,
    'src',
    'page.css',
  ),
);

/**
 Third-party license notices for the redistributed player assets.
 */
const notices = await readFile(
  join(
    PACKAGE_DIR,
    'src',
    'vendor',
    THIRD_PARTY_NOTICES_FILE,
  ),
);

await mkdir(
  SITE_DIR,
  { recursive: true, },
);

await Promise.all([
  writeFile(
    join(
      SITE_DIR,
      'index.html',
    ),
    renderPage({ js: appJs, },),
    'utf8',
  ),
  writeFile(
    join(
      SITE_DIR,
      'page.css',
    ),
    pageCss,
  ),
  writeFile(
    join(
      SITE_DIR,
      ASCIINEMA_PLAYER_SCRIPT_FILE,
    ),
    assets.script,
  ),
  writeFile(
    join(
      SITE_DIR,
      ASCIINEMA_PLAYER_STYLESHEET_FILE,
    ),
    assets.stylesheet,
  ),
  writeFile(
    join(
      SITE_DIR,
      THIRD_PARTY_NOTICES_FILE,
    ),
    notices,
  ),
]);

console.error(`[player-page] wrote ${SITE_DIR}`,);
