/**
 The shared active-package discovery policy for both root Playwright configs.

 Active packages live under the workspace glob `package/*\/*`; the paused and
 deprecated trees sit outside it and are excluded from default discovery.
 A selector that matches no active file is caught by the discovery test rather
 than silently dropping coverage.
 */

/**
 Directory relative to the repository root that holds every active package.
 */
export const ACTIVE_PACKAGE_TEST_DIR = './package';

/**
 Repository-root directories that hold inactive packages and never contribute
 to default Playwright runs.
 */
export const INACTIVE_PACKAGE_TEST_ROOTS = [
  'package-paused',
  'package-deprecated',
] as const;

/**
 What the root Playwright configs share for one suite suffix.

 @param suffix - suite suffix such as `.browser.test.ts` or `.e2e.test.ts`

 @returns testDir, testMatch and testIgnore entries for active packages

 @example
 ```ts
 activePackageTestSelection({ suffix: '.e2e.test.ts', });
 ```
 */
export function activePackageTestSelection({ suffix, }: {
  readonly suffix: string;
},): {
  readonly testDir: string;
  readonly testMatch: string[];
  readonly testIgnore: string[];
} {
  return {
    testDir: ACTIVE_PACKAGE_TEST_DIR,
    testMatch: [`**/*${suffix}`,],
    testIgnore: INACTIVE_PACKAGE_TEST_ROOTS.map(function ignoreRoot(root,) {
      return `${root}/**`;
    },),
  };
}
