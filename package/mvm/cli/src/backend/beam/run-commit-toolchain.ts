/**
 The guest preparation `mvm --backend beam run-commit` embeds before the
 caller's command: the pinned toolchain, the C compiler a Rust build needs, and
 the workspace's dependency install, each kept under `/root` so the worktree's
 Beam template carries them to the next run.

 Every tool lives under `/root/.mvm/toolchain` or `/root/.cargo`, and the links
 under `/usr/local/bin` and the podman configuration under `/etc/containers`
 are checked each run because a fresh machine starts from the template's root
 filesystem. A task is named on such a machine as its Pants address,
 `pants --no-pantsd export-codegen //<package>:<task>`.

 @module
 */

import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import {
  androidSdkInstallLinesOf,
  quotedWord,
  RUN_COMMIT_MARKER_DIRECTORY,
  RUN_COMMIT_TOOLCHAIN_ROOT,
} from './run-commit-android-toolchain.ts';
import {
  RUSTUP_INIT_SHA256,
  RUSTUP_INIT_URL,
  type ToolchainPins,
} from './toolchain-pins.ts';

export { RUN_COMMIT_TOOLCHAIN_ROOT, } from './run-commit-android-toolchain.ts';

//region Constants

/**
 Folder holding the Node release.
 */
const NODE_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/node`;

/**
 Folder holding the pnpm binary.
 */
const PNPM_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/pnpm`;

/**
 Folder holding the mise release.
 */
const MISE_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/mise`;

/**
 Folder holding the static podman archive contents.
 */
const PODMAN_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/podman`;

/**
 Folder holding the repository linter.
 */
const LINTER_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/linter`;

/**
 Folder holding the Pants binary.
 */
const PANTS_PREFIX = `${RUN_COMMIT_TOOLCHAIN_ROOT}/pants`;

/**
 Path of the Pants binary inside the toolchain.
 */
const PANTS_BINARY = `${PANTS_PREFIX}/pants`;

/**
 Marker recording the Pants release installed.
 */
const PANTS_VERSION_MARKER = `${PANTS_PREFIX}/version`;

/**
 Folder holding the preparation markers in the worktree's Beam template.
 */
const MARKER_DIRECTORY = RUN_COMMIT_MARKER_DIRECTORY;

/**
 Marker recording which toolchain pins the template was prepared for.
 */
const TOOLCHAIN_MARKER = `${MARKER_DIRECTORY}/prepared-toolchain`;

/**
 Marker recording which workspace lock the template's dependencies were installed for.
 */
const WORKSPACE_MARKER = `${MARKER_DIRECTORY}/prepared-workspace`;

/**
 The podman archive folder inside the toolchain root.
 */
const PODMAN_ARCHIVE = `${PODMAN_PREFIX}/podman-linux-amd64`;

/**
 The `mise` release's `bin` folder.
 */
const MISE_BIN = `${MISE_PREFIX}/bin`;

//endregion Constants

//region Helpers

/**
 The lines that download one release, check its digest and unpack it.

 @param release - release whose URL and digest to check

 @param destination - folder to unpack into

 @param archivePath - temporary archive path on the machine

 @param stripComponents - leading archive folders to strip

 @returns the shell lines

 @example
 ```ts
 downloadLinesOf({ release: pins.node, destination: NODE_PREFIX, archivePath: '/root/node.tar.gz', stripComponents: 1 });
 ```
 */
function downloadLinesOf({
  archivePath,
  destination,
  release,
  stripComponents,
}: {
  readonly archivePath: string;
  readonly destination: string;
  readonly release: {
    readonly release: string;
    readonly sha256: string;
    readonly url: string;
  };
  readonly stripComponents: number;
},): readonly string[] {
  return [
    `  echo "mvm run-commit: installing ${release.release}"`,
    `  mkdir --parents ${destination}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${release.url}`,
    `  printf '%s  %s\\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  tar --extract --gzip --file ${archivePath} --directory ${destination} --strip-components=${String(stripComponents,)}`,
    `  rm --force ${archivePath}`,
  ];
}

