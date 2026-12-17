/**
 The platform predicates the music-player release jobs use to decide which platform records each job covers.

 @module
 */

import type {
  Platform,
  PlatformFamily,
} from './music-player-release-platforms.ts';

/**
 Whether a platform is one of the two desktop families, whose builds embed the desktop notices.

 @param platform - A platform record

 @returns true for a glibc or Alpine desktop platform

 @example
 ```ts
 const writesNotices = isDesktopLike(platform,);
 ```
 */
export function isDesktopLike(platform: Platform,): boolean {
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
export function isFamily(family: PlatformFamily,): (platform: Platform,) => boolean {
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
export function testsOnWindows(platform: Platform,): boolean {
  return (platform.family === 'desktop') && (platform.windowsTest !== undefined);
}
