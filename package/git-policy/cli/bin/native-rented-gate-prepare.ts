/**
 What a rented machine needs for a whole gate that the four everyday actions' preparation leaves out, and why each piece is
 in it.

 `bin/native-rented-machine-prepare.ts` prepares a machine for `check`, `clippy` and the two test targets: it is a crate's
 build and its controls, so it installs `build-essential`, Git, `strace`, `lsof`, the Rust toolchain, `cargo-nextest`, a
 pnpm a control can start and a btrfs fixture filesystem. A gate is more than that crate:

 - **a container engine.** The gate's first step pulls an image and its second builds one, so the machine needs `podman`
   and everything it starts. Ubuntu 24.04's own release has no `--policy` on `pull`, which the gate's pull names, so the
   machine installs the static build this workstation runs instead.
 - **a Node.** The gate's checks are the workspace's tasks, run by `mise`, and each one is a Node program. The machine
   installs the release `chromapm.lock.json` names rather than the distribution's, which is what the checks were written
   against.
 - **a `mise`.** `native:ts-checks` starts each check through `mise run`, so the runner is what a gate needs in place of
   three copies of three tasks' lines. It is the release the lock names, pinned by its tarball's digest.
 - **a pnpm for the workspace, not only for a control.** The tree a gate unpacks holds no `node_modules`, and the checks
   need one: the script runs `pnpm install --frozen-lockfile` from the tree's own lockfile. The same release's tarball is
   what both uses take, and the lock names it.
 - **the repository linter.** Three of the package's TypeScript unit test files read the tree through `monochromatic-lint`,
   which they start by name, and this workstation resolves that name through the gitignored `.cache/toolchain-bin` a
   rented machine does not carry. The release the lock names is installed here, and both of the gate's scripts hand the
   checks a search path that holds it.

 What the four everyday actions never open is left out here too: `/dev/zfs` is opened by no step of a container gate, so
 the OpenZFS build and its development packages stay out of this script exactly as they are out of the shared one.

 Each piece asks whether it is already there and installs only what is missing, so a second call costs a few answers. The
 script runs as root, because it writes under `/usr/local` and `/usr/share`; the gate itself runs as the account.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type { RentedMachinePins, } from './native-rented-machine-pins.ts';
import {
  RENTED_MACHINE_ROOT,
  RENTED_LINTER_PREFIX,
  RENTED_MISE_PREFIX,
  RENTED_NODE_PREFIX,
  RENTED_PODMAN_RELEASE,
  RENTED_PODMAN_TARBALL_SHA256,
  RENTED_PODMAN_TARBALL_URL,
  RENTED_PNPM_PREFIX,
} from './native-rented-machine-prepare.ts';

/**
 The folder the archive's own `usr` tree is unpacked into before it is copied over `/usr`, which keeps the archive's
 `README.md` and its completion files off the machine's root.
 */
const PODMAN_ARCHIVE_ROOT = '/opt/podman-static';

/**
 The report a caller greps for: a piece that was already there, and one this call installed.
 */
export const GATE_PREPARATION_ALREADY_LINE = 'RENTED-MACHINE: the gate\'s own pieces are installed';

/**
 The `/usr/share` file the gate's containers copy their seccomp profile from, which the archive's own `etc` holds.
 */
const SECCOMP_PROFILE = '/usr/share/containers/seccomp.json';

/**
 One downloaded release: its address, the digest the download is checked against, and where its tarball is written.

 @param url - the address the release publishes

 @param sha256 - the digest the download must hash to

 @param path - the file the download is written to

 @returns the three words a checker names it by

 @example
 ```ts
 const release = { url: 'https://example/a.tar.gz', sha256: '00', path: '/root/a.tar.gz' };
 ```
 */
type DownloadedRelease = {
  readonly url: string;
  readonly sha256: string;
  readonly path: string;
};

/**
 The lines that download one release and check it against its digest, refusing a file that is not the one published, each
 indented so it stands inside an `if` block.

 @param release - the release's own three words

 @returns the lines that fetch it, indented one step

 @example
 ```ts
 indentedDownloadLinesOf({ release: { url, sha256, path: '/root/mise.tar.gz' } });
 ```
 */
