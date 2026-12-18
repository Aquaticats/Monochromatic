/**
 The release version parsing and comparison of an install.
 */

import { NativeGateError, } from './native-gate-error.ts';

/**
 The tool the repository's toolchain lock records the wrapper as, which is the entry an install moves.
 */
export const wrapperToolName = 'cargo:monochromatic-git-policy-cli';

/**
 The lockfile an install writes, relative to the checkout.
 */
export const lockFileName = 'chromapm.lock.json';

/**
 The timing record the wrapper appends one JSON line per commit to, beside the common Git directory.
 */
export const commitTimingFileName = 'monochromatic-git-policy-cli-commit-timing.jsonl';

/**
 The journal identifiers one sample commit is read back from: this release's own program name, and the name the service
 carried in earlier releases, so a sample commit that an older service answered is still found.
 */
export const journalIdentifiers: readonly string[] = [
  'monochromatic-git-policy-cli',
  'cli-git-service',
];

/**
 How many lines of a step's output the install prints, which is the summary the scratch script printed rather than the
 whole of a download log.
 */
export const summaryLineLimit = 40;

/**
 One step of an install, named by the program and its arguments so a refusal says what it was doing.
 */
export type InstallStep = {
  /**
   The program to run.
   */
  readonly program: string;
  /**
   Its arguments, each kept whole.
   */
  readonly args: readonly string[];
  /**
   The checkout it runs in.
   */
  readonly repository: string;
  /**
   The words its summary lines carry.
   */
  readonly markers: readonly string[];
};

/**
 The text an installed wrapper's `git --version` line carries for one release.

 The wrapper prints `monochromatic-git-policy-cli <version>, shadowing git at <path>` on standard error after Git's
 own output (`README.md`, "Version and help"), so the release asked for is named by this text and by nothing else.

 @param version - the release an install moves to

 @returns the text the installed wrapper has to print

 @example
 ```ts
 wrapperVersionLine({ version: '0.6.1-alpha.10' });
 ```
 */
export function wrapperVersionLine({ version }: { readonly version: string; }): string {
  return `monochromatic-git-policy-cli ${version},`;
}

/**
 The words every root mode is reached through, spelled after the wrapper's own word.

 The release holds one executable, and its ZFS route's root modes are modes of it
 (`doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md`); the words are choice 2's
 (`doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md`), and the module that decides a
 start reads the same two constants, so an install asks the build with the spelling the dispatch accepts.

 @example
 ```ts
 rootModeWords.join(' '); // 'monochromatic-git-policy-cli zfs-root'
 ```
 */
export const rootModeWords = [
  'monochromatic-git-policy-cli',
  'zfs-root',
] as const;

/**
 The first release that answered the root modes' words.

 A build of a release before it cannot answer `<the words> --version` at all, so an install of one checks what that
 release can answer and skips the words check: the wrapper is installed, the lock is moved and committed under that
 release's name, and the line that release prints is printed. From this release on the words check runs, and a build
 that answers nothing has lost the dispatch, or the wrapper on `PATH` is another release
 (`doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md`, the release that carried the change,
 and `doc/decision/cli-git-alpha-46-release-pass-four-answers.md`, "Rolling back with `native:install`").
 The release list beside it says which releases those are, and `bin/native-install.unit.test.ts` fails when the two
 disagree.

 @example
 ```ts
 rootModesFirstRelease; // '0.6.1-alpha.46'
 ```
 */
export const rootModesFirstRelease = '0.6.1-alpha.46';

/**
 The releases whose builds answer the root modes' words, oldest first: the release list the floor above is kept
 beside, and the witness that makes the floor's one fact checkable.

 {@link rootModesFirstRelease} is the oldest entry and every entry answers the words, which is what a control
 compares instead of trusting a remembered list. The floor alone decides the skip, and the list never does: a
 release this list does not name, older than the floor or newer, is answered by its place against the floor, so a
 release no round adds here is still installed and checked the same way.

 @example
 ```ts
 rootModesReleases; // ['0.6.1-alpha.46', '0.6.1-alpha.47'], oldest first
 ```
 */
export const rootModesReleases: readonly string[] = [
  '0.6.1-alpha.46',
  '0.6.1-alpha.47',
];

