/**
 The names a run's own copy of the guard is made of: the files the copy holds, the packages those files import, the folder the copy is
 written into, the entry a run's shell asks, and the file that says which commit the copy was made from.

 Kept apart from the arming that uses them so that a test can name them without a fixture that arms anything, and so that the list of
 files is read in one place: a file the copy lacks is a guard that fails at the call that needs it, far from the start that should
 have refused to arm.

 @module
 */

//region Constants

/**
 The folder inside a run's guard folder that holds the copy of the guard's own source, named so a reader who knows only `git push`
 sees what it is and why it is there.
 */
export const THE_GUARDS_SOURCE_FOLDER_NAME = 'the-guards-source';

/**
 The entry of that copy, which the shell of this run's guard runs to ask what one call comes to.

 It is a file of its own rather than `system-manager-guard-stand-in.ts`, which every run armed before this copy existed reaches, and
 whose answers are pinned by `the-old-stand-in-entry-answers-as-main-does.unit.test.ts`: the two entries read the link and the call's
 words through one function (`the-call-a-stand-in-was-given.ts`), so neither shape of a link can lose a call's first word, and the
 file beside the links keeps the answers a run already at work is given.
 */
export const GUARD_ENTRY_FILE_NAME = 'system-manager-guard-of-a-run.ts';

/**
 The file the copy's own folder carries, because Node reads a `.ts` file as an ES module only when the nearest `package.json` says so,
 and a run's folder has none of its own.
 */
export const THE_GUARDS_SOURCE_PACKAGE_JSON_NAME = 'package.json';

/**
 What that `package.json` says, and nothing else: these are this run's own files, not a package anything installs.
 */
export const THE_GUARDS_SOURCE_PACKAGE_JSON: string = `${JSON.stringify(
  { type: 'module', },
  undefined,
  2,
)}\n`;

/**
 The file inside the copy that says which commit the copy was made from, beside a digest of the copy's own bytes: a run folder is
 deleted after the run, so the record travels with the copy it describes.
 */
export const ARMED_FROM_FILE_NAME = 'armed-from.json';

/**
 The files the copy holds, which are the entry a run's shell asks and everything that entry imports.

 Every name here is a file of this package's `src`, and a test reads the copy's entry and fails when this list lacks a file it
 reaches, because a missing file is a guard that cannot answer.

 `the-call-a-stand-in-runs.ts`, `the-call-a-stand-in-was-given.ts`, `refusal-of-a-call-to-the-system-manager.ts`,
 `reading-the-words-of-a-call-to-the-system-manager.ts`, `options-the-system-manager-tools-accept.data.ts`,
 `names-of-the-stand-ins.ts` and `error-code-of.ts` are the files the entry of a run armed before this copy existed also imports, so
 the copy holds them and the same decisions answer a call whether it reaches a run armed before this change or after it.
 */
export const FILES_THE_GUARDS_COPY_HOLDS: readonly string[] = [
  GUARD_ENTRY_FILE_NAME,
  'the-call-a-stand-in-runs.ts',
  'the-call-a-stand-in-was-given.ts',
  'refusal-of-a-call-to-the-system-manager.ts',
  'reading-the-words-of-a-call-to-the-system-manager.ts',
  'required-properties-of-a-unit-the-guard-starts.ts',
  'options-the-system-manager-tools-accept.data.ts',
  'names-of-the-stand-ins.ts',
  'error-code-of.ts',
];

/**
 One package the copy's files import, and where the copy keeps it.

 The guard's files import one thing that is not a file of this package and not a program `node:` provides:
 `caughtValueText` from `@monochromatic-dev/caught-value-core`. A copy that left it to the resolver would read a file under a
 checkout after arming, which is the whole of what this copy prevents, so the copy carries that file too and answers the specifier
 from its own `node_modules`.
 */
export type APackageTheGuardsCopyHolds = {
  /**
   The specifier the copied files import, as they write it.
   */
  readonly specifier: string;

  /**
   The package's name, which is the folder inside the copy's `node_modules`.
   */
  readonly packageName: string;

  /**
   The subpath of the package the specifier names, without the leading `./`, which is the key the copy's `exports` map answers.
   */
  readonly subpath: string;
};

/**
 The packages the copy holds, which is the whole of what its files import from outside this package.
 */
export const PACKAGES_THE_GUARDS_COPY_HOLDS: readonly APackageTheGuardsCopyHolds[] = [
  {
    specifier: '@monochromatic-dev/caught-value-core/ts',
    packageName: '@monochromatic-dev/caught-value-core',
    subpath: 'ts',
  },
];

//endregion Constants