/**
 The lines that install all pinned tools when the template's marker does not
 match the current pins.

 @param pins - releases and digests to install

 @param digest - digest of the lock and the releases pinned here

 @returns the shell lines

 @example
 ```ts
 toolchainInstallLinesOf({ digest: 'a'.repeat(32), pins });
 ```
 */
function toolchainInstallLinesOf({
  digest,
  pins,
}: {
  readonly digest: string;
  readonly pins: ToolchainPins;
},): readonly string[] {
  /**
   The pinned releases, unpacked from the one pins record.
   */
  const {
    linter,
    mise,
    nextest,
    node,
    pants,
    podman,
    pnpm,
    rust,
  } = pins;
  /**
   The Rust toolchain release word.
   */
  const rustRelease = rust.release;
  /**
   The nextest download address.
   */
  const nextestUrl = nextest.url;
  /**
   The podman download address.
   */
  const podmanUrl = podman.url;
  /**
   The podman download digest.
   */
  const podmanSha256 = podman.sha256;
  /**
   The Rust components the lock names.
   */
  const { components, } = rust;
  /**
   The Rust component flags, one per component the lock names.
   */
  const rustComponents = components.reduce(
    function componentFlag(
      flags: string,
      component: string,
    ): string {
      return `${flags} --component ${quotedWord(component,)}`;
    },
    '',
  );
  return [
    `toolchain_digest=${quotedWord(digest,)}`,
    `if test "$(cat ${TOOLCHAIN_MARKER} 2>/dev/null || true)" != "$toolchain_digest"; then`,
    `  mkdir --parents ${MARKER_DIRECTORY}`,
    `  if test ! -x ${NODE_PREFIX}/bin/node; then`,
    ...downloadLinesOf({
      archivePath: '/root/node.tar.gz',
      destination: NODE_PREFIX,
      release: node,
      stripComponents: 1,
    },),
    '  fi',
    `  if test ! -x ${PNPM_PREFIX}/pnpm; then`,
    ...downloadLinesOf({
      archivePath: '/root/pnpm.tar.gz',
      destination: PNPM_PREFIX,
      release: pnpm,
      stripComponents: 0,
    },),
    '  fi',
    `  chmod 0755 ${PNPM_PREFIX}/pnpm`,
    `  if test ! -x ${MISE_BIN}/mise; then`,
    ...downloadLinesOf({
      archivePath: '/root/mise.tar.gz',
      destination: MISE_PREFIX,
      release: mise,
      stripComponents: 1,
    },),
    '  fi',
    '  if test ! -x /root/.cargo/bin/rustup; then',
    '    echo "mvm run-commit: installing rustup"',
    `    curl --fail --location --retry 2 --max-time 600 --output /root/rustup-init ${RUSTUP_INIT_URL}`,
    String.raw`    printf '%s  %s\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,
    '    chmod 0755 /root/rustup-init',
    `    /root/rustup-init --yes --profile minimal --default-toolchain ${quotedWord(rustRelease,)}`,
    '    rm --force /root/rustup-init',
    '  fi',
    `  rustup toolchain install ${quotedWord(rustRelease,)} --profile minimal${rustComponents} --no-self-update`,
    `  rustup default ${quotedWord(rustRelease,)} > /dev/null`,
    '  if test ! -x /root/.cargo/bin/cargo-nextest; then',
    `    echo "mvm run-commit: installing cargo-nextest ${nextest.release}"`,
    `    curl --fail --location --retry 2 --max-time 600 --output /root/cargo-nextest.tar.gz ${nextestUrl}`,
    '    tar --extract --gzip --file /root/cargo-nextest.tar.gz --directory /root/.cargo/bin',
    '    rm --force /root/cargo-nextest.tar.gz',
    '  fi',
    `  if test ! -x ${LINTER_PREFIX}/monochromatic-lint; then`,
    ...downloadLinesOf({
      archivePath: '/root/monochromatic-lint.tar.gz',
      destination: LINTER_PREFIX,
      release: linter,
      stripComponents: 1,
    },),
    '  fi',
    `  chmod 0755 ${LINTER_PREFIX}/monochromatic-lint`,
    `  if test "$(cat ${PANTS_VERSION_MARKER} 2>/dev/null || true)" != ${quotedWord(pants.release,)} || ! test -x ${PANTS_BINARY}; then`,
    `    echo "mvm run-commit: installing pants ${pants.release}"`,
    `    mkdir --parents ${PANTS_PREFIX}`,
    `    curl --fail --location --retry 2 --max-time 600 --output ${PANTS_BINARY}.download ${pants.url}`,
    `    printf '%s  %s\\n' ${pants.sha256} ${PANTS_BINARY}.download | sha256sum --check --strict -`,
    `    mv --force ${PANTS_BINARY}.download ${PANTS_BINARY}`,
    `    chmod 0755 ${PANTS_BINARY}`,
    `    printf '%s\\n' ${quotedWord(pants.release,)} > ${PANTS_VERSION_MARKER}`,
    '  fi',
    `  if test ! -x ${PODMAN_ARCHIVE}/usr/local/bin/podman; then`,
    `    echo "mvm run-commit: installing static podman ${podman.release}"`,
    `    mkdir --parents ${PODMAN_PREFIX}`,
    `    curl --fail --location --retry 2 --max-time 600 --output /root/podman.tar.gz ${podmanUrl}`,
    String.raw`    printf '%s  %s\n' ${podmanSha256} /root/podman.tar.gz | sha256sum --check --strict -`,
    `    tar --extract --gzip --file /root/podman.tar.gz --directory ${PODMAN_PREFIX}`,
    '    rm --force /root/podman.tar.gz',
    '  fi',
    `  printf '%s\\n' "$toolchain_digest" > ${TOOLCHAIN_MARKER}`,
    'fi',
  ];
}

/**
 The lines that link the prepared tools where the machine's default search
 path and the command's own path find them, and copy podman's configuration
 onto the machine's fresh root filesystem.

 @returns the shell lines

 @example
 ```ts
 linkLinesOf();
 ```
 */
function linkLinesOf(): readonly string[] {
  return [
    'mkdir --parents /usr/local/bin /usr/local/lib/podman',
    'for binary in podman crun conmon netavark passt passt.avx2 pasta pasta.avx2 runc fuse-overlayfs fusermount3; do',
    `  if test -x ${PODMAN_ARCHIVE}/usr/local/bin/$binary; then ln --force --symbolic ${PODMAN_ARCHIVE}/usr/local/bin/$binary /usr/local/bin/$binary; fi`,
    'done',
    'for helper in conmon netavark aardvark-dns rootlessport catatonit; do',
    `  if test -x ${PODMAN_ARCHIVE}/usr/local/lib/podman/$helper; then ln --force --symbolic ${PODMAN_ARCHIVE}/usr/local/lib/podman/$helper /usr/local/lib/podman/$helper; fi`,
    'done',
    `ln --force --symbolic ${NODE_PREFIX}/bin/node /usr/local/bin/node`,
    `ln --force --symbolic ${NODE_PREFIX}/bin/npm /usr/local/bin/npm`,
    `ln --force --symbolic ${NODE_PREFIX}/bin/npx /usr/local/bin/npx`,
    `ln --force --symbolic ${PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,
    `ln --force --symbolic ${MISE_BIN}/mise /usr/local/bin/mise`,
    'ln --force --symbolic /root/.cargo/bin/cargo /usr/local/bin/cargo',
    'ln --force --symbolic /root/.cargo/bin/rustc /usr/local/bin/rustc',
    'ln --force --symbolic /root/.cargo/bin/cargo-nextest /usr/local/bin/cargo-nextest',
    `ln --force --symbolic ${LINTER_PREFIX}/monochromatic-lint /usr/local/bin/monochromatic-lint`,
    `ln --force --symbolic ${PANTS_BINARY} /usr/local/bin/pants`,
    'mkdir --parents /usr/share/containers /etc/containers',
    `if test ! -f /usr/share/containers/seccomp.json; then cp --force ${PODMAN_ARCHIVE}/etc/containers/seccomp.json /usr/share/containers/seccomp.json; fi`,
    `if test ! -f /etc/containers/policy.json; then cp --force ${PODMAN_ARCHIVE}/etc/containers/policy.json /etc/containers/policy.json; fi`,
    `if test ! -f /etc/containers/registries.conf; then cp --force ${PODMAN_ARCHIVE}/etc/containers/registries.conf /etc/containers/registries.conf; fi`,
    `if test ! -f /etc/containers/storage.conf; then cp --force ${PODMAN_ARCHIVE}/etc/containers/storage.conf /etc/containers/storage.conf; fi`,
    `if test ! -f /etc/containers/containers.conf; then cp --force ${PODMAN_ARCHIVE}/etc/containers/containers.conf /etc/containers/containers.conf; fi`,
  ];
}

/**
 The lines that install the workspace dependencies when the workspace lock
 differs from the one the template last installed.

 @returns the shell lines

 @example
 ```ts
 workspaceLinesOf();
 ```
 */
function workspaceLinesOf(): readonly string[] {
  return [
    'workspace_digest=$(sha256sum pnpm-lock.yaml | cut --delimiter=\' \' --fields=1)',
    `if test "$(cat ${WORKSPACE_MARKER} 2>/dev/null || true)" != "$workspace_digest" || ! test -d node_modules/.pnpm; then`,
    '  echo "mvm run-commit: installing workspace dependencies"',
    '  pnpm install --frozen-lockfile --os=linux --cpu=x64 --libc=glibc',
    `  printf '%s\\n' "$workspace_digest" > ${WORKSPACE_MARKER}`,
    'fi',
  ];
}

//endregion Helpers

//region Script

/**
 The environment and preparation lines embedded before a `run-commit` command.

 @param pins - releases and digests to install

 @param digest - digest of the lock and the releases pinned here

 @param needsAndroidSdk - whether the Android SDK and JDK must be installed

 @param needsCCompiler - whether the C compiler and headers must be installed

 @param needsWorkspace - whether the workspace dependencies must be installed

 @param androidDigest - digest of the Android SDK and JDK pins

 @returns the shell lines, in order

 @example
 ```ts
 runCommitPreparationScriptOf({ androidDigest: 'a'.repeat(32), digest, needsAndroidSdk: true, needsCCompiler: true, needsWorkspace: true, pins });
 ```
 */
export function runCommitPreparationScriptOf({
  androidDigest = '',
  digest,
  needsAndroidSdk = false,
  needsCCompiler,
  needsWorkspace,
  pins,
}: {
  readonly androidDigest?: string;
  readonly digest: string;
  readonly needsAndroidSdk?: boolean;
  readonly needsCCompiler: boolean;
  readonly needsWorkspace: boolean;
  readonly pins: ToolchainPins;
},): readonly string[] {
  /**
   The C compiler installation, present only for work that compiles C or Rust.
   */
  const compilerLines = needsCCompiler
    ? [
      'if ! command -v cc >/dev/null 2>&1 || ! command -v make >/dev/null 2>&1; then',
      '  export DEBIAN_FRONTEND=noninteractive',
      '  systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 || true',
      '  timeout 120 sh -c \'while fuser /var/lib/dpkg/lock-frontend >/dev/null 2>&1; do sleep 2; done\' || true',
      '  apt-get --option Acquire::Retries=2 update',
      '  apt-get --option Acquire::Retries=2 --yes --no-install-recommends --no-upgrade install gcc libc6-dev make',
      'fi',
    ]
    : [];
  return [
    'export HOME=/root',
    'export CARGO_HOME=/root/.cargo',
    'export RUSTUP_HOME=/root/.rustup',
    `export PATH=${NODE_PREFIX}/bin:${PNPM_PREFIX}:${MISE_BIN}:/root/.cargo/bin:/root/.local/bin:${LINTER_PREFIX}:${PODMAN_ARCHIVE}/usr/local/bin:${RUN_COMMIT_REPOSITORY_DIR}/node_modules/.bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    'export MISE_AUTO_INSTALL=false',
    'export MISE_TRUSTED_CONFIG_PATHS=/root/mvm-run-commit/repository',
    ...compilerLines,
    ...toolchainInstallLinesOf({
      digest,
      pins,
    },),
    ...linkLinesOf(),
    ...(needsAndroidSdk
      ? androidSdkInstallLinesOf({
        androidDigest,
        pins,
      },)
      : []),
    ...(needsWorkspace ? workspaceLinesOf() : []),
  ];
}

//endregion Script
