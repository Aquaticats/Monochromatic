/**
 The shell lines of the recipe's `pinned-tools` need: every tool
 `chromapm.lock.json` names for this machine, installed by the repository's own
 `chromapm` and linked into the system search path where no link stands yet.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { DEV_TOOLS_NODE_DIR, } from './dev-tools-recipe-paths.ts';
import type { DevToolsArchitecture, } from './dev-tools-recipe-systems.ts';
import {
  downloadInLock,
  LOCK_ARTIFACT_OF,
  TOOLCHAIN_LOCK_FILE_NAME,
  walkOf,
} from './toolchain-lock-read.ts';

//region Constants

/**
 Folder holding the pinned tools' home folders and toolchain store, readable
 by every account.
 */
const PINNED_TOOLS_ROOT = '/opt/mvm-dev-tools/pinned-tools';

/**
 Seconds cargo-binstall may spend resolving a crate's prebuilt archive for one
 target and one way: cargo-binstall's own default. At 120 s `cargo:uu_timeout`
 waited that long per way and target, 362 s of a rented Google machine's install
 on 2027-01-02; at 15 s the row installed, 67 s in cargo-binstall's own way
 order.
 */
const CARGO_BINSTALL_RESOLUTION_TIMEOUT_SECONDS = 15;

/**
 Ways cargo-binstall tries, in order: QuickInstall first, where its default
 order puts crate metadata first. `cargo:uu_timeout` installed in 2 s with
 QuickInstall first and 67 s without, on the same rented Google machine.
 */
const CARGO_BINSTALL_STRATEGIES = 'quick-install,crate-meta-data,compile';

/**
 Marker saying the artifact URL names a single program rather than an archive.
 */
const NOT_AN_ARCHIVE: unique symbol = Symbol('the URL names a single program, not an archive',);

//endregion Constants

//region Shapes

/**
 One `bin-sourced` row of `chromapm.lock.json`: whose archive the recipe
 installs itself, because chromapm's route asks the GitHub API and a rented
 machine's shared address is rate limited.
 */
export type PinnedToolsBinSourcedTool = {
  readonly program: string;
  readonly release: string;
  readonly sha256: string;
  readonly url: string;
};

/**
 Archive kind one artifact URL names, or {@link NOT_AN_ARCHIVE}.
 */
type ArchiveKind = 'tar.gz' | 'tar.xz' | 'zip' | typeof NOT_AN_ARCHIVE;

//endregion Shapes

//region Reading

/**
 Whether a parsed JSON value is a record.

 @param value - parsed value

 @returns whether it is an object and not an array
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The aliases of one lock row's options.

 @param options - options object of the lock row

 @returns the alias map, empty when the row declares none

 @example
 ```ts
 aliasesOf({ binAliases: { bunx: 'bun' } }); // { bunx: 'bun' }
 ```
 */
function aliasesOf(options: unknown,): Record<string, unknown> {
  if (!isRecord(options,))
    return {};
  if (!isRecord(options.binAliases,))
    return {};
  return options.binAliases;
}

/**
 Archive kind one artifact URL names, or nothing for a single program.

 @param url - artifact URL of the lock row

 @returns the archive kind, or {@link NOT_AN_ARCHIVE}

 @example
 ```ts
 archiveKindOf('https://example.invalid/bun.zip'); // 'zip'
 ```
 */
function archiveKindOf(url: string,): ArchiveKind {
  if (url.endsWith('.zip',))
    return 'zip';
  if (url.endsWith('.tar.gz',)
    || url.endsWith('.tgz',))
    return 'tar.gz';
  if (url.endsWith('.tar.xz',))
    return 'tar.xz';
  return NOT_AN_ARCHIVE;
}

/**
 Reads every `bin-sourced` tool row of the lock for one architecture.

 @param architecture - architecture whose archive the row names

 @param lockText - lock text to read instead of the folder's own file

 @param root - folder holding `chromapm.lock.json`

 @returns one row per `bin-sourced` tool

 @throws Error when the lock cannot be read or a row lacks its artifact

 @example
 ```ts
 await pinnedToolsBinSourcedToolsOf({ root: '/work' });
 ```
 */
