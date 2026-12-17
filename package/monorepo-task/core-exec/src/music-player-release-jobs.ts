/**
 The music-player release workflow's jobs and the platform records each one covers.

 @module
 */

import type { Platform, } from './music-player-release-platforms.ts';
import {
  isDesktopLike,
  isFamily,
  testsOnWindows,
} from './music-player-release-job-matchers.ts';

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
