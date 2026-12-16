// Every path, name, mode and limit this program uses, in one place, so a reader finds each choice beside its reason.

/**
 The tag every line this program writes is named by.
 */
export const PROGRAM_NAME = 'opensnitch-ebpf-module-rebuild';

/**
 The configuration file the install step writes, holding the recipe folder and the ordinary user that owns it.
 */
export const CONFIG_PATH = '/etc/opensnitch-ebpf-module-rebuild.conf';

/**
 Where a failed build or a successful rebuild is recorded for a person to read later.
 */
export const LOG_PATH = '/var/log/opensnitch-ebpf-module-rebuild.log';

/**
 The file holding the machine's accounts, from which the build user's uid and home folder are read.
 */
export const PASSWD_PATH = '/etc/passwd';

/**
 Where the headers trees live, one folder per kernel release.
 */
export const MODULES_DIR = '/usr/lib/modules';

/**
 The folder inside one kernel's module tree that holds the headers and the generated release name.
 */
export const BUILD_DIR_NAME = 'build';

/**
 The headers package's `Makefile`, which is the trigger path and a file every headers tree carries.
 */
export const HEADERS_MAKEFILE = 'Makefile';

/**
 The generated file that names the release a headers tree belongs to.
 */
export const HEADERS_RELEASE_FILE = 'include/config/kernel.release';

/**
 The folder the built OpenSnitch kernel programs are installed into.
 */
export const OBJECT_DIR = '/usr/lib/opensnitchd/ebpf';

/**
 The three kernel programs the local recipe installs, and every one of them names the headers tree it was built from.
 */
export const OBJECT_NAMES: readonly string[] = [
  'opensnitch-dns.o',
  'opensnitch-procs.o',
  'opensnitch.o',
];

/**
 The package the local recipe builds, whose version string stays fixed across kernel rebuilds.
 */
export const PACKAGE_NAME = 'opensnitch-ebpf-module-git';

/**
 The recipe file inside the recipe folder.
 */
export const RECIPE_PKGBUILD = 'PKGBUILD';

/**
 The programs the root hook runs through their fixed machine paths, never through an account's PATH.
 */
export const RUNUSER = '/usr/bin/runuser';
/**
 The `env` program used to set the build account's environment.
 */
export const ENV = '/usr/bin/env';
/**
 The `makepkg` program that builds the local recipe.
 */
export const MAKEPKG = '/usr/bin/makepkg';
/**
 The `bsdtar` program that extracts the built package.
 */
export const BSDTAR = '/usr/bin/bsdtar';
/**
 The `uname` program the shim delegates to for flags other than `-r`.
 */
export const UNAME = '/usr/bin/uname';
/**
 The shell the `uname` shim runs under.
 */
export const SH = '/bin/sh';

/**
 The flags that make `makepkg` build from scratch with no prompt and no network update of the pinned source.
 `--holdver` leaves the local source clone alone, so a hook inside pacman's network namespace needs no network.
 */
export const MAKEPKG_BUILD_ARGS: readonly string[] = [
  '--cleanbuild',
  '--force',
  '--holdver',
  '--nocolor',
  '--noconfirm',
];

/**
 The flag that asks `makepkg` for the path of the package file it produces.
 */
export const MAKEPKG_PACKAGELIST_ARGS: readonly string[] = [
  '--packagelist',
];

/**
 A system folder for the short-lived shim and staging directories, because it is on the machine's own root.
 */
export const TEMPORARY_ROOT = '/run';

/**
 The prefix of every short-lived directory this program creates there.
 */
export const TEMPORARY_DIRECTORY_PREFIX = 'opensnitch-ebpf-module-rebuild-';

/**
 The name the recipe's `build()` calls through `uname -r`; the program puts its own earlier in that build's PATH.
 */
export const UNAME_SHIM_NAME = 'uname';

/**
 The absolute path prefix the compiler records in every object's debug information when it reads the headers tree.
 */
export const RECORDED_MODULES_DIR = '/usr/lib/modules';

/**
 The output cap for one command, so a runaway build log cannot fill this program's memory or the log file.
 */
export const MAX_OUTPUT_BYTES = 1_048_576;

/**
 The PATH the build and the root commands run with, without any account's own tool directories.
 */
export const STANDARD_PATH = '/usr/local/sbin:/usr/local/bin:/usr/bin:/usr/sbin:/bin:/sbin';

/**
 Modes of the shim directory, the shim file and each installed object.
 */
export const SHIM_DIRECTORY_MODE = 0o755;
/**
 Mode of the `uname` shim file, executable by the build account.
 */
export const SHIM_FILE_MODE = 0o755;
/**
 Mode of each installed kernel program, readable by OpenSnitch's daemon.
 */
export const OBJECT_FILE_MODE = 0o644;

/**
 How many minutes are in an hour, for the timestamp's offset.
 */
export const MINUTES_PER_HOUR = 60;

/**
 The status a child command has when it could not be started at all.
 */
export const NO_EXIT_STATUS = -1;

/**
 Exit status of a manual run whose build or install failed.
 The hook mode always exits zero, so a failed build never fails the kernel transaction.
 */
export const EXIT_FAILED = 1;

/**
 Exit status of a run that succeeded or left the old program alone in hook mode.
 */
export const EXIT_OK = 0;
