/**
 The music-player release workflow's jobs and the platform records each one covers.

 @module
 */

import {
  LINUX_X64_PLATFORM_ID,
  type Platform,
} from './music-player-release-platforms.ts';
import {
  isDesktopLike,
  isFamily,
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

 The Flatpak and Android jobs have no matrix of their own, so they are here too: their runners are skipped by the same
 rule.
 */
export const RELEASE_JOBS: readonly ReleaseJob[] = [
  {
    id: 'build-linux-x64',
    covers: function isLinuxX64(platform: Platform,): boolean {
      return platform.id === LINUX_X64_PLATFORM_ID;
    },
  },
  {
    id: 'build-desktop',
    covers: function isOtherDesktop(platform: Platform,): boolean {
      return isDesktopLike(platform,) && (platform.id !== LINUX_X64_PLATFORM_ID);
    },
  },
  {
    id: 'build-flatpak',
    covers: isFamily('flatpak',),
  },
  {
    id: 'build-android',
    covers: isFamily('android',),
  },
];
