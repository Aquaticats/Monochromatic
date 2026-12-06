/**
 Which platforms a dry-run dispatch of `.github/workflows/music-player-release.yml` builds, and which of the workflow's
 jobs that selection starts.

 The owner's decision of 2026-12-06 (`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
 round two, "Touched only") is the rule this module encodes: a branch proof run takes a list of platforms and builds only
 those, a real release from `main` builds every one, and a change to something every platform's build reads builds every
 one too, because a proof run that skipped a platform the change reaches proves nothing about it.

 A change to a path this module does not know is never read as "no platform": it is reported, so a reader sees that the
 selection rested on a list this module has never been taught about. The list of shared inputs and the list of paths each
 platform reads are data here rather than in the workflow, so a test can pin them
 (`music-player-release-selection.unit.test.ts`).

 @module
 */

import {
  alpineTestLegs,
  desktopLegs,
  type DesktopLeg,
  type MuslLeg,
  muslLegs,
  PLATFORMS,
  type Platform,
  type PlatformFamily,
  platformsOf,
  releaseFilesOf,
  type WindowsTestLeg,
  windowsTestLegs,
} from './music-player-release-platforms.ts';

//region What a change touches

/**
 A file whose change every platform's build reads.

 {@link match} says how {@link path} is compared with a changed path, because the three kinds of entry this list needs
 look nothing alike: one exact file, one folder's contents, and one file name wherever it sits in the tree.
 */
export type SharedInput = {
  /**
   Path, folder or file name this entry covers, relative to the repository root.
   */
  readonly path: string;
  /**
   How a changed path is compared with {@link path}.
   */
  readonly match: 'path' | 'folder' | 'name';
  /**
   What every platform's build reads there, in the words a run's log prints.
   */
  readonly reason: string;
};

/**
 Every file whose change makes a dry run build all platforms.

 These are the inputs every job installs from or reads before it starts a build of its own.
 */
export const SHARED_INPUTS: readonly SharedInput[] = [
  {
    path: 'toolchain.lock.json',
    match: 'path',
    reason: 'the pinned Rust, Node and pnpm versions every job installs',
  },
  {
    path: 'Cargo.lock',
    match: 'name',
    reason: 'a Rust dependency lock file, which every Rust build of this repository resolves its versions from',
  },
  {
    path: 'pnpm-lock.yaml',
    match: 'path',
    reason: 'the installed JavaScript packages every job that runs a task resolves',
  },
  {
    path: 'pnpm-workspace.yaml',
    match: 'path',
    reason: 'the workspace every job that installs JavaScript packages resolves',
  },
  {
    path: 'package.json',
    match: 'path',
    reason: 'the root manifest every job that installs JavaScript packages resolves',
  },
  {
    path: 'rust-catalog.toml',
    match: 'path',
    reason: 'the dependency versions every Rust build resolves',
  },
  {
    path: '.cargo/',
    match: 'folder',
    reason: 'the cargo settings every Rust build reads',
  },
  {
    path: '.github/workflows/music-player-release.yml',
    match: 'path',
    reason: 'this workflow, which decides every job of the run',
  },
  {
    path: '.github/actions/',
    match: 'folder',
    reason: 'the composite actions every job sets up with',
  },
  {
    path: 'package/monorepo-task/',
    match: 'folder',
    reason: "the task CLI every job runs this repository's tasks with",
  },
];

/**
 Paths the glibc desktop builds and the Windows tests read.
 */
const DESKTOP_INPUTS: readonly string[] = [
  'package/music-player/desktop-app/',
  'package/music-player/truepeak-core/',
];

/**
 Paths the Alpine platforms read: the desktop program, the shared core, and the nested compositor its container test
 starts the program inside.
 */
const ALPINE_INPUTS: readonly string[] = [
  ...DESKTOP_INPUTS,
  'package/nested-wayland-session/',
];

/**
 Paths the Android build reads.
 */
const ANDROID_INPUTS: readonly string[] = [
  'package/music-player/android-app/',
  'package/music-player/truepeak-core/',
];

/**
 The path prefixes whose change each platform's build or test reads.

 A selection is the caller's to make, so a change here does not add a platform to it: it is reported as a platform the
 change reaches that the run does not build.
 */
export const PLATFORM_INPUTS: Readonly<Record<string, readonly string[]>> = {
  'linux-x64': DESKTOP_INPUTS,
  'linux-arm64': DESKTOP_INPUTS,
  'macos-arm64': DESKTOP_INPUTS,
  'windows-x64': DESKTOP_INPUTS,
  'windows-x64-gnu': DESKTOP_INPUTS,
  'windows-arm64': DESKTOP_INPUTS,
  'linux-musl-x64': ALPINE_INPUTS,
  'linux-musl-arm64': ALPINE_INPUTS,
  android: ANDROID_INPUTS,
};

