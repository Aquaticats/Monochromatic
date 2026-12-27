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
import { isReleaseVersion } from './version.ts';

/**
 Name of a build job of the publish workflow, as `.github/workflows/cargo-publish.yml` writes it:
 `build-binary (<crate>, <target>)`.
 */
const buildBinaryJobNamePattern = /^build-binary \(([^,]+), ([^)]+)\)$/u;

/**
 Crate and target a build job's name carries.
 */
type BuildJobFacts = {
  readonly crate: string;
  readonly target: string;
};

/**
 Read the crate and target out of a build job's name.

 @param jobName - job name as GitHub reports it

 @returns the crate and target, or undefined for a job of another name

 @example
 ```ts
 buildJobFactsOf('build-binary (monochromatic-chromapm, aarch64-apple-darwin)');
 ```
 */
function buildJobFactsOf(jobName: string): BuildJobFacts | undefined {
  /**
   Parts of the job name.
   */
  const match = buildBinaryJobNamePattern.exec(jobName);
  if (match === null)
    return undefined;
  /**
   Crate and target of the match.
   */
  const [, crate, target] = match;
  if ((crate === undefined) || (target === undefined) || (crate === '') || (target === ''))
    return undefined;
  return {
    crate,
    target
  };
}

/**
 Read the name of the archive a release job's annotation says is missing.

 @param message - annotation message as GitHub reports it

 @returns the archive's name, or undefined for a message that is not the release action's missing-archive refusal

 @example
 ```ts
 missingArchiveFromAnnotation('The archive a-1.0.0-x86_64-unknown-linux-gnu.tar.gz is missing from /assets, so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.');
 ```
 */
export function missingArchiveFromAnnotation(message: string): string | undefined {
  if ((!message.startsWith(releaseArchiveMissingAnnotationPrefix))
    || (!message.endsWith(releaseArchiveMissingAnnotationSuffix)))
    return undefined;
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
    return undefined;
  /**
   Name of the archive before the marker.
   */
  const archive = body.slice(
    0,
    markerAt,
  );
  return archive === '' ? undefined : archive;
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
  const facts = buildJobFactsOf(jobName);
  if (facts === undefined)
    return false;
  /**
   Start of the archive's name: the job's crate and a hyphen.
   */
  const nameStart = `${facts.crate}-`;
  if (!archive.startsWith(nameStart))
    return false;
  /**
   Read the version out of the archive's name, given its extension suffix.
   */
  function versionBefore(suffix: string): string {
    return archive.slice(
      nameStart.length,
      archive.length - suffix.length,
    );
  }
  if (facts.target === sourcePackageTarget) {
    if (!archive.endsWith(sourcePackageExtension))
      return false;
    return isReleaseVersion(versionBefore(sourcePackageExtension));
  }
  /**
   Extension the archive of this target has.
   */
  const extension = facts.target.includes(archiveExtensionOfTargetMarker)
    ? zipArchiveExtension
    : gzipArchiveExtension;
  /**
   End of the archive's name: the target and its extension.
   */
  const targetSuffix = `-${facts.target}${extension}`;
  if (!archive.endsWith(targetSuffix))
    return false;
  return isReleaseVersion(versionBefore(targetSuffix));
}