function indentedDownloadLinesOf({ release, }: { readonly release: DownloadedRelease; },): readonly string[] {
  /**
   The download's own lines, before they are indented.
   */
  const lines = downloadLinesOf({ release, },);
  return lines.map(function indented(line: string,): string {
    return `  ${line}`;
  },);
}

/**
 The lines that download one release and check it against its digest, refusing a file that is not the one published.

 @param release - the release's own three words

 @returns the lines that fetch it

 @example
 ```ts
 downloadLinesOf({ release: { url, sha256, path: '/root/mise.tar.gz' } });
 ```
 */
function downloadLinesOf({ release, }: { readonly release: DownloadedRelease; },): readonly string[] {
  return [
    `curl --fail --location --retry 2 --max-time 600 --output ${release.path} ${release.url}`,
    `printf '%s  %s\\n' ${release.sha256} ${release.path} | sha256sum --check --strict -`,
  ];
}

/**
 The lines that install the container engine the gate's own image builds and containers run.

 The archive holds `usr/local/bin/podman` with `crun`, `conmon`, `netavark`, `passt` and `fuse-overlayfs`, its
 configuration under `usr/local/share` and `usr/local/lib`, and a seccomp profile under `etc/containers`, which is
 copied to the path the gate's containers copy theirs from.

 @returns the lines, one step each

 @example
 ```ts
 containerEngineLines(); // ['if test ! -x /usr/local/bin/podman; then', ...]
 ```
 */
function containerEngineLines(): readonly string[] {
  return [
    'if test ! -x /usr/local/bin/podman; then',
    `  echo "RENTED-MACHINE: installing the static podman ${RENTED_PODMAN_RELEASE}"`,
    `  mkdir --parents ${PODMAN_ARCHIVE_ROOT}`,
    ...indentedDownloadLinesOf({
      release: {
        url: RENTED_PODMAN_TARBALL_URL,
        sha256: RENTED_PODMAN_TARBALL_SHA256,
        path: '/root/podman-static.tar.gz',
      },
    },),
    `  tar --extract --gzip --file /root/podman-static.tar.gz --directory ${PODMAN_ARCHIVE_ROOT}`,
    `  cp --recursive --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/usr/. /usr/`,
    '  rm --force /root/podman-static.tar.gz',
    'fi',
    // Every file the archive's own `etc/containers` holds goes where this engine reads it: the seccomp profile the
    // gate's containers derive theirs from, and the `policy.json` a pull checks a registry's signature against. Measured
    // on 2026-12-01: without that policy file the first pull answered `config file not found: no policy.json file found`
    // and the gate stopped before its first stage.
    `if test ! -f ${SECCOMP_PROFILE}; then`,
    `  mkdir --parents /usr/share/containers`,
    `  cp --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/seccomp.json ${SECCOMP_PROFILE}`,
    'fi',
    'if test ! -f /etc/containers/policy.json; then',
    '  mkdir --parents /etc/containers',
    `  cp --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/policy.json /etc/containers/policy.json`,
    'fi',
    'if test ! -f /etc/containers/registries.conf; then',
    '  mkdir --parents /etc/containers',
    `  cp --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/registries.conf /etc/containers/registries.conf`,
    'fi',
    'if test ! -f /etc/containers/storage.conf; then',
    '  mkdir --parents /etc/containers',
    `  cp --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/storage.conf /etc/containers/storage.conf`,
    'fi',
    `if test ! -f /etc/containers/containers.conf; then`,
    '  mkdir --parents /etc/containers',
    `  cp --force ${PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/containers.conf /etc/containers/containers.conf`,
    'fi',
    'podman info --format "{{.Host.Security.Rootless}}" > /dev/null',
    'podman --version',
    'crun --version',
  ];
}

/**
 The lines that install the Node release this repository pins and put it on the search path.

 The release's tarball holds one folder, `node-v<release>-linux-x64`, which is unpacked with that folder stripped so
 `/opt/.../node/bin/node` is the program.

 @param pins - the releases this repository pins, of which the Node is read

 @returns the lines, one step each

 @example
 ```ts
 nodeLinesOf({ pins });
 ```
 */
