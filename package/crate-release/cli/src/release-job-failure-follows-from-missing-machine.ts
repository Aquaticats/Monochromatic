/**
 Tells whether a release job's failure follows from a build job that GitHub gave no machine, and reads the missing
 archive's name out of the release job's own annotation.

 The release action refuses with `The archive <name> is missing from <folder>, so the release is not made. Its build job
 failed or uploaded nothing; run the failed jobs again.` when one of its expected archives did not arrive. That
 sentence alone does not say whether the build failed or never got a machine; the caller checks that the archive belongs
 to a job of the same run that GitHub cancelled with no step and the no-machine annotation.

 @module
 */

import {
  archiveExtensionOfTargetMarker,
  gzipArchiveExtension,
  releaseArchiveMissingAnnotationMarker,
  releaseArchiveMissingAnnotationPrefix,
  releaseArchiveMissingAnnotationSuffix,
  sourcePackageExtension,
  sourcePackageTarget,
  zipArchiveExtension,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { isReleaseVersion } from './version.ts';

/**
 Prefix of a build job's name, as `.github/workflows/cargo-publish.yml` writes it before its matrix values.
 */
const buildBinaryJobNamePrefix = 'build-binary (';

/**
 Separator between the crate and target of a build job's name.
 */
const buildJobNameSeparator = ', ';

/**
 Closing character of a build job's name.
 */
const jobNameClosingParenthesis = ')';

/**
 Starts of the names of the release jobs of `.github/workflows/cargo-publish.yml`, which both run the release action
 whose missing-archive annotation this module reads.
 */
const releaseJobNamePrefixes: readonly string[] = [
  'create-release (',
  'create-release-alpha (',
  'create-release-alpha-tested ('
];

/**
 Crate and target a build job's name carries.
 */
type BuildJobFacts = {
  readonly crate: string;
  readonly target: string;
};

/**
 Say whether a job name is one of the release jobs that run the release action.

 @param jobName - job name as GitHub reports it

 @returns true for `create-release (<crate>)`, `create-release-alpha (<crate>)` and `create-release-alpha-tested (<crate>)`

 @example
 ```ts
 isReleaseJobName('create-release-alpha (monochromatic-chromapm)');
 ```
 */
export function isReleaseJobName(jobName: string): boolean {
  return releaseJobNamePrefixes.some(function startsWith(prefix) {
    return jobName.startsWith(prefix) && jobName.endsWith(jobNameClosingParenthesis);
  });
}

/**
 Read the crate and target out of a build job's name.

 @param jobName - job name as GitHub reports it

 @returns the crate and target, or a miss when the name is no build job's

 @example
 ```ts
 buildJobFactsOf('build-binary (monochromatic-chromapm, aarch64-apple-darwin)');
 ```
 */
function buildJobFactsOf(jobName: string): Lookup<BuildJobFacts> {
  if ((!jobName.startsWith(buildBinaryJobNamePrefix))
    || (!jobName.endsWith(jobNameClosingParenthesis)))
    return missingValue('The job name is no build-binary job name.');
  /**
   Text inside the parentheses.
   */
  const inside = jobName.slice(
    buildBinaryJobNamePrefix.length,
    jobName.length - jobNameClosingParenthesis.length,
  );
  /**
   Position of the separator between the crate and target.
   */
  const separator = inside.indexOf(buildJobNameSeparator);
  if (separator <= 0)
    return missingValue('The job name holds no crate and target.');
  /**
   Text before the separator.
   */
  const crate = inside.slice(
    0,
    separator,
  );
  /**
   Text after the separator.
   */
  const target = inside.slice(separator + buildJobNameSeparator.length);
  if ((target === '') || target.includes(buildJobNameSeparator))
    return missingValue('The job name holds no single target.');
  return foundValue({
    crate,
    target
  });
}

/**
 Read the name of the archive a release job's annotation says is missing.

 @param message - annotation message as GitHub reports it

 @returns the archive's name, or a miss when the message is not the release action's missing-archive refusal

 @example
 ```ts
 missingArchiveFromAnnotation('The archive a-1.0.0-x86_64-unknown-linux-gnu.tar.gz is missing from /assets, so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.');
 ```
 */
export function missingArchiveFromAnnotation(message: string): Lookup<string> {
  if ((!message.startsWith(releaseArchiveMissingAnnotationPrefix))
    || (!message.endsWith(releaseArchiveMissingAnnotationSuffix)))
    return missingValue('The annotation is no missing-archive refusal.');
  /**
   Text between the prefix and the suffix, which names the archive and the folder.
   */
  const body = message.slice(
    releaseArchiveMissingAnnotationPrefix.length,
    message.length - releaseArchiveMissingAnnotationSuffix.length,
  );
  // The folder may hold the marker words, so the first one separates the archive's name from the folder.
  /**
   Position of the marker between the archive's name and the folder.
   */
  const markerAt = body.indexOf(releaseArchiveMissingAnnotationMarker);
  if (markerAt <= 0)
    return missingValue('The annotation names no archive before the folder.');
  /**
   Name of the archive before the marker.
   */
  const archive = body.slice(
    0,
    markerAt,
  );
  return archive === '' ? missingValue('The annotation names no archive.') : foundValue(archive);
}

/**
 Say whether an archive named by a release job is the one a build job produces.

 @param archive - name of the missing archive

 @param jobName - name of the build job whose archive it should be

 @returns true when the job builds that archive of its crate and target, with a release version between them

 @example
 ```ts
 archiveBelongsToBuildJob({ archive: 'a-1.0.0-x86_64-unknown-linux-gnu.tar.gz', jobName: 'build-binary (a, x86_64-unknown-linux-gnu)' });
 ```
 */
export function archiveBelongsToBuildJob({
  archive,
  jobName,
}: {
  readonly archive: string;
  readonly jobName: string;
}): boolean {
  /**
   Crate and target of the build job.
   */
  const factsLookup = buildJobFactsOf(jobName);
  if (!factsLookup.found)
    return false;
  /**
   Crate and target of the build job.
   */
  const {
    crate,
    target,
  } = factsLookup.value;
  /**
   Start of the archive's name: the job's crate and a hyphen.
   */
  const nameStart = `${crate}-`;
  if (!archive.startsWith(nameStart))
    return false;
  /**
   Read the version out of the archive's name, given its extension suffix.

   @param suffix - end of the archive's name after the version

   @returns the text between the crate and the suffix
   */
  function versionBefore(suffix: string): string {
    return archive.slice(
      nameStart.length,
      archive.length - suffix.length,
    );
  }
  if (target === sourcePackageTarget) {
    if (!archive.endsWith(sourcePackageExtension))
      return false;
    return isReleaseVersion(versionBefore(sourcePackageExtension));
  }
  /**
   Extension the archive of this target has.
   */
  const extension = target.includes(archiveExtensionOfTargetMarker)
    ? zipArchiveExtension
    : gzipArchiveExtension;
  /**
   End of the archive's name: the target and its extension.
   */
  const targetSuffix = `-${target}${extension}`;
  if (!archive.endsWith(targetSuffix))
    return false;
  return isReleaseVersion(versionBefore(targetSuffix));
}
