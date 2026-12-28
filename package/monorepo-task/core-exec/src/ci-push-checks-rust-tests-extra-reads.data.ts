/**
 The files a crate's tests read that its `BUILD` file does not declare, by crate folder.

 These are the paths the removed scanner, linter and Git wrapper checks named in their own reads: their tests open
 files outside their packages, and a change to one starts the crate's tests here as it started that check before.

 @module
 */

/**
 Each crate folder's extra read patterns.
 */
export const CRATE_TEST_EXTRA_READS: Readonly<Record<string, readonly string[]>> = {
  'package/chromapm/cli': [
    // Its four-shadow README test reads the release registry that lists the four shadow crates' build runners.
    'package/crate-release/cli/releasable-crates.json',
  ],
  'package/forbidden-strings/cli': [
    // Its compile tests include the repository's shared appendix at compile time, and an integration test reads the same
    // root file.
    'forbidden-strings.append.txt',
  ],
  'package/linter/monochromatic-lint': [
    // Its configuration tests read the repository's linter configuration.
    'monochromatic-lint.config.jsonc',
  ],
  'package/git-policy/cli.container-tests': [
    // Its layout, release and tool-lock tests read these files of the repository root and of other packages.
    'monochromatic-lint.config.jsonc',
    'package/crate-release/cli/releasable-crates.json',
    'doc/planning/cli-git-source-layout-groups.json',
    'doc/planning/cli-git-zfs-account-companion-cost.md',
    'package/linter/monochromatic-lint.fuzz/',
  ],
  'package/git-policy/cli.e2e': [
    'monochromatic-lint.config.jsonc',
    'package/crate-release/cli/releasable-crates.json',
    'doc/planning/cli-git-source-layout-groups.json',
    'doc/planning/cli-git-zfs-account-companion-cost.md',
    'package/linter/monochromatic-lint.fuzz/',
  ],
  'package/git-policy/cli.mutation': [
    'monochromatic-lint.config.jsonc',
    'package/crate-release/cli/releasable-crates.json',
    'doc/planning/cli-git-source-layout-groups.json',
    'doc/planning/cli-git-zfs-account-companion-cost.md',
    'package/linter/monochromatic-lint.fuzz/',
  ],
};