/**
 The text the installed build's `--version` prints for one release.

 The root modes print `<the words> <version>` (`the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::version_line`), so
 the release asked for is named by this text and by nothing else.

 @param version - the release an install moves to

 @returns the text the installed build has to print

 @example
 ```ts
 rootModesVersionLine({ version: '0.6.1-alpha.10' }); // 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10'
 ```
 */
export function rootModesVersionLine({ version }: { readonly version: string; }): string {
  return `${rootModeWords.join(' ')} ${version}`;
}

/**
 The number of numeric components a release's core has, before any prerelease.
 */
const releaseCoreLength = 3;

/**
 One release split into the parts semantic version precedence is decided on.
 */
type ParsedRelease = {
  /**
   Major, minor and patch, in that order.
   */
  readonly core: readonly [
    number,
    number,
    number,
  ];
  /**
   The dot-separated identifiers after the first hyphen, empty for a release.
   */
  readonly prerelease: readonly string[];
};

/**
 Whether a release part is a plain count: one or more ASCII digits and nothing else.

 An index scan, because the repository bans a regex where a string walk answers the same question, and because a release
 is short text that never needs one.

 @param part - one component of a release's core, or one prerelease identifier

 @returns whether the part is all digits, which is what makes it compare as a number

 @example
 ```ts
 isCount('46'); // true
 ```
 */