export async function pinnedToolsBinSourcedToolsOf({
  architecture = 'x64',
  lockText,
  root,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly lockText?: string;
  readonly root: string;
},): Promise<readonly PinnedToolsBinSourcedTool[]> {
  /**
   Parsed lock.
   */
  const lock: unknown = JSON.parse(
    lockText
      ?? await readFile(
        join(
          root,
          TOOLCHAIN_LOCK_FILE_NAME,
        ),
        'utf8',
      ),
  );
  /**
   Artifact row the lock's downloads name.
   */
  const artifact = LOCK_ARTIFACT_OF[architecture];
  /**
   Every tool row of the lock.
   */
  const tools = walkOf({
    names: ['tools',],
    value: lock,
    what: 'the lock tools',
  },);
  if (!isRecord(tools,))
    throw new Error('the lock tools are not an object',);
  /**
   Rows collected so far.
   */
  const rows: PinnedToolsBinSourcedTool[] = [];
  for (const [id, row,] of Object.entries(tools,)) {
    if ((!isRecord(row,))
      || (!Array.isArray(row.bins,))
      || (row.route !== 'bin-sourced'))
      continue;
    /**
     The row's declared program names.
     */
    const bins = row.bins as readonly unknown[];
    /**
     Aliases of the row, which name another program of the row.
     */
    const aliases = aliasesOf(row.options,);
    /**
     First program that is not an alias.
     */
    const program = bins
      .find(function notAlias(name: unknown,): boolean {
        return ((typeof name) === 'string')
          && (!Object.hasOwn(
            aliases,
            name,
          ));
      },);
    if ((typeof program) !== 'string')
      continue;
    /**
     Release, address and digest of the row's artifact.
     */
    const {
      release,
      sha256,
      url,
    } = downloadInLock({
      artifact,
      lock,
      row: id,
    },);
    rows.push({
      program,
      release,
      sha256,
      url,
    },);
  }
  return rows;
}

//endregion Reading

//region Script

/**
 Lines that install every locked tool with the repository's own `chromapm` and
 link each program into `/usr/local/bin` where that name has no link.

 The recipe script runs in the checked-out repository, which holds
 `package/monorepo-task/core-exec/src/chromapm.ts` and `chromapm.lock.json`;
 chromapm checks every archive against the lock's sha256 and builds a
 third-party crate that publishes no prebuilt archive, here
 `cargo:ssimulacra2_rs`, whose plan row asks for that build.
 Bin-sourced rows are installed here from the lock's own archive, because
 chromapm's route asks the GitHub API and a rented machine's shared address is
 rate limited.

 @param binSourcedTools - bin-sourced lock rows the recipe installs from their own archives

 @returns shell lines

 @example
 ```ts
 pinnedToolsLinesOf([]);
 ```
 */
