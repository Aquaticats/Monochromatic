/**
 Which rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read and the digest of those rows
 they hold.

 @module
 */

import { createHash, } from 'node:crypto';

import { toolLockRowsDigestOf, } from './ci-push-checks-tool-lock-rows-digest.ts';

/**
 The lock rows the Android app's two cached Rust tasks depend on: the Rust toolchain that compiles and lints, the
 cargo-ndk that cross-compiles both ABIs and the Android SDK row. The NDK has no row, so its version is given beside them.
 */
export const ANDROID_APP_RUST_TOOL_LOCK_ROWS: readonly string[] = [
  'rust',
  'cargo:cargo-ndk',
  'android-sdk',
];

/**
 The SHA-256 digest of those rows and the NDK, which the two cache keys hold beside `hashFiles` of the other inputs. A
 library linked with one NDK is therefore never restored on a machine that carries another.

 @param lockText - the text of `chromapm.lock.json`

 @param ndk - the version of the NDK this job builds with, empty when it has none

 @returns the lowercase hexadecimal digest

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 androidAppRustToolRowsDigestOf({ lockText, ndk: '30.0.16248370' }).length; // 64
 ```
 */
export function androidAppRustToolRowsDigestOf({
  lockText,
  ndk,
}: {
  readonly lockText: string;
  readonly ndk: string;
},): string {
  return createHash('sha256',)
    .update(toolLockRowsDigestOf({
      lockText,
      names: ANDROID_APP_RUST_TOOL_LOCK_ROWS,
      keyOwner: 'Android app Rust',
    },),)
    .update(` ndk ${ndk}`,)
    .digest('hex',);
}
