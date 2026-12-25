/**
 The rules of a "detect version bump" step for one Cargo package: which versions may be released, and whether a run
 releases for real, rehearses, or builds nothing.

 Plain `MAJOR.MINOR.PATCH` versions only, since the tag, the archive name and the `--version` check all carry the version
 verbatim and a suffix would make "must increase" ambiguous. A real release runs only on `main`, from a push that
 changed the version or a dispatch with `dry-run` false; everything else is a dry run whatever the input says.

 Pure functions without `node:` or workspace imports.

 @module
 */

//region Versions

/**
 The number of dot-separated parts a plain version has.
 */
const VERSION_PART_COUNT = 3;

/**
 The characters a version part is made of.
 */
const DIGITS = '0123456789';

/**
 Whether text is a decimal number without a leading zero, as each part of a plain version is.

 @param text - The text to test

 @returns Whether it is `0`, or digits that do not start with `0`

 @example
 ```ts
 const plain = isPlainNumber('12',); // true
 ```
 */
function isPlainNumber(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!DIGITS.includes(character,))
      return false;
  }
  return (text === '0') || (!text.startsWith('0',));
}

/**
 Whether a version is plain `MAJOR.MINOR.PATCH`.

 @param version - The version text to test

 @returns Whether a release may carry it

 @example
 ```ts
 const releasable = isPlainVersion('0.2.0',); // true
 ```
 */
export function isPlainVersion(version: string,): boolean {
  /**
   The version's dot-separated parts.
   */
  const parts = version.split('.',);
  return (parts.length === VERSION_PART_COUNT) && parts.every(function plain(part: string,): boolean {
    return isPlainNumber(part,);
  },);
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