export function pinnedToolsLinesOf(binSourcedTools: readonly PinnedToolsBinSourcedTool[]): readonly string[] {
  /**
   Home folder of the pinned tools' store.
   */
  const home = PINNED_TOOLS_ROOT;
  /**
   Data home under which the toolchain store and the package managers live.
   */
  const dataHome = `${home}/.local/share`;
  /**
   Root of chromapm's toolchain store for this data home.
   */
  const toolchainRoot = `${dataHome}/monochromatic-dev/toolchain`;
  /**
   Folder holding chromapm's bin-sourced programs.
   */
  const binDir = `${toolchainRoot}/bin`;
  /**
   The Node binary the base recipe links at `/usr/bin/node` on Ubuntu; a
   symlink outside `/usr` is refused as no system program, and a copy here
   stays root-owned after the normal-user setup chowns `/opt/mvm-dev-tools`.
   */
  const nodeBinary = `${DEV_TOOLS_NODE_DIR}/bin/node`;
  /**
   Temporary archive and unpacking folder for one bin-sourced tool.
   */
  const archivePath = `${dataHome}/bin-download`;
  /**
   Folder one archive is unpacked into.
   */
  const stageDir = `${dataHome}/bin-stage`;
  /**
   Record chromapm reads to see the bin-sourced tools as installed.
   */
  const binConfig = {
    default_path: binDir,
    bins: Object.fromEntries(binSourcedTools.map(function entryOf(tool: PinnedToolsBinSourcedTool,) {
      return [
        `${binDir}/${tool.program}`,
        {
          path: `${binDir}/${tool.program}`,
          remote_name: tool.program,
          url: tool.url,
          version: tool.release,
        },
      ] as const;
    },),),
  };
  /**
   Environment giving chromapm that shared home and data home and removing
   the sudo caller identity Google Cloud's root command carries: chromapm
   reads `SUDO_UID` and `SUDO_GID` to drop root to that caller, and pnpm
   refuses a global install as root while `SUDO_USER` names another user.
   */
  const chromapmEnv = `env --unset=SUDO_UID --unset=SUDO_GID --unset=SUDO_USER HOME=${home} XDG_DATA_HOME=${dataHome}`;
  /**
   Lines installing each bin-sourced tool from the lock's own archive.
   */
  const installLines: string[] = [];
  for (const tool of binSourcedTools) {
    /**
     Archive kind the URL names, or {@link NOT_AN_ARCHIVE} for a single program.
     */
    const archiveKind = archiveKindOf(tool.url,);
    installLines.push(
      `curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${tool.url}`,
      String.raw`printf '%s  %s\n' ${tool.sha256} ${archivePath} | sha256sum --check --strict -`,
    );
    if (archiveKind === NOT_AN_ARCHIVE) {
      installLines.push(
        `install --mode=0755 ${archivePath} ${binDir}/${tool.program}`,
        `rm --force ${archivePath}`,
      );
    }
    else {
      /**
       Command that unpacks the archive into the staging folder.
       */
      const extract = (archiveKind === 'zip')
        ? `unzip -q -o ${archivePath} -d ${stageDir}`
        : `tar --extract --${(archiveKind === 'tar.gz') ? 'gzip' : 'xz'} --file ${archivePath} --directory ${stageDir}`;
      installLines.push(
        `rm --recursive --force ${stageDir}`,
        `mkdir --parents ${stageDir}`,
        extract,
        `pinned_tools_program="$(find ${stageDir} -type f -name ${shellQuote(tool.program,)} | head --lines=1)"`,
        `install --mode=0755 "$pinned_tools_program" ${binDir}/${tool.program}`,
        `rm --force ${archivePath}`,
        `rm --recursive --force ${stageDir}`,
      );
    }
  }
  return [
    `echo ${shellQuote('mvm dev tools: installing the pinned tools',)}`,
    `mkdir --parents ${dataHome} ${binDir}`,
    `if test -L /usr/bin/node && test "$(readlink /usr/bin/node)" = ${nodeBinary}; then cp --remove-destination --force ${nodeBinary} /usr/bin/node; fi`,
    ...installLines,
    `printf '%s\\n' ${shellQuote(JSON.stringify(binConfig,),)} > ${toolchainRoot}/bin.config.json`,
    'pinned_tools_status=0',
    `${chromapmEnv} BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT=${String(CARGO_BINSTALL_RESOLUTION_TIMEOUT_SECONDS,)} BINSTALL_STRATEGIES=${CARGO_BINSTALL_STRATEGIES} node package/monorepo-task/core-exec/src/chromapm.ts install --frozen-lockfile --compile-on-this-computer || pinned_tools_status=$?`,
    `${chromapmEnv} node package/monorepo-task/core-exec/src/chromapm.ts list || pinned_tools_status=$?`,
    "if test \"$pinned_tools_status\" -ne 0; then",
    "  echo 'mvm dev tools: some pinned tools are missing; the lines above name each tool and its reason' >&2",
    '  exit 1',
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
