/**
 The stand-in programs the Ubuntu guest preparation check puts first on `PATH` and runs the recipe's shell lines with.

 Each writes its call to the scenario's `calls.log`; `mount` stands for mounting a tmpfs and makes its target writable,
 and `make install` creates the two module files the BTF lines encode.

 They are executable files and not shell functions, because the recipe runs in `sh`, which is dash in the Ubuntu guest
 and on a GitHub runner, and dash refuses a function name with a hyphen (`apt-get`, `apt-cache`, `dpkg-query`) with
 `Bad function name`.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  folders,
  KERNEL_RELEASE,
  KERNEL_TARBALL_BYTES,
  KERNEL_TARBALL_SHA256,
  OPENZFS_TARBALL_BYTES,
  type Scenario,
  type ScenarioTrees,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

//region The stand-ins

/**
 The bodies of the stand-in programs the two phases start, by program name.

 Each writes its call to {@link ScenarioTrees.calls}; `mount` stands for mounting a tmpfs, so it empties the module
 directory it covers and makes it writable, and `make install` creates the two module files the BTF lines encode.

 @param trees - the paths the stand-ins read and write

 @param scenario - what the stand-ins answer and do

 @returns the shell lines of each stand-in program

 @example
 ```ts
 const standIns = standInScripts({ trees, scenario });
 ```
 */
function standInScripts({
  trees,
  scenario,
}: {
  readonly trees: ScenarioTrees;
  readonly scenario: Scenario;
},): Readonly<Record<string, string>> {
  /**
   The digest line the stand-in `curl` writes, which omits the release when the scenario asks for that.
   */
  const sumsLine = scenario.kernelDigestLine
    ? `${KERNEL_TARBALL_SHA256}  linux-${KERNEL_RELEASE}.tar.xz`
    : `0000000000000000000000000000000000000000000000000000000000000000  linux-6.17.0.tar.xz`;
  /**
   Whether the stand-in `dpkg-query` reports the build packages installed.
   */
  const dpkgInstalled = scenario.dpkgInstalled === true;
  /**
   The package names the stand-in `dpkg-query` reports missing, as one space-separated list.
   */
  const dpkgMissing = (scenario.dpkgMissing ?? []).join(' ',);
  /**
   The `dpkg-query` status line format for the headers package in this scenario.
   */
  const headersState = scenario.dpkgHeadersInstalled === true ? 'ii  %s installed' : 'un  %s not installed';
  return {
    'dpkg-query': `printf 'dpkg-query %s\\n' "$*" >> '${trees.calls}'; case "$2" in linux-headers-*) printf '${headersState}\\n' "$2" ;; *) if test '${dpkgInstalled ? 'yes' : 'no'}' = yes; then case " ${dpkgMissing} " in *" $2 "*) printf 'un  %s not installed\\n' "$2" ;; *) printf 'ii  %s installed\\n' "$2" ;; esac; else printf 'un  %s not installed\\n' "$2"; fi ;; esac; exit 0`,
    ...(scenario.acceptAnyChecksum === true
      ? { sha256sum: `printf 'sha256sum %s\\n' "$*" >> '${trees.calls}'; cat > /dev/null; exit 0`, }
      : {}),
    uname: `printf '%s\\n' '${KERNEL_RELEASE}'`,
    nproc: `printf '4\\n'`,
    systemctl: `printf 'systemctl %s\\n' "$*" >> '${trees.calls}'; exit 0`,
    timeout: `printf 'timeout %s\\n' "$*" >> '${trees.calls}'; exit 0`,
    'apt-cache': `printf 'apt-cache %s\\n' "$*" >> '${trees.calls}'; ${scenario.headersAvailable ? String.raw`printf 'Package: linux-headers-6.18.64\n'; exit 0` : 'exit 100'}`,
    'apt-get': `printf 'apt-get %s\\n' "$*" >> '${trees.calls}'; case "$*" in *linux-headers-*) if test '${scenario.headersAvailable ? 'yes' : 'no'}' = yes; then mkdir --parents '${trees.modules}/${KERNEL_RELEASE}/build'; exit 0; fi; exit 100 ;; esac; exit 0`,
    curl: `printf 'curl %s\\n' "$*" >> '${trees.calls}'; out=; prev=; for a in "$@"; do if test "$prev" = --output; then out=$a; fi; prev=$a; done; case "$*" in *rustup-init*) printf '%s\\n' '#!/bin/sh' 'mkdir --parents ${trees.root}/.cargo/bin' 'printf "#!/bin/sh\\nexit 0\\n" > ${trees.root}/.cargo/bin/cargo' 'chmod +x ${trees.root}/.cargo/bin/cargo' > "$out" ;; *cargo-nextest*) printf 'nextest-archive' > "$out" ;; *linux-zfs.tar.xz*) printf '%s' '${scenario.writesKernelTarball ? KERNEL_TARBALL_BYTES : 'other-kernel-bytes'}' > "$out" ;; *sha256sums.asc*) printf '%s\\n' '${sumsLine}' > "$out" ;; *zfs-2.4.4.tar.gz*) printf '%s' '${OPENZFS_TARBALL_BYTES}' > "$out" ;; esac; exit 0`,
    tar: `file=; dir=; prev=; for a in "$@"; do if test "$prev" = --file; then file=$a; fi; if test "$prev" = --directory; then dir=$a; fi; prev=$a; done; printf 'tar %s\\n' "$*" >> '${trees.calls}'; case "$file" in *cargo-nextest*) printf '%s\\n' '#!/bin/sh' 'exit 0' ;; *zfs-2.4.4*) mkdir --parents "$dir/zfs-2.4.4"; cp --archive '${trees.openZfsTemplate}/.' "$dir/zfs-2.4.4/" ;; *linux-zfs.tar.xz*) cp --archive '${trees.kernelTemplate}/.' "$dir/" ;; esac`,
    zcat: `cat "$1"`,
    make: `printf 'make cwd=%s %s\\n' "$PWD" "$*" >> '${trees.calls}'; case "$*" in *install*) if test "$PWD" = '${trees.openZfsSource}'; then mkdir --parents '${trees.modules}/${KERNEL_RELEASE}/extra'; printf 'FAKE-SPL-KO\\n' > '${trees.modules}/${KERNEL_RELEASE}/extra/spl.ko'; printf 'FAKE-ZFS-KO\\n' > '${trees.modules}/${KERNEL_RELEASE}/extra/zfs.ko'; fi ;; esac; exit 0`,
    depmod: `printf 'depmod %s\\n' "$*" >> '${trees.calls}'; exit 0`,
    mountpoint: `printf 'mountpoint %s\\n' "$*" >> '${trees.calls}'; exit 1`,
    mount: `printf 'mount %s\\n' "$*" >> '${trees.calls}'; for last in "$@"; do :; done; if test -d "$last"; then chmod --recursive u+w "$last" 2>/dev/null || true; fi; if test "$last" = '${trees.modules}/${KERNEL_RELEASE}'; then rm --recursive --force "$last"/* 2>/dev/null || true; fi; exit 0`,
    pahole: `printf 'pahole %s\\n' "$*" >> '${trees.calls}'; for a in "$@"; do case "$a" in --btf_encode_detached=*) out=\${a#--btf_encode_detached=}; printf 'FAKE-ZFS-BTF\\n' > "$out" ;; esac; done; exit 0`,
  };
}

