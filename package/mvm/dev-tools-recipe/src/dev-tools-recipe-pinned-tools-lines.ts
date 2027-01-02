/**
 The shell lines of the recipe's `pinned-tools` need: every tool
 `chromapm.lock.json` names for this machine, installed by the repository's own
 `chromapm` and linked into the system search path where no link stands yet.

 @module
 */

import { quotedWord, } from './dev-tools-recipe-tool-lines.ts';

//region Constants

/**
 Folder holding the pinned tools' home folders and toolchain store, readable
 by every account.
 */
const PINNED_TOOLS_ROOT = '/opt/mvm-dev-tools/pinned-tools';

/**
 Seconds cargo-binstall may spend resolving a crate's prebuilt archive. Its
 default of 15 s timed out for `cargo:uu_timeout` and
 `cargo:ssimulacra2_rs` on a rented Beam machine on 2027-01-02; 120 s installed
 both.
 */
const CARGO_BINSTALL_RESOLUTION_TIMEOUT_SECONDS = 120;

//endregion Constants

//region Script

/**
 Lines that install every locked tool with the repository's own `chromapm` and
 link each program into `/usr/local/bin` where that name has no link.

 The recipe script runs in the checked-out repository, which holds
 `package/monorepo-task/core-exec/src/chromapm.ts` and `chromapm.lock.json`;
 chromapm checks every archive against the lock's sha256 and compiles nothing.

 @returns shell lines

 @example
 ```ts
 pinnedToolsLinesOf();
 ```
 */
export function pinnedToolsLinesOf(): readonly string[] {
  /**
   Home folder of the pinned tools' store.
   */
  const home = PINNED_TOOLS_ROOT;
  /**
   Data home under which the toolchain store and the package managers live.
   */
  const dataHome = `${home}/.local/share`;
  /**
   Environment giving chromapm that shared home and data home.
   */
  const chromapmEnv = `HOME=${home} XDG_DATA_HOME=${dataHome}`;
  return [
    `echo ${quotedWord('mvm dev tools: installing the pinned tools',)}`,
    `mkdir --parents ${dataHome}`,
    // A tool the lock names that no download can install, here cargo:ssimulacra2_rs whose crate publishes no prebuilt archive, must not end the whole preparation.
    'pinned_tools_install_status=0',
    `${chromapmEnv} BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT=${String(CARGO_BINSTALL_RESOLUTION_TIMEOUT_SECONDS,)} node package/monorepo-task/core-exec/src/chromapm.ts install --frozen-lockfile || pinned_tools_install_status=$?`,
    "if test \"$pinned_tools_install_status\" -ne 0; then",
    "  echo 'mvm dev tools: some pinned tools did not install; chromapm list names each one' >&2",
    'fi',
    `chmod --recursive a+rX ${home}`,
    `pinned_tools_bin="$(${chromapmEnv} node package/monorepo-task/core-exec/src/chromapm.ts bin)"`,
    'case "$pinned_tools_bin" in /*) ;; *) pinned_tools_bin="$PWD/$pinned_tools_bin" ;; esac',
    'for tool in "$pinned_tools_bin"/*; do',
    '  if test -e "$tool" && test ! -e "/usr/local/bin/$(basename "$tool")"; then',
    '    link_tool "$tool" "/usr/local/bin/$(basename "$tool")"',
    '  fi',
    'done',
  ];
}

//endregion Script
