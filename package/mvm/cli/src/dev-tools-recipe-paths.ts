/**
 Absolute paths the dev-tools recipe writes inside an image and the guest
 script path its bakes write it to.

 @module
 */

import type { DevToolsArchitecture, } from './dev-tools-recipe-systems.ts';

//region Root and marker

/**
 Placeholder the recipe script carries before its digest is written in.
 */
export const DEV_TOOLS_DIGEST_PLACEHOLDER = '__MVM_DEV_TOOLS_DIGEST__';

/**
 Folder every account of the guest can read the recipe's tools from.
 */
export const DEV_TOOLS_ROOT: string = '/opt/mvm-dev-tools';

/**
 Marker file naming the image's digest and every release it holds.
 */
export const DEV_TOOLS_MANIFEST_PATH: string = `${DEV_TOOLS_ROOT}/manifest`;

/**
 Path the recipe script is written to inside a guest before it runs.
 */
export const DEV_TOOLS_GUEST_SCRIPT_PATH = '/root/mvm-dev-tools-recipe.sh';

/**
 Path the machine-traces removal script is written to inside a bake's guest.
 */
export const DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH =
  '/root/mvm-machine-traces-removal.sh';

/**
 Temporary archive path the recipe downloads into and removes after each step.
 */
export const DEV_TOOLS_DOWNLOAD_PATH = '/root/mvm-dev-tools-download';

/**
 Download path of the rustup installer, whose file name rustup reads as its
 proxy name so it must stay `rustup-init`.
 */
export const DEV_TOOLS_RUSTUP_INIT_PATH = '/root/rustup-init';

//endregion Root and marker

//region Tool folders

/**
 Folder holding the Node release.
 */
export const DEV_TOOLS_NODE_DIR: string = `${DEV_TOOLS_ROOT}/node`;

/**
 Folder holding the pnpm binary.
 */
export const DEV_TOOLS_PNPM_DIR: string = `${DEV_TOOLS_ROOT}/pnpm`;

/**
 Folder holding the Pants binary.
 */
export const DEV_TOOLS_PANTS_DIR: string = `${DEV_TOOLS_ROOT}/pants`;

/**
 Folder holding the repository linter.
 */
export const DEV_TOOLS_LINTER_DIR: string = `${DEV_TOOLS_ROOT}/linter`;

/**
 Folder holding the static podman archive contents.
 */
export const DEV_TOOLS_PODMAN_DIR: string = `${DEV_TOOLS_ROOT}/podman`;

/**
 Folder inside the static podman archive, for the x64 architecture.
 */
export const DEV_TOOLS_PODMAN_ARCHIVE: string = `${DEV_TOOLS_PODMAN_DIR}/podman-linux-amd64`;

/**
 Folder inside the static podman archive, named for one architecture.

 @param architecture - target architecture

 @returns path inside the installed podman folder

 @example
 ```ts
devToolsPodmanArchiveOf('arm64'); // '/opt/mvm-dev-tools/podman/podman-linux-arm64'
```
 */
export function devToolsPodmanArchiveOf(architecture: DevToolsArchitecture,): string {
  return (architecture === 'arm64')
    ? `${DEV_TOOLS_PODMAN_DIR}/podman-linux-arm64`
    : DEV_TOOLS_PODMAN_ARCHIVE;
}

/**
 Prefix Git is built and installed into.
 */
export const DEV_TOOLS_GIT_PREFIX: string = `${DEV_TOOLS_ROOT}/git`;

/**
 Prefix git-lfs is installed into.
 */
export const DEV_TOOLS_GIT_LFS_PREFIX: string = `${DEV_TOOLS_ROOT}/git-lfs`;

/**
 Folder holding the PowerShell 7 archive contents.
 */
export const DEV_TOOLS_PWSH_DIR: string = `${DEV_TOOLS_ROOT}/pwsh`;

/**
 Folder holding the age archive contents, with `age` and `age-keygen`.
 */
export const DEV_TOOLS_AGE_DIR: string = `${DEV_TOOLS_ROOT}/age`;

/**
 Folder holding the file-enforcer archive contents.
 */
export const DEV_TOOLS_FILE_ENFORCER_DIR: string = `${DEV_TOOLS_ROOT}/file-enforcer`;

/**
 Folder holding the slint-viewer release installed through cargo-binstall.
 */
export const DEV_TOOLS_SLINT_VIEWER_DIR: string = `${DEV_TOOLS_ROOT}/slint-viewer`;

/**
 Folder holding the dylint-link release installed through cargo-binstall.
 */
export const DEV_TOOLS_DYLINT_LINK_DIR: string = `${DEV_TOOLS_ROOT}/dylint-link`;

/**
 Folder holding the ripgrep archive contents, with the `rg` program.
 */
export const DEV_TOOLS_RIPGREP_DIR: string = `${DEV_TOOLS_ROOT}/ripgrep`;

/**
 Folder holding the single `sops` program, which the lock names as no archive.
 */
export const DEV_TOOLS_SOPS_DIR: string = `${DEV_TOOLS_ROOT}/sops`;

/**
 Temporary folder holding the cargo-binstall archive and cache while
 slint-viewer is installed.
 */
export const DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR: string = '/root/mvm-dev-tools-cargo-binstall';

/**
 Prefix OpenSSH is built and installed into.
 */
export const DEV_TOOLS_OPENSSH_PREFIX: string = `${DEV_TOOLS_ROOT}/openssh`;

/**
 Shared rustup home holding the Rust toolchain.
 */
export const DEV_TOOLS_RUSTUP_HOME: string = `${DEV_TOOLS_ROOT}/rustup`;

/**
 Folder holding rustup's own shims, not any account's Cargo folder.
 */
export const DEV_TOOLS_RUSTUP_CARGO_HOME: string = `${DEV_TOOLS_ROOT}/rustup-cargo`;

/**
 Folder holding the `cargo-nextest` binary.
 */
export const DEV_TOOLS_NEXTEST_DIR: string = `${DEV_TOOLS_ROOT}/cargo-nextest`;

/**
 Folder holding the released Git policy CLI program.
 */
export const DEV_TOOLS_GIT_POLICY_CLI_DIR: string = `${DEV_TOOLS_ROOT}/git-policy-cli`;

/**
 Folder holding the `git` link to the released Git policy CLI, apart from the
 base search path so the checkout and mvm's own steps keep plain Git.
 */
export const DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR: string = `${DEV_TOOLS_ROOT}/git-policy-cli-bin`;

/**
 Folder holding the locked `cargo-shadow` release archive's program.
 */
export const DEV_TOOLS_CARGO_SHADOW_DIR: string = `${DEV_TOOLS_ROOT}/cargo-shadow`;

/**
 Path of the `cargo-shadow` program inside its folder.
 */
export const DEV_TOOLS_CARGO_SHADOW_BINARY: string = `${DEV_TOOLS_CARGO_SHADOW_DIR}/cargo-shadow`;

/**
 Folder holding the `cargo` link that starts `cargo-shadow` as the shadow of
 cargo, placed before the toolchain on `PATH`.
 */
export const DEV_TOOLS_CARGO_SHADOW_BIN_DIR: string = `${DEV_TOOLS_ROOT}/cargo-shadow-bin`;

/**
 Folder holding the recipe's own wrapper scripts.
 */
export const DEV_TOOLS_BIN_DIR: string = `${DEV_TOOLS_ROOT}/bin`;

//endregion Tool folders
