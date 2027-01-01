/**
 Built testing seam for the Rust toolchain file.

 This sub-entry exists so its control test drives bundled code, and every re-exported declaration is internal and carries
 no compatibility promise. It is a second seam because the first one is already at the file's line limit.

 @module
 */

export {
  componentThePlanDoesNotInstall,
  RUST_TOOLCHAIN_FILE_PATH,
  rustComponentsFromLock,
  rustToolchainChannelFromLock,
  rustToolchainFileDrift,
  rustToolchainFileText,
} from './rust-toolchain-file.ts';
