import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for `dev-script-task-util`.
 
 Sixteen entries: four internal testing seams plus one per declared `bin`
 (task-command, task-append, task-depends, task-oxlint, task-pnpm,
 task-tsrs, task-playwright-image, task-chromapm, task-daily-update,
 task-daily-update-status, task-daily-update-timer-install, task-take-plugin-bundles). The second seam
 carries the build that runs before a package's check, because the first is at
 the file's line limit, the third carries the music-player release programs'
 platform table and selection rule, and the fourth carries the toolchain
 bootstrap's names, lock reader and installer, for the same reason, and
 `testing-crate-release.ts` carries the crate publish step programs' readers and rules. The
 image update unit helper is an entry of its own so the daily update's transient
 unit can run it from the built bundle too. The testing seams and command-line
 entries land under `dist/final/node/` as `.mjs`; command-line shebangs remain
 preserved.
 `testing-release-step-programs.ts` carries the rules of the release step programs.
 `testing-publish-and-cache-steps.ts` carries the rules of the cache prune step, of the npm package test step and of
 the Kotlin linter's publish steps.
 `quick-checks-testing.ts` carries the quick-checks command's selection and runner for its unit tests, and
 `land-a-branch-testing.ts` carries the landing command's entry for its unit tests, and
`testing-harness-first.ts` carries the harness-first import-order check for its unit test.
 node-only (node:fs/node:path, shells out to oxlint/tsrs/pnpm).
 `package.json#bin` names the source command-line files, and the build writes
 launchers at the old built paths for shims from older installs. Bootstrap-critical
 Pants targets use inline `node -e` dispatch (runWorkspaceNode) to call the built
 file directly when present, otherwise the matching TypeScript source, so they
 do not depend on pnpm `.bin` shims.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/command.ts',
    './src/append.ts',
    './src/depends.ts',
    './src/oxlint-wrapper.ts',
    './src/pnpm-filter.ts',
    './src/tsrs-filter.ts',
    './src/playwright-image.ts',
    './src/chromapm.ts',
    './src/daily-update.ts',
    './src/daily-update-image-unit.ts',
    './src/daily-update-status.ts',
    './src/daily-update-timer-install.ts',
    './src/take-plugin-bundles.ts',
    './src/fetch-rust-dependencies-that-are-missing.ts',
    './src/agents-rules-check.ts',
    './src/lint-agents-rules.ts',
    './src/lint-monochromatic-lint-rust-locks.ts',
    './src/testing.ts',
    './src/testing-build.ts',
    './src/testing-chromapm.ts',
    './src/ci-push-checks-testing.ts',
    './src/ci-push-checks-ignored-range-testing.ts',
    './src/ci-push-checks-closure-testing.ts',
    './src/ci-push-checks-package-testing.ts',
    './src/ci-push-checks-browser-tests-testing.ts',
    './src/ci-push-checks-rust-lint-testing.ts',
    './src/ci-push-checks-rust-tests-testing.ts',
    './src/ci-push-checks-android-app-testing.ts',
    './src/ci-push-checks-windows-crate-tests-testing.ts',
    './src/rust-ubuntu-packages.ts',
    './src/rust-closure-preparation.ts',
    './src/prepare-rust-closure-packages.ts',
    './src/testing-music-player-release.ts',
    './src/testing-step-support.ts',
    './src/testing-crate-release.ts',
    './src/testing-release-step-programs.ts',
    './src/namespace-plan-limit-testing.ts',
    './src/ci-rented-machine-testing.ts',
    './src/package-test-kinds-testing.ts',
    './src/testing-publish-and-cache-steps.ts',
    './src/quick-checks-testing.ts',
    './src/land-a-branch-testing.ts',
    './src/testing-harness-first.ts',
  ],
},);

export default config;
