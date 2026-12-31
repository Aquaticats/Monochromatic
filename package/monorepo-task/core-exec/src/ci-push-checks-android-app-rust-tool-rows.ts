/**
 Which rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read and the digest of those rows
 they hold.

 @module
 */

import { toolLockRowsDigestOf, } from './ci-push-checks-tool-lock-rows-digest.ts';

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
  return toolLockRowsDigestOf({
    lockText,
    names: ANDROID_APP_RUST_TOOL_LOCK_ROWS,
    keyOwner: 'Android app Rust',
  },);
}
