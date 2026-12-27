/**
 The rules of a "detect version bump" step for one Cargo package: which versions may be released, and whether a run
 releases for real, rehearses, or builds nothing.

 A version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`, read by the reader the Music Player's releases use. The
 tag, the archive name and the `--version` check all carry it verbatim. An alpha is older than its own version and newer
 than the one before it, which GNU `sort --version-sort` gets the wrong way round. A real release runs only on `main`,
 from a push that changed the version or a dispatch with `dry-run` false; everything else is a dry run whatever the
 input says.

 Pure functions without `node:` or workspace imports.

 @module
 */

import {
  type ProductVersionParts,
  readProductVersionParts,
} from './music-player-release-version-formats.ts';

//region Versions

/**
 Whether a version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`.

 @param version - The version text to test

 @returns Whether a release may carry it

 @example
 ```ts
 const releasable = isReleasableVersion('0.2.0-alpha.1',); // true
 ```
 */
export function isReleasableVersion(version: string,): boolean {
  /**
   The version's parsed parts.
   */
  const parts = readProductVersionParts(version,);
  return parts.matches;
}

/**
 The numbers that order a version, the weightiest first. A version without an alpha number comes after all its alphas.

 @param parts - The version's numbers

 @returns Major, minor, patch and alpha number

 @example
 ```ts
 const numbers = orderingNumbers({ matches: true, major: 0, minor: 2, patch: 0, },); // [0, 2, 0, Infinity]
 ```
 */
function orderingNumbers(parts: ProductVersionParts,): readonly number[] {
  return [
    parts.major,
    parts.minor,
    parts.patch,
    parts.alphaNumber ?? Number.POSITIVE_INFINITY,
  ];
}

/**
 Whether a version comes after another one, an alpha before its own version.

 @param before - The earlier version text

 @param after - The later version text

 @returns Whether `after` is newer; false for equal versions and for text that is no releasable version

 @example
 ```ts
 const grew = isNewerVersion({ before: '0.2.0-alpha.1', after: '0.2.0', },); // true
 ```
 */
export function isNewerVersion(
  {
    before,
    after,
  }: {
    readonly before: string;
    readonly after: string;
  },
): boolean {
  /**
   The numbers of the earlier version.
   */
  const beforeParts = readProductVersionParts(before,);
  /**
   The numbers of the later version.
   */
  const afterParts = readProductVersionParts(after,);
  if ((!beforeParts.matches) || (!afterParts.matches))
    return false;
  /**
   What the later version's numbers are compared with, one by one.
   */
  const beforeNumbers = orderingNumbers(beforeParts,);
  /**
   The later version's numbers in order.
   */
  const afterNumbers = orderingNumbers(afterParts,);
  for (const [index, number,] of afterNumbers.entries()) {
    /**
     The number of the earlier version in the same place.
     */
    const earlier = beforeNumbers[index];
    if ((earlier !== undefined) && (number !== earlier))
      return number > earlier;
  }
  return false;
}

//endregion Versions

//region The decision

/**
 The ref a real release runs on; any other ref is a dry run.
 */
export const RELEASE_REF = 'refs/heads/main';

/**
 What decides whether a run releases.
 */
export type ReleaseRunFacts = {
  /**
   The event name, `push` or `workflow_dispatch`.
   */
  readonly eventName: string;
  /**
   The ref the run was started from.
   */
  readonly ref: string;
  /**
   The dispatch input `dry-run`, empty on a push.
   */
  readonly inputDryRun: string;
  /**
   Whether the version differs from the one before the push.
   */
  readonly versionChanged: boolean;
  /**
   Whether the version's tag already stands in the repository.
   */
  readonly tagExists: boolean;
};

/**
 What a run does.
 */
export type ReleaseRunDecision = {
  /**
   Whether this run only proves the release.
   */
  readonly dryRun: boolean;
  /**
   Whether any job builds this run.
   */
  readonly shouldBuild: boolean;
  /**
   Whether an existing tag skips a requested build.
   */
  readonly tagSkipsRelease: boolean;
};

/**
 Whether a dispatch asks for a real release from a ref that may not make one, which the step refuses.

 @param eventName - The event name

 @param ref - The ref the run was started from

 @param inputDryRun - The dispatch input

 @returns Whether the run must fail

 @example
 ```ts
 const refused = isRefusedDispatch({ eventName: 'workflow_dispatch', ref: 'refs/heads/x', inputDryRun: 'false', },);
 ```
 */
export function isRefusedDispatch(
  {
    eventName,
    ref,
    inputDryRun,
  }: Pick<ReleaseRunFacts, 'eventName' | 'ref' | 'inputDryRun'>,
): boolean {
  return (ref !== RELEASE_REF) && (eventName === 'workflow_dispatch')
    && (inputDryRun === 'false');
}

/**
 Decides whether a run is a dry run and whether it builds: a push builds only when the version changed, a dispatch
 always builds, and an existing tag skips a real release instead of failing it.

 @param eventName - The event name

 @param ref - The ref the run was started from

 @param inputDryRun - The dispatch input

 @param versionChanged - Whether the version differs from the one before the push

 @param tagExists - Whether the version's tag already stands

 @returns The decision

 @example
 ```ts
 const { dryRun, shouldBuild, } = decideReleaseRun({
   eventName: 'push',
   ref: 'refs/heads/main',
   inputDryRun: '',
   versionChanged: true,
   tagExists: false,
 },);
 ```
 */
export function decideReleaseRun(
  {
    eventName,
    ref,
    inputDryRun,
    versionChanged,
    tagExists,
  }: ReleaseRunFacts,
): ReleaseRunDecision {
  /**
   Whether this run releases for real rather than only proving the release.
   */
  const releasesForReal = (ref === RELEASE_REF)
    && ((eventName === 'push')
      || ((eventName === 'workflow_dispatch') && (inputDryRun === 'false')));
  /**
   Whether the event and the version ask for a build, before the tag is considered.
   */
  const buildRequested = (eventName === 'workflow_dispatch')
    || ((eventName === 'push') && versionChanged);
  /**
   Whether an existing tag skips the requested build.
   */
  const tagSkipsRelease = buildRequested && releasesForReal
    && tagExists;
  return {
    dryRun: !releasesForReal,
    shouldBuild: buildRequested && (!tagSkipsRelease),
    tagSkipsRelease,
  };
}

//endregion The decision
