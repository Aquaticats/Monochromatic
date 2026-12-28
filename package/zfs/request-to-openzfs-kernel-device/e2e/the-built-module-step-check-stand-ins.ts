// The stand-in programs and scenarios of the built module step's check.
//
// What:  names the kernel release and module versions the stand-ins answer with, the shell functions that stand for
//        `uname`, `modinfo`, `modprobe` and `insmod`, and the states a guest starts from that the check runs.

import type { PublishedVersion, } from './fixture.the-module-step-check-run.ts';

//region Stand-in values

/**
 The kernel release the stand-in `uname` answers with, which is the release the plan pins.
 */
export const STAND_IN_KERNEL = '6.8.0-147-generic';

/**
 The version the stand-in module files state, which is the release the design pins.
 */
export const BUILT_VERSION = '2.4.4-1';

/**
 The version a module of the distribution states, which the wrapper's gate refuses.
 */
export const OTHER_VERSION = '2.2.2';

/**
 The version the stand-in `insmod` reports for a module the scenario says comes up as another build.
 */
export const WRONG_VERSION = '9.9.9';

/**
 The reference count the stand-in kernel's `refcnt` file holds where a scenario sets one.
 */
export const HELD_REFERENCES = '10';

/**
 The first mount serial the stand-in `/proc/self/mountinfo` line counts from.
 */
export const FIRST_MOUNT_SERIAL = 29;

//endregion Stand-in values

//region The states a guest starts from

/**
 What one run of the step starts from: the version each built module file states, what
 is loaded, and how the stand-in programs behave.
 */
export type Scenario = {
  /**
   What a person reads when a claim of this scenario fails.
   */
  readonly name: string;
  /**
   The version each built module file states. An absent entry writes no module file at
   all, which is a tree that was never built, and an empty string writes a file whose
   `modinfo` answers nothing, which is a build that records no version.
   */
  readonly built?: {
    /**
     The version the spl module file states.
     */
    readonly spl?: string;
    /**
     The version the zfs module file states.
     */
    readonly zfs?: string
  };
  /**
   What is loaded before the step runs, and the version each loaded module publishes;
   `NO_PUBLISHED_VERSION` publishes none.
   */
  readonly loaded?: {
    /**
     The version the loaded spl module publishes, or the no-version sentinel.
     */
    readonly spl?: PublishedVersion;
    /**
     The version the loaded zfs module publishes, or the no-version sentinel.
     */
    readonly zfs?: PublishedVersion
  };
  /**
   What `modprobe --remove` does for each module: `refuse`, `refuse-quietly`, `keep`, or nothing for a removal.
   */
  readonly removals?: {
    /**
     How the stand-in `modprobe --remove` answers for spl.
     */
    readonly spl?: string;
    /**
     How the stand-in `modprobe --remove` answers for zfs.
     */
    readonly zfs?: string
  };
  /**
   What `insmod` does for each module: `fail`, `other-version`, or nothing for an insert at the built version.
   */
  readonly inserts?: {
    /**
     How the stand-in `insmod` answers for spl.
     */
    readonly spl?: string;
    /**
     How the stand-in `insmod` answers for zfs.
     */
    readonly zfs?: string
  };
  /**
   The reference count each loaded module publishes, which the refusal names.
   */
  readonly refcounts?: {
    /**
     The reference count the stand-in spl module publishes.
     */
    readonly spl?: string;
    /**
     The reference count the stand-in zfs module publishes.
     */
    readonly zfs?: string
  };
  /**
   The pool directories the stand-in kernel's listing holds, which stand for imported pools.
   */
  readonly pools?: readonly string[];
  /**
   The datasets the stand-in kernel's mount table holds, as `pool/dataset`; the mountpoint is the stand-in's own.
   */
  readonly mounts?: readonly string[];
  /**
   A module whose `modinfo` refuses to answer, which is a file the step cannot read a version from.
   */
  readonly unreadable?: 'spl' | 'zfs';
};

//endregion The states a guest starts from

//region The stand-in programs

/**
 The kmod programs and `uname`, as shell functions.

 A stand-in, and every part of it says so: a real `modinfo` reads the module's own
 metadata, a real `modprobe --remove` asks the kernel, and a real `insmod` puts the
 module in. Here `modinfo` prints the version file beside the module file, `modprobe
 --remove` fails when the scenario's control file says the module is held, and
 `insmod` writes the version file where a loaded module's version lives.

 Every call is appended to `calls.log`, so a check can read which programs ran, in
 which order, and that a refused run inserted nothing.
 */
export const STAND_INS: readonly string[] = [
  String.raw`uname() { printf '%s\n' "$STAND_IN_KERNEL"; }`,
  'modinfo() {',
  '  module_file=$3',
  String.raw`  printf 'modinfo %s\n' "$*" >> "$CHECK_ROOT/calls.log"`,
  '  if test -f "$CHECK_ROOT/built/$(basename "$module_file").unreadable"; then',
  String.raw`    printf 'modinfo: ERROR: could not read %s\n' "$module_file" >&2`,
  '    return 2',
  '  fi',
  '  if test ! -f "$module_file"; then',
  String.raw`    printf 'modinfo: ERROR: Module %s: No such file or directory\n' "$module_file" >&2`,
  '    return 1',
  '  fi',
  '  if test -f "$CHECK_ROOT/built/$(basename "$module_file")"; then cat "$CHECK_ROOT/built/$(basename "$module_file")"; fi',
  '  return 0',
  '}',
  'modprobe() {',
  '  module_name=$2',
  String.raw`  printf 'modprobe %s\n' "$*" >> "$CHECK_ROOT/calls.log"`,
  '  action=remove',
  '  if test -f "$CHECK_ROOT/remove-$module_name"; then action=$(cat "$CHECK_ROOT/remove-$module_name"); fi',
  '  case "$action" in',
  String.raw`    refuse) printf 'modprobe: FATAL: Module %s is in use.\n' "$module_name" >&2; return 1 ;;`,
  '    refuse-quietly) return 1 ;;',
  '    keep) return 0 ;;',
  '  esac',
  '  rm --recursive --force "$CHECK_ROOT/sys/module/$module_name"',
  '  return 0',
  '}',
  'insmod() {',
  '  module_file=$1',
  '  module_name=$(basename "$module_file" .ko)',
  String.raw`  printf 'insmod %s\n' "$*" >> "$CHECK_ROOT/calls.log"`,
  '  action=insert',
  '  if test -f "$CHECK_ROOT/insert-$module_name"; then action=$(cat "$CHECK_ROOT/insert-$module_name"); fi',
  '  if test "$action" = fail; then',
  String.raw`    printf 'insmod: ERROR: could not insert module %s: Invalid module format\n' "$module_file" >&2`,
  '    return 1',
  '  fi',
  '  version=$(cat "$CHECK_ROOT/built/$(basename "$module_file")")',
  `  if test "$action" = other-version; then version=${WRONG_VERSION}; fi`,
  '  mkdir --parents "$CHECK_ROOT/sys/module/$module_name"',
  // A build that records no version publishes no version file either, which is the
  // shape a real module without one has.
  String.raw`  if test -n "$version"; then printf '%s\n' "$version" > "$CHECK_ROOT/sys/module/$module_name/version"; fi`,
  '  return 0',
  '}',
];

//endregion The stand-in programs
