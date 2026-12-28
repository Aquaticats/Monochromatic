// The stand-in programs and scenarios of the template module step's check.
//
// What:  names the kernel release and module releases the stand-ins answer with, the shell functions that stand for
//        `modinfo` and `modprobe`, and the states a template guest starts from that the check runs.

import type { PublishedVersion, } from './fixture.the-module-step-check-run.ts';

//region Stand-in values

/**
 The kernel release the stand-in `modprobe` says it looked in, which is the template's own.
 */
export const STAND_IN_KERNEL = '7.3.5-1-cachyos';

/**
 The release the template installs and this recipe pins.
 */
export const TEMPLATE_RELEASE = '2.4.4-1';

/**
 The release another module states, which the step must refuse.
 */
export const OTHER_RELEASE = '2.2.2';

/**
 The release a rebuilt template states, which the recipe's pin must refuse.
 */
export const REBUILT_RELEASE = '2.4.5-1';

/**
 The release the stand-in `modprobe` reports for a module the scenario says comes up as another build.
 */
export const WRONG_VERSION = '9.9.9';

/**
 Where the template's package puts the module file this step names.
 */
export const MODULE_FILE: string = `/lib/modules/${STAND_IN_KERNEL}/extramodules/zfs.ko.zst`;

//endregion Stand-in values

//region The states a guest starts from

/**
 What one run starts from: what the template's files state and what is loaded.
 */
export type Scenario = {
  /**
   What a person reads when a claim of this scenario fails.
   */
  readonly name: string;
  /**
   The version each file the template installs states; an empty string states none.
   */
  readonly files?: {
    /**
     The version the installed spl file states.
     */
    readonly spl?: string;
    /**
     The version the installed zfs file states.
     */
    readonly zfs?: string
  };
  /**
   The version each loaded module publishes; `NO_PUBLISHED_VERSION` publishes none.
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
   The version a fresh `modprobe` load comes up as, where it differs from what the file states.
   */
  readonly loadedVersions?: {
    /**
     The version a fresh spl load comes up as.
     */
    readonly spl?: string;
    /**
     The version a fresh zfs load comes up as.
     */
    readonly zfs?: string
  };
  /**
   What the stand-in `modprobe` does: `fail`, `fail-quietly`, `keep`, or nothing for a load.
   */
  readonly modprobe?: string;
  /**
   A module whose `modinfo` refuses to answer, which is a file this step cannot read a version from.
   */
  readonly unreadable?: 'spl' | 'zfs';
};

//endregion The states a guest starts from

//region The stand-in programs

/**
 The stand-in `modinfo` and `modprobe`, as shell functions.

 A stand-in, and every part of it says so: a real `modinfo` reads the module file's own
 metadata from the tree `modules.dep` names, and a real `modprobe` asks the kernel to
 load it. Here `modinfo` answers a field from a file of that scenario's own and
 `modprobe` writes the version files a loaded module publishes, or fails, as the
 scenario's control files say.

 Every call is appended to `calls.log`, so a check can read which programs ran, in
 which order, and that a refused run loaded nothing.
 */
export const STAND_INS: readonly string[] = [
  'modinfo() {',
  String.raw`  printf 'modinfo %s\n' "$*" >> "$CHECK_ROOT/calls.log"`,
  '  field=$2',
  '  module_name=$3',
  '  if test -f "$CHECK_ROOT/modinfo/$module_name.$field.unreadable"; then',
  String.raw`    printf 'modinfo: ERROR: could not read %s\n' "$module_name" >&2`,
  '    return 1',
  '  fi',
  '  if test -f "$CHECK_ROOT/modinfo/$module_name.$field"; then cat "$CHECK_ROOT/modinfo/$module_name.$field"; fi',
  '  return 0',
  '}',
  'modprobe() {',
  String.raw`  printf 'modprobe %s\n' "$*" >> "$CHECK_ROOT/calls.log"`,
  '  action=load',
  '  if test -f "$CHECK_ROOT/modprobe"; then action=$(cat "$CHECK_ROOT/modprobe"); fi',
  '  case "$action" in',
  `    fail) printf 'modprobe: FATAL: Module zfs not found in directory /lib/modules/${STAND_IN_KERNEL}\\n' >&2; return 1 ;;`,
  '    fail-quietly) return 1 ;;',
  '    keep) return 0 ;;',
  '  esac',
  '  for loaded in spl zfs; do',
  '    published=$CHECK_ROOT/modinfo/$loaded.version',
  // A scenario may name the version a fresh load comes up as, which is how a module that
  // answers with another build than its file states is held here.
  '    if test -f "$CHECK_ROOT/loaded-versions/$loaded"; then published=$CHECK_ROOT/loaded-versions/$loaded; fi',
  '    if test -f "$published"; then',
  '      mkdir --parents "$CHECK_ROOT/sys/module/$loaded"',
  '      cat "$published" > "$CHECK_ROOT/sys/module/$loaded/version"',
  '    fi',
  '  done',
  '  return 0',
  '}',
];

//endregion The stand-in programs