//endregion What a change touches

//region The jobs a selection starts

/**
 One job of the release workflow, and the platforms that make it run.
 */
export type ReleaseJob = {
  /**
   Job identifier in the workflow file.
   */
  readonly id: string;
  /**
   Which platforms the job builds, packages, notices or tests.
   */
  readonly covers: (platform: Platform,) => boolean;
};

/**
 Whether a platform is one of the two desktop families, whose builds embed the desktop notices.

 @param platform - A platform record

 @returns true for a glibc or Alpine desktop platform

 @example
 ```ts
 const writesNotices = isDesktopLike(platform,);
 ```
 */
function isDesktopLike(platform: Platform,): boolean {
  return (platform.family === 'desktop') || (platform.family === 'musl');
}

/**
 Whether a platform's family is the one asked for.

 @param family - Family to test

 @returns a test for the platform records of that family

 @example
 ```ts
 const isMusl = isFamily('musl',);
 ```
 */
function isFamily(family: PlatformFamily,): (platform: Platform,) => boolean {
  return function sameFamily(platform: Platform,): boolean {
    return platform.family === family;
  };
}

/**
 Whether the platform's own Windows test job runs for it.

 @param platform - A platform record

 @returns true for the three Windows platforms

 @example
 ```ts
 const tests = testsOnWindows(platform,);
 ```
 */
function testsOnWindows(platform: Platform,): boolean {
  return (platform.family === 'desktop') && (platform.windowsTest !== undefined);
}

/**
 Every job whose runners a platform selection decides.

 The Android job has no matrix of its own, so it is here too: its runner is skipped by the same rule.
 */
export const RELEASE_JOBS: readonly ReleaseJob[] = [
  {
    id: 'notices',
    covers: isDesktopLike,
  },
  {
    id: 'build-desktop',
    covers: isFamily('desktop',),
  },
  {
    id: 'build-desktop-musl',
    covers: isFamily('musl',),
  },
  {
    id: 'build-android',
    covers: isFamily('android',),
  },
  {
    id: 'test-alpine',
    covers: isFamily('musl',),
  },
  {
    id: 'test-windows',
    covers: testsOnWindows,
  },
];

//endregion The jobs a selection starts

//region The request

/**
 The word a dispatch uses for every platform.
 */
export const EVERY_PLATFORM_REQUEST = 'all';

/**
 A request this module refuses, with the message the step prints.

 The message names the input, what was wrong with it and what to send instead, because the person reading it is at
 `gh workflow run` and cannot see this file.
 */
