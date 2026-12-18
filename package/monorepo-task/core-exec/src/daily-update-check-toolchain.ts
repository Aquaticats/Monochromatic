/**
 The environment a daily update check gets from the repository toolchain lock, and the inherited Cargo settings its
 child must not keep.

 @module
 */

import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';

/**
 The variable rustup and cargo-shadow read for the compiler and the toolchain-keyed build folder.
 */
export const CHECK_TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN';

/**
 Variables that pin Cargo to one build folder. A value inherited from the parent points every check at the folder the
 parent's toolchain filled, and cargo-shadow keys a folder by the toolchain only when none of them is set.
 */
export const INHERITED_BUILD_FOLDER_VARIABLES: readonly string[] = [
  'CARGO_BUILD_BUILD_DIR',
  'CARGO_TARGET_DIR',
  'CARGO_BUILD_TARGET_DIR',
];

/**
 The environment overlay a check pass adds for the Rust toolchain `chromapm.lock.json` names.

 @param lockText - the whole text of `chromapm.lock.json`, empty when the file is absent

 @param log - writes one journal line when a lock that names a Rust row cannot be read

 @returns `RUSTUP_TOOLCHAIN` naming the locked toolchain, or an empty overlay when the lock names no usable Rust row

 @example
 ```ts
 checkToolchainOverlay({ lockText: '{"tools":{"rust":{"version":"nightly-2026-12-18"}}}', log: () => undefined, });
 // { RUSTUP_TOOLCHAIN: 'nightly-2026-12-18' }
 ```
 */
export function checkToolchainOverlay({
  lockText,
  log,
}: {
  readonly lockText: string;
  readonly log: (line: string,) => void;
},): Readonly<Record<string, string>> {
  // A lock that names no Rust row, or is not there, leaves the toolchain to the check's own mise environment.
  if (!lockText.includes('"rust"',))
    return {};
  try {
    return {
      [CHECK_TOOLCHAIN_VARIABLE]: rustToolchainChannelFromLock(lockText,),
    };
  }
  catch (error) {
    log(`the check toolchain is left to mise because the lock's Rust row is not usable: ${String(error,)}`,);
    return {};
  }
}

/**
 Builds the environment of one check child: no build-folder override inherited from the parent, then the pass's own
 overlay.

 @param inherited - the parent process's environment

 @param overlay - the variables the pass sets for the check

 @returns the child environment

 @example
 ```ts
 checkChildEnvironment({
   inherited: { CARGO_BUILD_BUILD_DIR: '/old', PATH: '/bin', },
   overlay: { RUSTUP_TOOLCHAIN: 'nightly-2026-12-18', },
 });
 // { PATH: '/bin', RUSTUP_TOOLCHAIN: 'nightly-2026-12-18' }
 ```
 */
export function checkChildEnvironment({
  inherited,
  overlay,
}: {
  readonly inherited: NodeJS.ProcessEnv;
  readonly overlay: Readonly<Record<string, string>>;
},): Record<string, string> {
  /**
   The inherited variables worth passing on.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(inherited,)) {
    if (((typeof value) !== 'string') || INHERITED_BUILD_FOLDER_VARIABLES.includes(name,))
      continue;
    environment[name] = value;
  }
  return {
    ...environment,
    ...overlay,
  };
}