function nodeLinesOf({ pins, }: { readonly pins: RentedMachinePins; },): readonly string[] {
  /**
   The Node release this repository pins.
   */
  const nodePins = pins.node;
  /**
   The download's own lines, indented for the block that asks whether the program is there.
   */
  const download = indentedDownloadLinesOf({
    release: {
      url: nodePins.tarballUrl,
      sha256: nodePins.tarballSha256,
      path: '/root/node.tar.gz',
    },
  },);
  return [
    `if test ! -x ${RENTED_NODE_PREFIX}/bin/node; then`,
    `  echo "RENTED-MACHINE: installing Node ${nodePins.release}"`,
    `  mkdir --parents ${RENTED_NODE_PREFIX}`,
    ...download,
    `  tar --extract --gzip --file /root/node.tar.gz --directory ${RENTED_NODE_PREFIX} --strip-components=1`,
    '  rm --force /root/node.tar.gz',
    'fi',
    `ln --force --symbolic ${RENTED_NODE_PREFIX}/bin/node /usr/local/bin/node`,
    `ln --force --symbolic ${RENTED_NODE_PREFIX}/bin/npm /usr/local/bin/npm`,
    `ln --force --symbolic ${RENTED_NODE_PREFIX}/bin/npx /usr/local/bin/npx`,
    'node --version',
  ];
}

/**
 The lines that install the `mise` a gate's checks are started by.

 @param pins - the releases this repository pins, of which mise is named in the report

 @returns the lines, one step each

 @example
 ```ts
 miseLinesOf({ pins });
 ```
 */
function miseLinesOf({ pins, }: { readonly pins: RentedMachinePins; },): readonly string[] {
  /**
   The `mise` release this repository pins.
   */
  const misePins = pins.mise;
  return [
    `if test ! -x ${RENTED_MISE_PREFIX}/bin/mise; then`,
    `  echo "RENTED-MACHINE: installing mise ${misePins.release}"`,
    `  mkdir --parents ${RENTED_MISE_PREFIX}`,
    ...indentedDownloadLinesOf({
      release: {
        url: misePins.tarballUrl,
        sha256: misePins.tarballSha256,
        path: '/root/mise.tar.gz',
      },
    },),
    `  tar --extract --gzip --file /root/mise.tar.gz --directory ${RENTED_MISE_PREFIX} --strip-components=1`,
    '  rm --force /root/mise.tar.gz',
    'fi',
    `ln --force --symbolic ${RENTED_MISE_PREFIX}/bin/mise /usr/local/bin/mise`,
    `ln --force --symbolic ${RENTED_MISE_PREFIX}/bin/mise /usr/bin/mise`,
    'mise --version',
  ];
}

/**
 The lines that put the workspace's own pnpm on the search path, from the release the lockfile names.

 A gate runs `pnpm install --frozen-lockfile` before its checks, so the pnpm is the release `chromapm.lock.json` pins and
 not one a distribution ships. The shared preparation installs the same release at the same path for one repair control,
 so a machine prepared for the four everyday actions finds it there and this call only asks whether it is.

 @param pins - the releases this repository pins, of which pnpm is named in the report

 @returns the lines, one step each

 @example
 ```ts
 workspacePnpmLinesOf({ pins });
 ```
 */
