import { constants, } from 'node:fs';
import { access, } from 'node:fs/promises';
import {
  posix,
  resolve,
  win32,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

import { RealGitNotFoundError, } from './error.ts';
import {
  commonGitPathsForPlatform,
  environmentValue,
} from './platform-paths.ts';
import { resolveCachedRealGit, } from './resolution-cache.ts';
import {
  GitCandidateFileTypeError,
  GitCandidateInspectionLimitError,
  isGitPolicySelfShim,
  SELF_SHIM_INSPECTION_KIBIBYTES,
} from './self-shim.ts';
import type { ResolveRealGitOptions, } from './types.ts';

//region Resolver state and candidate types

/**
 Logger root for real-Git executable resolution.
 */
const moduleLogger = tagged({ tag: 'git-executable', },);

/**
 Default Windows executable extensions in shell lookup order.
 */
const DEFAULT_WINDOWS_PATH_EXTENSIONS = '.COM;.EXE;.BAT;.CMD';

/**
 Inputs for constructing ordered executable candidate sequence.
 */
type BuildCandidateSequenceOptions = {
  /**
   PATH-like directory sequence.
   */
  readonly pathEnv: string;
  /**
   Runtime platform controlling executable names and path identity.
   */
  readonly platform: NodeJS.Platform;
  /**
   Windows executable extensions in shell lookup order.
   */
  readonly pathExtensions: string;
  /**
   Working directory used for relative PATH entries.
   */
  readonly cwd: string;
  /**
   Common paths promoted when PATH exposes them.
   */
  readonly commonGitPaths: readonly string[];
};

/**
 Ordered executable candidates and the subset promoted ahead of PATH order.
 */
type BuildCandidateSequenceResult = {
  /**
   Deduplicated absolute candidates in resolution order.
   */
  readonly candidates: readonly string[];
  /**
   Candidates promoted because PATH exposes them.
   */
  readonly promotedCandidates: readonly string[];
};

//endregion Resolver state and candidate types

//region Candidate construction

/**
 Produces platform-specific Git executable names in shell lookup order.
 
 @param platform - Runtime platform selecting bare name or PATHEXT variants.
 
 @param pathExtensions - Windows executable extensions in lookup order.
 
 @returns Candidate basenames in lookup order.
 
 @example
 ```ts
 executableNamesForPlatform({ platform: 'linux', pathExtensions: '' });
 // => ['git']
 ```
 */
function executableNamesForPlatform({
  platform,
  pathExtensions,
}: {
  readonly platform: NodeJS.Platform;
  readonly pathExtensions: string;
},): readonly string[] {
  if (platform !== 'win32')
    return ['git',];

  return pathExtensions
    .split(';',)
    .filter(function nonemptyExtension(extension,) {
      return extension.length > 0;
    },)
    .map(function gitExecutableName(extension,) {
      return `git${extension.startsWith('.') ? extension : `.${extension}`}`;
    },);
}

/**
 Produces platform-comparable path identity.
 
 @param candidatePath - Absolute candidate path.
 
 @param platform - Runtime platform controlling path case sensitivity.
 
 @returns Identity suitable for candidate lookup and deduplication.
 
 @example
 ```ts
 candidateIdentity({ candidatePath: 'C:\\Git\\git.EXE', platform: 'win32' });
 // => 'c:\\git\\git.exe'
 ```
 */
function candidateIdentity({
  candidatePath,
  platform,
}: {
  readonly candidatePath: string;
  readonly platform: NodeJS.Platform;
},): string {
  return platform === 'win32'
    ? candidatePath.toLowerCase()
    : candidatePath;
}

/**
 Constructs canonical common-path-first executable candidate sequence.
 
 Every PATH entry becomes an absolute candidate before cache identity is built.
 Preferred common paths are promoted only when PATH exposes matching candidates.
 
 @param pathEnv - PATH-like directory sequence.
 
 @param platform - Runtime platform controlling executable names and path identity.
 
 @param pathExtensions - Windows executable extensions in lookup order.
 
 @param cwd - Working directory used for relative PATH entries.
 
 @param commonGitPaths - Common paths promoted when PATH exposes them.
 
 @returns Deduplicated absolute candidates in resolution order,
 plus the candidates promoted ahead of PATH order.
 
 @example
 ```ts
 buildCandidateSequence({
   pathEnv: '/custom/bin:/usr/bin',
   platform: 'linux',
   pathExtensions: '',
   cwd: '/workspace',
   commonGitPaths: ['/usr/bin/git'],
 });
 // => {
 //   candidates: ['/usr/bin/git', '/custom/bin/git'],
 //   promotedCandidates: ['/usr/bin/git'],
 // }
 ```
 */
function buildCandidateSequence({
  pathEnv,
  platform,
  pathExtensions,
  cwd,
  commonGitPaths,
}: BuildCandidateSequenceOptions,): BuildCandidateSequenceResult {
  /**
   Platform-specific executable basenames in shell lookup order.
   */
  const executableNames = executableNamesForPlatform({
    platform,
    pathExtensions,
  },);
  /**
   Platform PATH delimiter,
   injectable through platform while filesystem resolution remains host-native.
   */
  const pathDelimiter = platform === 'win32'
    ? win32.delimiter
    : posix.delimiter;
  /**
   Absolute executable candidates derived from PATH directory order.
   */
  const pathCandidates = pathEnv
    .split(pathDelimiter,)
    .flatMap(function candidatesInDirectory(dir,) {
      return executableNames.map(function executableInDirectory(name,) {
        return resolve(
          cwd,
          dir,
          name,
        );
      },);
    },);
  /**
   Exact PATH candidate spelling indexed by platform-comparable identity.
   */
  const pathCandidateByIdentity = new Map(pathCandidates.map(function indexPathCandidate(
    pathCandidate,
  ) {
    return [
      candidateIdentity({
        candidatePath: pathCandidate,
        platform,
      },),
      pathCandidate,
    ];
  },),);
  /**
   Common candidates represented by exact spelling exposed through PATH.
   */
  const exposedCommonGitPaths = commonGitPaths.flatMap(function findExposedCommonPath(
    commonGitPath,
  ) {
    /**
     PATH candidate corresponding to current common path.
     */
    const exposedPath = pathCandidateByIdentity.get(candidateIdentity({
      candidatePath: commonGitPath,
      platform,
    },),);
    return exposedPath === undefined
      ? []
      : [exposedPath,];
  },);

  return {
    candidates: [...new Set([
      ...exposedCommonGitPaths,
      ...pathCandidates,
    ],),],
    promotedCandidates: exposedCommonGitPaths,
  };
}

//endregion Candidate construction

//region Candidate scanning and cache

/**
 Errno codes that mean no usable candidate stands at a path.
 */
const CANDIDATE_MISS_ERROR_CODES: ReadonlySet<string> = new Set([
  'ENOENT',
  'ENOTDIR',
],);

/**
 Errno codes that mean the filesystem refused a candidate's permission check.
 */
const ACCESS_DENIED_ERROR_CODES: ReadonlySet<string> = new Set([
  'EACCES',
  'EPERM',
],);

/**
 Reports candidate-unavailable filesystem outcomes that need no diagnostic.
 
 Rejections for a candidate's file shape carry their own diagnostics and are
 recorded by the scan before this check runs.
 
 @param error - Caught candidate failure.
 
 @returns Whether failure means the candidate is absent,
 or unreachable through a non-directory or a missing parent directory.
 
 @example
 ```ts
 isExpectedCandidateMiss(Object.assign(new Error('missing'), { code: 'ENOENT' }));
 // => true
 ```
 */
function isExpectedCandidateMiss(error: unknown,): boolean {
  return errorCodeIn({
    error,
    codes: CANDIDATE_MISS_ERROR_CODES,
  },);
}

/**
 Reports whether a candidate failed because executing it was denied.
 
 @param error - Caught candidate failure.
 
 @returns Whether the filesystem refused the execute permission check.
 
 @example
 ```ts
 isAccessDeniedCandidate(Object.assign(new Error('denied'), { code: 'EACCES' }));
 // => true
 ```
 */
function isAccessDeniedCandidate(error: unknown,): boolean {
  return errorCodeIn({
    error,
    codes: ACCESS_DENIED_ERROR_CODES,
  },);
}

/**
 Scans ordered candidates and returns first executable outside Git policy wrapper.
 
 @param candidates - Absolute candidates in common-path-first order.
 
 @param promotedCandidates - Candidates promoted ahead of PATH order.
 
 @returns First usable real-Git executable path.
 
 @throws {@link RealGitNotFoundError} when every candidate is unavailable or self-referential.
 
 @example
 ```ts
 await scanCandidateSequence({ candidates: ['/usr/bin/git'], promotedCandidates: [] });
 ```
 */
async function scanCandidateSequence({
  candidates,
  promotedCandidates,
}: {
  readonly candidates: readonly string[];
  readonly promotedCandidates: readonly string[];
},): Promise<string> {
  /**
   Function-tagged logger for candidate scan decisions.
   */
  const rl = tagged({
    tag: scanCandidateSequence.name,
    l: moduleLogger,
  },);
  /**
   Self-referential wrappers rejected before selected executable.
   */
  const skippedSelfShimPaths: string[] = [];
  /**
   Candidates rejected because the opened object is not a regular file.
   */
  const skippedNonRegularCandidatePaths: string[] = [];
  /**
   Non-native candidates rejected for exceeding the script inspection bound.
   */
  const skippedOversizedCandidatePaths: string[] = [];
  /**
   Candidates whose execute permission was denied.
   */
  const skippedAccessDeniedCandidatePaths: string[] = [];

  for (const candidate of candidates) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- first usable preferred candidate ends lookup
      await access(
        candidate,
        constants.X_OK,
      );
      // oxlint-disable-next-line no-await-in-loop -- self-shim classification must preserve candidate priority
      if (await isGitPolicySelfShim(candidate,)) {
        skippedSelfShimPaths.push(candidate,);
        continue;
      }

      /**
       Where the selected candidate came from in the scanned sequence.
       */
      const selectionOrigin = promotedCandidates.includes(candidate,)
        ? 'a promoted common platform path'
        : 'PATH order';

      rl.debug(
        `resolved real Git at ${candidate} from ${selectionOrigin}; `
          + `promoted common platform paths: ${String(promotedCandidates.length,)}; `
          + `self shims skipped: ${String(skippedSelfShimPaths.length,)}`,
      );
      return candidate;
    }
    catch (error: unknown) {
      if (error instanceof GitCandidateFileTypeError) {
        skippedNonRegularCandidatePaths.push(candidate,);
        rl.debug(`Git candidate at ${candidate} is not a regular file`,);
        continue;
      }

      if (error instanceof GitCandidateInspectionLimitError) {
        skippedOversizedCandidatePaths.push(candidate,);
        rl.debug(
          `Git candidate at ${candidate} is a non-native script larger than the `
            + `${String(SELF_SHIM_INSPECTION_KIBIBYTES,)} KiB inspection bound`,
        );
        continue;
      }

      if (isAccessDeniedCandidate(error,)) {
        skippedAccessDeniedCandidatePaths.push(candidate,);
        rl.warn(
          `Git candidate at ${candidate} cannot be executed: ${String(error,)}`,
        );
        continue;
      }

      if (!isExpectedCandidateMiss(error,)) {
        rl.debug(
          `Git candidate inspection failed at ${candidate}: ${String(error,)}`,
        );
      }
    }
  }

  rl.debug(
    `real Git resolution exhausted PATH candidates; `
      + `promoted common platform paths: ${String(promotedCandidates.length,)}; `
      + `self shims skipped: ${String(skippedSelfShimPaths.length,)}; `
      + `non-regular files skipped: ${String(skippedNonRegularCandidatePaths.length,)}; `
      + `oversized scripts skipped: ${String(skippedOversizedCandidatePaths.length,)}; `
      + `access-denied candidates skipped: ${String(skippedAccessDeniedCandidatePaths.length,)}`,
  );
  throw new RealGitNotFoundError({
    candidateCount: candidates.length,
    skippedSelfShimCount: skippedSelfShimPaths.length,
    skippedNonRegularCandidatePaths,
    skippedOversizedCandidatePaths,
    skippedAccessDeniedCandidatePaths,
  },);
}