export class ReleasePlatformRequestError extends Error {
  /**
   Creates the refusal.

   @param message - The whole sentence the step prints, without the `::error::` command
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ReleasePlatformRequestError';
  }
}

/**
 The identifiers a request names, or a refusal naming what to send.

 @param text - The `platforms` dispatch input: `all`, or platform names separated by commas

 @returns the identifiers the request names, without repeats, in the order they were written

 @throws {@link ReleasePlatformRequestError} When the input is empty, names a platform this workflow does not build, or
   mixes `all` with other names

 @example
 ```ts
 const ids = parseRequest('linux-x64, windows-arm64',);
 ```
 */
export function parseRequest(text: string,): readonly string[] {
  /**
   The known names, in the order the refusal lists them.
   */
  const known = PLATFORMS.map(function idOf(platform: Platform,): string {
    return platform.id;
  },);
  /**
   The words the input holds, without the spacing a person leaves around commas.
   */
  const words = text.split(',',)
    .map(function trimmed(word: string,): string {
      return word.trim()
        .toLowerCase();
    },)
    .filter(function notEmpty(word: string,): boolean {
      return word !== '';
    },);
  if (words.length === 0) {
    throw new ReleasePlatformRequestError(
      `The platforms input is empty. Name at least one platform, or "all": ${
       known.join(', ')}`,
    );
  }
  if (words.includes(EVERY_PLATFORM_REQUEST,)) {
    if (words.length > 1) {
      throw new ReleasePlatformRequestError(
        `The platforms input mixes "all" with other names. Send "all" alone, or a list of platform names: ${
         known.join(', ')}`,
      );
    }
    return known;
  }
  /**
   The first word this workflow does not build.
   */
  const unknown = words.find(function notKnown(word: string,): boolean {
    return !known.includes(word,);
  },);
  if (unknown !== undefined) {
    throw new ReleasePlatformRequestError(
      `The platforms input names "${unknown}", which this workflow does not build. It builds: ${
       known.join(', ')
       }; send "all" for every one.`,
    );
  }
  return [...new Set(words,),];
}

//endregion The request

//region The decision

/**
 A shared input a change touched, with the reason a run prints for it.
 */
export type Widening = {
  /**
   The shared input's path, folder or file name.
   */
  readonly path: string;
  /**
   What every platform's build reads there.
   */
  readonly reason: string;
  /**
   The changed paths that touched it.
   */
  readonly matched: readonly string[];
};

/**
 The runner a matrix leg names when its job's platforms are all unselected.

 GitHub reads every job's matrix while it reads the workflow, and refuses a matrix with no legs before the job's own
 condition skips it, so a skipped matrix job still carries one leg that never runs: its condition is false on every
 value this leg adds. Should that condition ever be lost, the leg fails at once rather than building anything.
 */
export const UNUSED_LEG_RUNNER = 'ubuntu-24.04';

/**
 A leg of a job matrix, or the leg of a job whose platforms are all unselected.
 */
export type MatrixLeg =
  | DesktopLeg
    | MuslLeg
    | WindowsTestLeg
    | { readonly runner: string };

/**
 What a run builds, and why.

 This is the record the workflow keeps as its `detect` job outputs, so the jobs that check and publish the assets decide
 from the same plan the builds were started from.
 */
export type ReleasePlan = {
  /**
   The product version, as the `detect` job read it.
   */
  readonly version: string;
  /**
   Whether the run only proves the release, which is the only case a subset is allowed in.
   */
  readonly dryRun: boolean;
  /**
   Whether the run is on `main`, whose tree a real release publishes and which therefore builds every platform.
   */
  readonly onMain: boolean;
  /**
   The identifiers the request named.
   */
  readonly requested: readonly string[];
  /**
   The identifiers this run builds.
   */
  readonly selected: readonly string[];
  /**
   The shared inputs that widened the selection to every platform; empty when the selection is the request.
   */
  readonly widenedBy: readonly Widening[];
  /**
   Platforms the change touches that this run does not build.
   */
  readonly notBuilt: readonly string[];
  /**
   Changed paths that no platform's build and no shared input is known to cover.
   */
  readonly unclaimed: readonly string[];
  /**
   The matrix of each job that has one.
   */
  readonly matrices: {
    readonly desktop: readonly MatrixLeg[];
    readonly musl: readonly MatrixLeg[];
    readonly alpineTest: readonly MatrixLeg[];
    readonly windowsTest: readonly MatrixLeg[];
  };
  /**
   Whether each job runs, which is the `if` condition of every job this selection decides.
   */
  readonly jobs: Readonly<Record<string, boolean>>;
  /**
   Every file the release of this selection holds.
   */
  readonly releaseFiles: readonly string[];
};

/**
 The platforms a change reaches, in platform order.

 @param changedPaths - Every path the run's ref changed against `main`

 @returns the identifiers of the platforms whose build or test reads one of them

 @example
 ```ts
 const reached = platformsTouchedBy(['package/music-player/desktop-app/src/main.rs',],);
 ```
 */
export function platformsTouchedBy(changedPaths: readonly string[],): readonly string[] {
  return PLATFORMS.filter(function readsOne(platform: Platform,): boolean {
    /**
     The prefixes this platform's build and test read.
     */
    const prefixes = PLATFORM_INPUTS[platform.id] ?? [];
    return changedPaths.some(function underPrefix(path: string,): boolean {
      return prefixes.some(function matches(prefix: string,): boolean {
        return path.startsWith(prefix,);
      },);
    },);
  },)
    .map(function idOf(platform: Platform,): string {
      return platform.id;
    },);
}

/**
 The shared inputs a change touched, in {@link SHARED_INPUTS} order.

 @param changedPaths - Every path the run's ref changed against `main`

 @returns the entries that cover one of them

 @example
 ```ts
 const shared = sharedInputsTouchedBy(['toolchain.lock.json',],);
 ```
 */
export function sharedInputsTouchedBy(changedPaths: readonly string[],): readonly SharedInput[] {
  return SHARED_INPUTS.filter(function coversOne(input: SharedInput,): boolean {
    return changedPaths.some(function matches(path: string,): boolean {
      return coversPath({
        input,
        path,
      },);
    },);
  },);
}

/**
 Whether one shared input covers one changed path.

 @param input - One shared input's entry
 
 @param path - One changed path

 @returns true when a change there reaches every platform's build

 @example
 ```ts
 const reaches = coversPath({ input: SHARED_INPUTS[0], path: 'toolchain.lock.json', },);
 ```
 */
export function coversPath(
  {
    input,
    path,
  }: {
    readonly input: SharedInput;
    readonly path: string;
  },
): boolean {
  if (input.match === 'folder')
    return path.startsWith(input.path,);
  if (input.match === 'name')
    return path.split('/',)
      .at(-1,)
      === input.path;
  return path === input.path;
}

/**
 The shared inputs a change touched, each with the paths that touched it.

 @param changedPaths - Every path the run's ref changed against `main`

 @returns one widening per touched input, in {@link SHARED_INPUTS} order

 @example
 ```ts
 const widenedBy = wideningsOf(['toolchain.lock.json',],);
 ```
 */
export function wideningsOf(changedPaths: readonly string[],): readonly Widening[] {
  return sharedInputsTouchedBy(changedPaths,)
    .map(function wideningOf(input: SharedInput,): Widening {
      return {
        path: input.path,
        reason: input.reason,
        matched: changedPaths.filter(function matches(path: string,): boolean {
          return coversPath({
            input,
            path,
          },);
        },),
      };
    },);
}

/**
 Whether a changed path is one no platform's build and no shared input is known to cover.

 @param path - One changed path

 @returns true when this module has nothing to say about it

 @example
 ```ts
 const unknown = unclaimedPath('doc/decision/music-player-releases.md',);
 ```
 */
function unclaimedPath(path: string,): boolean {
  return (sharedInputsTouchedBy([path,],)
    .length
    === 0)
    && (platformsTouchedBy([path,],)
      .length
      === 0);
}

/**
 The legs of a job, or the one leg a skipped job carries.

 @param legs - The legs the selection produced

 @returns the legs, never empty

 @example
 ```ts
 const matrix = legsOrPlaceholder([],);
 ```
 */
function legsOrPlaceholder(legs: readonly MatrixLeg[],): readonly MatrixLeg[] {
  return (legs.length > 0) ? legs : [{ runner: UNUSED_LEG_RUNNER, },];
}

/**
 Every platform identifier, in the order the release lists them.
 */
const EVERY_PLATFORM: readonly string[] = PLATFORMS.map(function idOf(platform: Platform,): string {
  return platform.id;
},);

/**
 Decides what a run builds.

 @param request - The platform identifiers the dispatch named
 
 @param dryRun - Whether the run only proves the release
 
 @param onMain - Whether the run is on `main`, whose tree a release publishes
 
 @param changedPaths - Every path the run's ref changed against `main`
 
 @param version - The product version, which every release file name carries

 @returns the plan every later job reads

 @throws {@link ReleasePlatformRequestError} When a real release is asked for a subset

 @example
 ```ts
 const plan = decide({ request: ['linux-x64',], dryRun: true, onMain: false, changedPaths: [], version: '0.1.15', },);
 ```
 */
export function decide(
  {
    request,
    dryRun,
    onMain,
    changedPaths,
    version,
  }: {
    readonly request: readonly string[];
    readonly dryRun: boolean;
    readonly onMain: boolean;
    readonly changedPaths: readonly string[];
    readonly version: string;
  },
): ReleasePlan {
  if ((!dryRun) && (request.length !== EVERY_PLATFORM.length))
    throw new ReleasePlatformRequestError(
      'A real release builds every platform, and this run was asked for '
        + `${String(request.length,)} of ${String(EVERY_PLATFORM.length,)}: ${request.join(', ')}. `
        + 'Dispatch it with dry-run false and no platforms input, or prove a subset with dry-run true.',
    );
  /**
   The shared inputs that reach every platform, which matter only for a branch's proof run.
   */
  const widenedBy = (dryRun && (!onMain)) ? wideningsOf(changedPaths,) : [];
  /**
   Every platform, when the run publishes or rehearses `main`, and when a shared input reaches all of them; the request
   itself otherwise.
   */
  const selected = (widenedBy.length > 0) || (!dryRun)
    || onMain ? EVERY_PLATFORM : request;
  /**
   The platforms this run builds, as records.
   */
  const chosen = platformsOf(selected,);
  return {
    version,
    dryRun,
    onMain,
    requested: request,
    selected,
    widenedBy,
    notBuilt: platformsTouchedBy(changedPaths,)
      .filter(function unselected(id: string,): boolean {
        return !selected.includes(id,);
      },),
    unclaimed: changedPaths.filter(unclaimedPath,),
    matrices: {
      desktop: legsOrPlaceholder(desktopLegs(chosen,),),
      musl: legsOrPlaceholder(muslLegs(chosen,),),
      alpineTest: legsOrPlaceholder(alpineTestLegs(chosen,),),
      windowsTest: legsOrPlaceholder(windowsTestLegs(chosen,),),
    },
    jobs: Object.fromEntries(RELEASE_JOBS.map(function runsOf(job: ReleaseJob,) {
      return [
        job.id,
        chosen.some(function coveredBy(platform: Platform,): boolean {
          return job.covers(platform,);
        },),
      ];
    },),),
    releaseFiles: releaseFilesOf({
      platforms: chosen,
      version,
    },),
  };
}

//endregion The decision