function workspacePnpmLinesOf({ pins, }: { readonly pins: RentedMachinePins; },): readonly string[] {
  /**
   The pnpm release this repository pins.
   */
  const pnpmPins = pins.pnpm;
  return [
    `if test ! -x ${RENTED_PNPM_PREFIX}/pnpm; then`,
    `  echo "RENTED-MACHINE: installing pnpm ${pnpmPins.release}"`,
    `  mkdir --parents ${RENTED_PNPM_PREFIX}`,
    ...indentedDownloadLinesOf({
      release: {
        url: pnpmPins.tarballUrl,
        sha256: pnpmPins.tarballSha256,
        path: '/root/pnpm.tar.gz',
      },
    },),
    `  tar --extract --gzip --file /root/pnpm.tar.gz --directory ${RENTED_PNPM_PREFIX}`,
    '  rm --force /root/pnpm.tar.gz',
    'fi',
    `chmod 0755 ${RENTED_PNPM_PREFIX}/pnpm`,
    `ln --force --symbolic ${RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,
    'pnpm --version --silent',
    `echo "RENTED-MACHINE: the gate's pnpm is ${pnpmPins.release}"`,
  ];
}

/**
 The lines that install the repository linter the checks start by name, and put it where that name resolves.

 Three of this package's TypeScript unit test files read the tree through the linter (`bin/the-crate-split-rounds-left-linter-reading.ts`), which they start by the name `monochromatic-lint`. This workstation resolves that name through the
 gitignored `.cache/toolchain-bin` its mise environment puts first on the search path, which a rented machine does not
 carry either, and the post-split checks run of 2026-12-10 answered each of those files with `spawn monochromatic-lint
 ENOENT`.

 The release, its archive and that archive's digest are the lock's own rows, so a machine never compiles a tool this
 repository publishes (`AGENTS.md` rule `CM7`). The archive holds one folder named for the release and the machine's
 triple, with the program and its README: measured on 2026-12-10, `tar --list --gzip` over the `linux-x64` archive answered
 `monochromatic-lint-<release>-x86_64-unknown-linux-gnu/`, its `README.md` and its `monochromatic-lint`, so `--strip-components=1`
 puts the program at the prefix's own root.

 `/usr/local/bin` is where this link stands because both of a gate's scripts hand their checks a search path that holds it,
 and because the preparation's other programs (`node`, `npm`, `npx`, `mise`, `pnpm`) stand there too.

 @param pins - the releases this repository pins, of which the linter is named in the report

 @returns the lines, one step each

 @example
 ```ts
 linterLinesOf({ pins });
 ```
 */
function linterLinesOf({ pins, }: { readonly pins: RentedMachinePins; },): readonly string[] {
  /**
   The linter release this repository pins.
   */
  const lintPins = pins.lint;
  return [
    `if test ! -x ${RENTED_LINTER_PREFIX}/monochromatic-lint; then`,
    `  echo "RENTED-MACHINE: installing the repository linter ${lintPins.release}"`,
    `  mkdir --parents ${RENTED_LINTER_PREFIX}`,
    ...indentedDownloadLinesOf({
      release: {
        url: lintPins.tarballUrl,
        sha256: lintPins.tarballSha256,
        path: '/root/monochromatic-lint.tar.gz',
      },
    },),
    `  tar --extract --gzip --file /root/monochromatic-lint.tar.gz --directory ${RENTED_LINTER_PREFIX} --strip-components=1`,
    '  rm --force /root/monochromatic-lint.tar.gz',
    'fi',
    `chmod 0755 ${RENTED_LINTER_PREFIX}/monochromatic-lint`,
    `ln --force --symbolic ${RENTED_LINTER_PREFIX}/monochromatic-lint /usr/local/bin/monochromatic-lint`,
    'monochromatic-lint --version',
  ];
}

/**
 The script a rented gate's machine runs once for what a gate needs beyond the four everyday actions.

 @param pins - the releases this repository pins, read from `chromapm.lock.json`

 @returns the script, one line per step

 @example
 ```ts
 const script = gatePreparationScriptOf({ pins: await rentedMachinePins() });
 ```
 */
export function gatePreparationScriptOf({ pins, }: { readonly pins: RentedMachinePins; },): string {
  return [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    `mkdir --parents ${RENTED_MACHINE_ROOT}`,
    ...containerEngineLines(),
    ...nodeLinesOf({ pins, },),
    ...workspacePnpmLinesOf({ pins, },),
    ...miseLinesOf({ pins, },),
    ...linterLinesOf({ pins, },),
    `echo ${JSON.stringify(GATE_PREPARATION_ALREADY_LINE,)}`,
    '',
  ].join('\n',);
}
