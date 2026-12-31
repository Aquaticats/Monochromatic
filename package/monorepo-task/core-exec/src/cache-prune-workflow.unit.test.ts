/**
 Checks that the cache families the workflows write are the families `cache-prune.yml` prunes.

 The prune step takes its patterns from the `FAMILIES` list of `cache-prune-rules.ts` and keeps the newest entry
 of each captured family on each ref. A family whose key shape no pattern captures is never pruned, so its superseded
 entries stay until the seven-day idle rule or the ten-gigabyte cap evicts them.

 The key here is built the way the workflow builds it: the runner's operating system and architecture, then the
 SHA-256 hex digest `hashFiles` writes for the lock file. The digest's text is a stand-in for two lock file contents,
 never a captured repository digest.
 */

import { createHash, } from 'node:crypto';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { ANDROID_APP_GRADLE_FAMILIES, } from '../dist/final/node/ci-push-checks-android-app-testing.mjs';
import { familyOfKey, } from '../dist/final/node/testing-publish-and-cache-steps.mjs';

//region Building keys the way the workflow does

/**
 Computes the SHA-256 hex digest the workflow's `hashFiles` writes.

 @param contents - stand-in text for one lock file

 @returns the 64-character hexadecimal digest

 @example
 ```ts
 lockHash('current').length === 64;
 ```
 */
function lockHash(contents: string,): string {
  return createHash('sha256',)
    .update(contents,)
    .digest('hex',);
}

/**
 Builds a `music-player-notices-v1` key for one runner and lock file.

 @param options - the runner's operating system and architecture, and the lock file's stand-in contents

 @returns the cache key the notices job writes

 @example
 ```ts
 noticesKey({ os: 'Linux', arch: 'X64', contents: 'lock' });
 ```
 */
function noticesKey({
  os,
  arch,
  contents,
}: {
  readonly os: string;
  readonly arch: string;
  readonly contents: string;
}): string {
  return `music-player-notices-v1-${os}-${arch}-${lockHash(contents,)}`;
}

//endregion

await describe({
  name: 'cache-prune workflow families',
  children: [
    it({
      name: 'groups the ZFS restart tests\' build folders under one family for each operating system',
      fn: async () => {
        for (const digest of ['a', 'b',]) {
          expect(familyOfKey(`zfs-restart-cargo-Linux-${digest.repeat(64,)}`,),).toBe('zfs-restart-cargo-Linux',);
        }
      },
    },),
    it({
      name: 'keeps one desktop notification library for each compiler',
      fn: async () => {
        for (const compiler of ['1.103.0-nightly', '1.102.1',]) {
          for (const digest of ['a', 'b',]) {
            expect(familyOfKey(`desktop-notification-library-v1-Linux-X64-${compiler}-${digest.repeat(64,)}`,),)
              .toBe(`desktop-notification-library-v1-Linux-X64-${compiler}`,);
          }
        }
      },
    },),
    it({
      name: 'groups git-apt-packages-v1 keys under one family across Git, Ubuntu and image releases',
      fn: async () => {
        expect(familyOfKey(`git-apt-packages-v1-2.56.0-resolute-${'a'.repeat(64)}`,),).toBe('git-apt-packages-v1',);
        expect(familyOfKey(`git-apt-packages-v1-2.57.0-resolute-${'a'.repeat(64)}`,),).toBe('git-apt-packages-v1',);
        expect(familyOfKey(`git-apt-packages-v1-2.56.0-questing-${'a'.repeat(64)}`,),).toBe('git-apt-packages-v1',);
        expect(familyOfKey(`git-apt-packages-v1-2.56.0-resolute-${'b'.repeat(64)}`,),).toBe('git-apt-packages-v1',);
      },
    },),
    it({
      name: 'groups nested-compositor-v1 digests under one family for each runner operating system and architecture',
      fn: async () => {
        for (const runner of [
          { os: 'Linux', arch: 'X64', },
          { os: 'Linux', arch: 'ARM64', },
        ]) {
          /**
           One key of the nested compositor's cache family.
           */
          const current = `nested-compositor-v1-${runner.os}-${runner.arch}-${lockHash('current source digest',)}`;
          /**
           Another key of the same family.
           */
          const superseded = `nested-compositor-v1-${runner.os}-${runner.arch}-${lockHash('previous source digest',)}`;
          /**
           The family the prune keeps one entry of.
           */
          const expected = `nested-compositor-v1-${runner.os}-${runner.arch}`;
          expect(current,).not.toBe(superseded,);
          expect(familyOfKey(current,),).toBe(expected,);
          expect(familyOfKey(superseded,),).toBe(expected,);
        }
      },
    },),
    it({
      name: 'knows every family an Android leg keeps its Gradle results in',
      fn: async () => {
        for (const { family, } of ANDROID_APP_GRADLE_FAMILIES)
          expect(familyOfKey(`${family}-Linux-X64-${lockHash('entry names',)}`,),).toBe(`${family}-Linux-X64`,);
      },
    },),
    it({
      name: 'groups music-player-gradle-build-v1 entry-name digests under one family for each runner',
      fn: async () => {
        for (const runner of [
          { os: 'Linux', arch: 'X64', },
          { os: 'macOS', arch: 'ARM64', },
          { os: 'Windows', arch: 'X64', },
        ]) {
          /**
           One key of the Android app's Gradle build cache family.
           */
          const current = `music-player-gradle-build-v1-${runner.os}-${runner.arch}-${lockHash('current entry names',)}`;
          /**
           Another key of the same family.
           */
          const superseded = `music-player-gradle-build-v1-${runner.os}-${runner.arch}-${lockHash('previous entry names',)}`;
          /**
           The family the prune keeps one entry of.
           */
          const expected = `music-player-gradle-build-v1-${runner.os}-${runner.arch}`;
          expect(current,).not.toBe(superseded,);
          expect(familyOfKey(current,),).toBe(expected,);
          expect(familyOfKey(superseded,),).toBe(expected,);
          expect(familyOfKey(`music-player-gradle-v2-${runner.os}-${runner.arch}-${lockHash('downloads',)}`,),)
            .toBe(`music-player-gradle-v2-${runner.os}-${runner.arch}`,);
        }
      },
    },),
    it({
      name: 'groups two music-player-notices-v1 lock hashes under one family for each runner',
      fn: async () => {
        for (const runner of [
          { os: 'Linux', arch: 'X64', },
          { os: 'macOS', arch: 'ARM64', },
          { os: 'Windows', arch: 'X64', },
        ]) {
          const current = noticesKey({ ...runner, contents: 'current Cargo.lock', },);
          const superseded = noticesKey({ ...runner, contents: 'previous Cargo.lock', },);
          const expected = `music-player-notices-v1-${runner.os}-${runner.arch}`;
          expect(current,).not.toBe(superseded,);
          expect(familyOfKey(current,),).toBe(expected,);
          expect(familyOfKey(superseded,),).toBe(expected,);
        }
      },
    },),
  ],
},);
