import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { recordedReleaseFailedOnMissingArchiveAnnotations } from './fixture/recorded-run-answers.ts';
import {
  archiveBelongsToBuildJob,
  missingArchiveFromAnnotation,
} from './release-job-failure-follows-from-missing-machine.ts';

/**
 Annotation of the release job of run 52088047303, attempt 1, on `monochromatic-chromapm` 0.3.0-alpha.17.
 */
const recordedAnnotations = recordedReleaseFailedOnMissingArchiveAnnotations as Readonly<
  Record<string, readonly Readonly<Record<string, unknown>>[]>
>;
const releaseJobAnnotations = recordedAnnotations['161070762581'] ?? [];

/**
 The recorded missing-archive annotation's message, or the empty text when the fixture lacks it.
 */
const recordedMissingArchiveMessage = releaseJobAnnotations
  .map(function messageOf(annotation) {
    return annotation.message;
  })
  .find(function namesAnArchive(message) {
    return (typeof message) === 'string' && message.startsWith('The archive ');
  }) as string | undefined ?? '';

/**
 Archive of the recorded annotation.
 */
const recordedArchive = 'monochromatic-chromapm-0.3.0-alpha.17-aarch64-apple-darwin.tar.gz';

await describe({
  name: '',
  children: [
    describe({
      name: missingArchiveFromAnnotation.name,
      children: [
        it({
          name: 'reads the archive name from the recorded annotation of the release job',
          fn: () => {
            expect(missingArchiveFromAnnotation(recordedMissingArchiveMessage)).toBe(recordedArchive);
          },
        }),
        ...[
          { label: 'the message is another refusal', message: 'Something else failed.' },
          { label: 'the message lacks the prefix', message: recordedMissingArchiveMessage.replace('The archive ', '') },
          { label: 'the message lacks the suffix', message: recordedMissingArchiveMessage.replace(', so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.', '') },
          { label: 'the message lacks the marker', message: recordedMissingArchiveMessage.replace(' is missing from ', ' lacks ') },
          { label: 'the message names no archive', message: recordedMissingArchiveMessage.replace(recordedArchive, '') },
        ].map(function notMissingArchive({ label, message }) {
          return it({
            name: `reads no archive when ${label}`,
            fn: () => {
              expect(missingArchiveFromAnnotation(message)).toBeUndefined();
            },
          });
        }),
      ],
    }),
    describe({
      name: archiveBelongsToBuildJob.name,
      children: [
        ...[
          {
            label: 'the tar.gz archive of a build job',
            archive: recordedArchive,
            jobName: 'build-binary (monochromatic-chromapm, aarch64-apple-darwin)'
          },
          {
            label: 'the zip archive of a Windows build job',
            archive: 'monochromatic-chromapm-0.3.0-alpha.17-x86_64-pc-windows-msvc.zip',
            jobName: 'build-binary (monochromatic-chromapm, x86_64-pc-windows-msvc)'
          },
          {
            label: 'the source package of a library build job',
            archive: 'monochromatic-jsonc-edit-0.1.3.crate',
            jobName: 'build-binary (monochromatic-jsonc-edit, source)'
          },
        ].map(function belongs({ label, archive, jobName }) {
          return it({
            name: `accepts ${label}`,
            fn: () => {
              expect(archiveBelongsToBuildJob({
                archive,
                jobName
              })).toBe(true);
            },
          });
        }),
        ...[
          {
            label: 'the target is another one',
            archive: 'monochromatic-chromapm-0.3.0-alpha.17-x86_64-unknown-linux-gnu.tar.gz',
            jobName: 'build-binary (monochromatic-chromapm, aarch64-apple-darwin)'
          },
          {
            label: 'the crate is only the start of a longer crate name',
            archive: 'monochromatic-file-enforcer-cli-0.1.0-x86_64-unknown-linux-gnu.tar.gz',
            jobName: 'build-binary (monochromatic-file-enforcer, x86_64-unknown-linux-gnu)'
          },
          {
            label: 'the text between crate and target is no release version',
            archive: 'monochromatic-chromapm-latest-aarch64-apple-darwin.tar.gz',
            jobName: 'build-binary (monochromatic-chromapm, aarch64-apple-darwin)'
          },
          {
            label: 'the job is no build job',
            archive: recordedArchive,
            jobName: 'create-release-alpha (monochromatic-chromapm)'
          },
        ].map(function belongsNot({ label, archive, jobName }) {
          return it({
            name: `refuses when ${label}`,
            fn: () => {
              expect(archiveBelongsToBuildJob({
                archive,
                jobName
              })).toBe(false);
            },
          });
        }),
      ],
    }),
  ],
});