/**
 Resolves native Git executable without re-entering workspace Git policy wrapper.
 
 Common platform locations win only when PATH exposes them.
 Remaining candidates preserve PATH and Windows PATHEXT order.
 Successful equal calls share process-lifetime result;
 rejected lookups are removed so later calls retry.
 
 @param options - Optional environment and disposable-fixture lookup inputs.
 
 @returns Absolute path to selected real-Git executable.
 
 @throws {@link RealGitNotFoundError} when no usable candidate is exposed.
 
 @example
 ```ts
 const gitPath = await resolveRealGit();
 // => '/usr/bin/git'
 ```
 */
export async function resolveRealGit(options: ResolveRealGitOptions = {},): Promise<string> {
  /**
   Runtime platform controlling executable and path semantics.
   */
  const platform = options.platform ?? process.platform;
  /**
   Environment supplying process defaults and platform installation roots.
   */
  const environment = options.environment ?? process.env;
  /**
   PATH value read from the supplied environment for the runtime platform.
   */
  const environmentPath = environmentValue({
    platform,
    environment,
    name: 'PATH',
  },);
  /**
   Effective PATH-like directory sequence.
   */
  const pathEnv = options.pathEnv
    ?? ((typeof environmentPath) === 'symbol' ? '' : environmentPath);
  /**
   PATHEXT value read from the supplied environment for the runtime platform.
   */
  const environmentPathExtensions = environmentValue({
    platform,
    environment,
    name: 'PATHEXT',
  },);
  /**
   Effective Windows executable extension order.
   */
  const pathExtensions = options.pathExtensions
    ?? ((typeof environmentPathExtensions) === 'symbol'
      ? DEFAULT_WINDOWS_PATH_EXTENSIONS
      : environmentPathExtensions);
  /**
   Working directory used to absolutize PATH entries.
   */
  const cwd = options.cwd ?? process.cwd();
  /**
   Preferred common paths for canonical common-platform-path priority.
   */
  const commonGitPaths = options.commonGitPaths ?? commonGitPathsForPlatform({
    platform,
    environment,
  },);
  /**
   Effective absolute candidate sequence and the promoted common candidates,
   together the memoization identity source.
   */
  const {
    candidates,
    promotedCandidates,
  } = buildCandidateSequence({
    pathEnv,
    platform,
    pathExtensions,
    cwd,
    commonGitPaths,
  },);
  /**
   Stable identity preserving effective candidate order and spelling.
   */
  const cacheKey = JSON.stringify(candidates,);
  return await resolveCachedRealGit({
    cacheKey,
    resolve: async function scanEffectiveCandidates(): Promise<string> {
      return await scanCandidateSequence({
        candidates,
        promotedCandidates,
      },);
    },
  },);
}

//endregion Candidate scanning and cache