function isCount(part: string): boolean {
  if (part === '')
    return false;
  for (let index = 0; index < part.length; index += 1) {
    /**
     The character at this place, which has to be a digit.
     */
    const character = part.charAt(index,);
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Splits one release of this wrapper into its core and its prerelease identifiers.

 @param version - the release text, such as `0.6.1-alpha.46`

 @returns the parts the comparison reads

 @throws NativeGateError when the text is not a release of this shape

 @example
 ```ts
 parseRelease({ version: '0.6.1-alpha.46+build' }); // { core: [0, 6, 1], prerelease: ['alpha', '46'] }
 ```
 */
function parseRelease({ version }: { readonly version: string; }): ParsedRelease {
  /**
   The text before any build metadata, which never takes part in precedence.
   */
  const withoutBuild = version.split('+',)[0] ?? '';
  /**
   Where the prerelease begins, or the end of the text when the release has none.
   */
  const hyphenAt = withoutBuild.indexOf('-',);
  /**
   The core's text, which is everything before the prerelease.
   */
  const coreText = hyphenAt === (-1) ? withoutBuild : withoutBuild.slice(
    0,
    hyphenAt,
  );
  /**
   The core's parts, which each have to be a plain count.
   */
  const parts = coreText.split('.',);
  if (
    (parts.length !== releaseCoreLength)
      || (!parts.every(isCount))
  )
    throw new NativeGateError(notARelease({ version, }));
  /**
   The core as numbers, in major, minor, patch order.
   */
  const numbers = parts.map(Number,);
  /**
   Major, minor and patch, which the length check above proved are all there.
   */
  const [
    major,
    minor,
    patch,
  ] = numbers;
  if (
    (major === undefined)
      || (minor === undefined)
      || (patch === undefined)
  )
    throw new NativeGateError(notARelease({ version, }));
  /**
   The prerelease identifiers, which each have to be a word or a count.
   */
  const prerelease = hyphenAt === (-1) ? [] : withoutBuild.slice(hyphenAt + 1,)
    .split('.',);
  if (prerelease.some(function isEmpty(identifier) {
    return identifier === '';
  },))
    throw new NativeGateError(notARelease({ version, }));
  return {
    core: [
      major,
      minor,
      patch,
    ],
    prerelease,
  };
}

/**
 The refusal of a version this install cannot order.

 @param version - the text the command line gave

 @returns the sentence, which names what was typed and the shape a release has

 @example
 ```ts
 notARelease({ version: 'latest' }); // '"latest" is not a release this install can order: give the release as major.minor.patch'
 ```
 */
function notARelease({ version }: { readonly version: string; }): string {
  return `${JSON.stringify(version,)} is not a release this install can order: give the release as major.minor.patch, such as 0.6.1 or 0.6.1-alpha.46, so an install can tell one release from another.`;
}

/**
 Compares two prerelease identifiers by the order semantic versions give them.

 @param left - an identifier of one release

 @param right - the identifier of the other release at the same place

 @returns negative, zero or positive like `Array#sort`'s comparator

 @example
 ```ts
 compareIdentifiers({ left: '9', right: '10' }); // negative
 ```
 */
function compareIdentifiers({
  left,
  right,
}: {
  readonly left: string;
  readonly right: string;
},): number {
  /**
   Whether each identifier is all digits, which is what makes it compare as a number.
   */
  const leftIsCount = isCount(left,);
  /**
   Whether the other identifier is all digits.
   */
  const rightIsCount = isCount(right,);
  if (leftIsCount && rightIsCount)
    return Number(left,) - Number(right,);
  if (leftIsCount)
    return -1;
  if (rightIsCount)
    return 1;
  if (left === right)
    return 0;
  return left < right ? -1 : 1;
}

/**
 Compares two releases of this wrapper by the precedence semantic versions have, which is the order a rollback moves in.

 A numeric component is compared as a number, and the prerelease identifiers only when the cores are equal: a release
 without a prerelease is above one with it, a numeric identifier is below an alphanumeric one and above a smaller number,
 and the release with more identifiers is above the one whose identifiers it starts with.

 @param left - the release under test

 @param right - the release it is compared with

 @returns negative when `left` comes before `right`, zero when the two are the same release, positive otherwise

 @throws NativeGateError when either text is not a release this install can order

 @example
 ```ts
 compareReleases({ left: '0.6.1-alpha.9', right: '0.6.1-alpha.10' }); // negative
 ```
 */
export function compareReleases({
  left,
  right,
}: {
  readonly left: string;
  readonly right: string;
},): number {
  /**
   The two releases, parsed once each.
   */
  const one = parseRelease({ version: left, });
  /**
   The release this one is compared with.
   */
  const other = parseRelease({ version: right, });
  /**
   The first release's prerelease identifiers.
   */
  const oneIdentifiers = one.prerelease;
  /**
   The second release's prerelease identifiers.
   */
  const otherIdentifiers = other.prerelease;
  for (let index = 0; index < releaseCoreLength; index += 1) {
    /**
     The difference of the two numeric components, which decides the answer when it is nonzero.
     */
    const difference = (one.core[index] ?? 0) - (other.core[index] ?? 0);
    if (difference !== 0)
      return difference;
  }
  // A release without a prerelease is above every prerelease of the same core.
  if (oneIdentifiers.length === 0)
    return otherIdentifiers.length === 0 ? 0 : 1;
  if (otherIdentifiers.length === 0)
    return -1;
  /**
   How many identifiers the two share, which is as far as they are compared pairwise.
   */
  const shared = Math.min(
    oneIdentifiers.length,
    otherIdentifiers.length,
  );
  for (let index = 0; index < shared; index += 1) {
    /**
     The difference of the two identifiers at this place, which decides the answer when it is nonzero.
     */
    const difference = compareIdentifiers({
      left: oneIdentifiers[index] ?? '',
      right: otherIdentifiers[index] ?? '',
    },);
    if (difference !== 0)
      return difference;
  }
  // The identifiers compared equal as far as both go, so the one with more identifiers is above.
  return oneIdentifiers.length - otherIdentifiers.length;
}

/**
 Whether the build of one release can be asked the root modes' words at all.

 The question is one comparison against {@link rootModesFirstRelease}: every release from it answers the words and no
 release before it can, so an install of one of those keeps the checks that release can answer and skips this one.
 A version this repository's releases never take is refused here, before the first step runs, rather than ordered by a
 guess.

 @param version - the release an install moves to

 @returns whether the install asks that build the words

 @throws NativeGateError when the version is not a release this install can order

 @example
 ```ts
 releaseAnswersTheRootModes({ version: '0.6.1-alpha.45' }); // false
 ```
 */
export function releaseAnswersTheRootModes({ version }: { readonly version: string; }): boolean {
  return compareReleases({
    left: version,
    right: rootModesFirstRelease,
  },) >= 0;
}
