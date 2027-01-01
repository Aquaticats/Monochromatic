/**
 The programs of `package/monorepo-task/core-exec` that steps of the daily update run by their path, each with what
 stands in for it: the fixture repository holds no crate to fetch for and no Gradle build.

 @module
 */

/**
 One repository path and the source text the fixture puts there.
 */
type StandIn = Readonly<Record<'path' | 'content', string>>;

/**
 The stand-in programs of the whole-path daily-update fixture.
 */
export const CORE_EXEC_STAND_INS: readonly StandIn[] = [
  {
    path: 'package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts',
    content: 'process.exit(0);\n',
  },
  {
    path: 'package/monorepo-task/core-exec/src/write-gradle-checksums-on-a-rented-machine.ts',
    content: 'console.log(\'No Gradle build declares other libraries than its checksum file was written from.\');\n',
  },
  {
    path: 'package/monorepo-task/core-exec/src/give-the-android-sdk-githubs-highest-ndk.ts',
    content: 'console.log(\'Android NDK 30.0.1, the highest on GitHub machines, is already here\');\n',
  },
  {
    path: 'package/monorepo-task/core-exec/src/update-catalog-branch-revisions.ts',
    content: 'process.exit(0);\n',
  },
];