/**
 Write one scenario's stand-in programs into a folder of their own.

 Each stops at its first failing command, as the recipe's own shell does.

 @param trees - the scenario's trees

 @param scenario - the scenario's settings

 @returns the folder that holds them

 @example
 ```ts
 const folder = await writeStandIns({ trees, scenario });
 ```
 */
async function writeStandIns({
  trees,
  scenario,
}: {
  readonly trees: ScenarioTrees;
  readonly scenario: Scenario;
},): Promise<string> {
  /**
   The folder that goes first on `PATH`.
   */
  const folder = join(
    trees.work,
    'stand-ins',
  );
  await rm(
    folder,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await Promise.all(Object.entries(standInScripts({
    trees,
    scenario,
  },),)
    .map(async function writeProgram([program, body,]: readonly [
      string,
      string,
    ],): Promise<void> {
      await writeFile(
        join(
          folder,
          program,
        ),
        `#!/bin/sh\nset -e\n${body}\n`,
        { mode: 0o755, },
      );
    },),);
  return folder;
}

/**
 Run one generated phase script with the scenario's stand-ins.

 @param trees - the scenario's trees

 @param scenario - the scenario's settings

 @param body - the shell lines the phase under test makes

 @returns the exit status and both output streams

 @example
 ```ts
 const result = await runShell({ trees, scenario, body: ['true'] });
 ```
 */
export async function runShell({
  trees,
  scenario,
  body,
}: {
  readonly trees: ScenarioTrees;
  readonly scenario: Scenario;
  readonly body: readonly string[];
},): Promise<{
  readonly status: number;
  readonly out: string;
  readonly err: string;
}> {
  /**
   The folder that holds this scenario's stand-in programs.
   */
  const standIns = await writeStandIns({
    trees,
    scenario,
  },);
  /**
   The shell child the phase's lines run in.
   */
  const child = spawn(
    'sh',
    [
      '-ec',
      body.join('\n',),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        ...process.env,
      // The phases read these two names themselves; a machine that sets them would point the phase at its own folders.
        CARGO_HOME: undefined,
        RUSTUP_HOME: undefined,
        HOME: folders.home,
        TMPDIR: folders.temporary,
        TMP: folders.temporary,
        XDG_CACHE_HOME: join(
          folders.folder,
          'cache',
        ),
        XDG_CONFIG_HOME: join(
          folders.folder,
          'config',
        ),
        XDG_DATA_HOME: join(
          folders.folder,
          'data',
        ),
        XDG_RUNTIME_DIR: folders.runtime,
        XDG_STATE_HOME: join(
          folders.folder,
          'state',
        ),
        PATH: [
          standIns,
          process.env
            .PATH
            ?? '',
        ]
          .join(delimiter,),
      },
    },
  );
  /**
   The child's standard output stream, which the pipes give.
   */
  const outStream = child.stdout;
  /**
   The child's standard error stream, which the pipes give.
   */
  const errStream = child.stderr;
  if ((outStream === null) || (errStream === null))
    throw new Error('the shell step did not get pipes for its output',);
  /**
   The shell's stdout, stderr and close event, gathered together.
   */
  const [out, err, closed,] = await Promise.all([
    text(outStream,),
    text(errStream,),
    once(
      child,
      'close',
    ),
  ]);
  /**
   The shell's exit status, which is a number when it ended by itself.
   */
  const status: unknown = closed[0];
  return {
    status: (typeof status) === 'number' ? status : -1,
    out,
    err,
  };
}

//endregion The stand-ins
