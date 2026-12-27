/**
 Which rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read and the digest of those rows
 they hold.

 @module
 */

import { createHash, } from 'node:crypto';

import { toolRowsOf, } from './ci-push-checks-tool-lock-rows.ts';

/**
 The lock rows the Android app's two cached Rust tasks depend on: the Rust toolchain that compiles and lints, the
 cargo-ndk that cross-compiles both ABIs, the CMake the bundled libopus builds through, and the Android SDK row that
 installs the NDK.
 */
export const ANDROID_APP_RUST_TOOL_LOCK_ROWS: readonly string[] = [
  'rust',
  'cargo:cargo-ndk',
  'cmake',
  'android-sdk',
];

/**
 The rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read, as one text.

 @param lockText - the text of `chromapm.lock.json`

 @returns the rows as JSON text

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 androidAppRustToolRowsTextOf({ lockText }); // '[{"version":"nightly-2026-12-27"},...]'
 ```
 */
function androidAppRustToolRowsTextOf({ lockText, }: { readonly lockText: string; },): string {
  /**
   The rows read out of the lock.
   */
  const rows = toolRowsOf({
    text: lockText,
    names: ANDROID_APP_RUST_TOOL_LOCK_ROWS,
  },);
  if (rows === '') {
    throw new Error('chromapm.lock.json is no tool lock, so the Android app Rust cache key cannot name its rows',);
  }
  return rows;
}

/**
 The SHA-256 digest of those rows, which the two cache keys hold beside `hashFiles` of the other inputs.

 @param lockText - the text of `chromapm.lock.json`

 @returns the lowercase hexadecimal digest

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 androidAppRustToolRowsDigestOf({ lockText }).length; // 64
 ```
 */
export function androidAppRustToolRowsDigestOf({ lockText, }: { readonly lockText: string; },): string {
  return createHash('sha256',)
    .update(androidAppRustToolRowsTextOf({ lockText, },),)
    .digest('hex',);
}
