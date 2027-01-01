/**
 Records `crate-release-dispatch` previewing a release with `--dry-run`,
 starting it for real, and `crate-release-await` following the release run and
 the publish run it started until the release is published.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Package folder under the invented home's node_modules.
 */
const INSTALLED_PACKAGE = 'node_modules/@monochromatic-dev/crate-release-cli';

/**
 Shell start-up that prepares the sample Git repository, its bare origin
 remote and the labelled stand-in programs before the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleBashrc(): string {
  return [
    'cd "$HOME/Projects/example"',
    'git init --quiet --initial-branch=main',
    'git config user.name "Example Author"',
    'git config user.email "author@example.invalid"',
    'git config commit.gpgsign false',
    'git config core.pager cat',
    "export GIT_AUTHOR_DATE='2026-01-02T00:00:00+00:00'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    'git add -- pnpm-workspace.yaml package/example-tool/cli/Cargo.toml package/crate-release/cli/release-machinery-generation.json',
    'git commit --quiet --message "first commit" -- pnpm-workspace.yaml package',
    'git init --quiet --bare --initial-branch=main "$HOME/Projects/example-origin.git"',
    'git remote add origin "$HOME/Projects/example-origin.git"',
    'git push --quiet --set-upstream origin main >/dev/null 2>&1',
    'mkdir --parents "$HOME/Projects/example/.cache/chromapm-bin"',
    'chmod u+x "$HOME/stand-in/gh.ts" "$HOME/stand-in/curl.ts" "$HOME/stand-in/cargo.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/gh.ts" "$HOME/Projects/example/.cache/chromapm-bin/gh"',
    'ln --symbolic --force -- "$HOME/stand-in/curl.ts" "$HOME/Projects/example/.cache/chromapm-bin/curl"',
    'ln --symbolic --force -- "$HOME/stand-in/cargo.ts" "$HOME/Projects/example/.cache/chromapm-bin/cargo"',
    // A command file, and no function, so that every recorded shell finds it.
    'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/crate-release-cli/dist/readme-dispatch.mjs" > "$HOME/.local/bin/crate-release-dispatch"`,
    'chmod +x "$HOME/.local/bin/crate-release-dispatch"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/crate-release-cli/dist/readme-await.mjs" > "$HOME/.local/bin/crate-release-await"`,
    'chmod +x "$HOME/.local/bin/crate-release-await"',
    'cd "$HOME"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'release-from-preview-to-published',
  title: 'crate-release previews a release, starts it, and follows it to PUBLISHED',
  columns: 100,
  rows: 20,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleBashrc(),
    },
    {
      path: 'stand-in/gh.ts',
      from: 'files/standin-gh.ts',
    },
    {
      path: 'stand-in/curl.ts',
      from: 'files/standin-curl.ts',
    },
    {
      path: 'stand-in/cargo.ts',
      from: 'files/standin-cargo.ts',
    },
    {
      path: 'Projects/example/pnpm-workspace.yaml',
      from: 'files/workspace-pnpm-workspace.yaml',
    },
    {
      path: 'Projects/example/package/example-tool/cli/Cargo.toml',
      from: 'files/example-tool-Cargo.toml',
    },
    {
      path: 'Projects/example/package/crate-release/cli/release-machinery-generation.json',
      from: 'files/release-machinery-generation.json',
    },
    {
      path: `${INSTALLED_PACKAGE}/releasable-crates.json`,
      from: 'files/registry-releasable-crates.json',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat Projects/example/package/example-tool/cli/Cargo.toml',
    },
    {
      kind: 'waitFor',
      text: 'version = "0.2.0"',
      label: 'shown crate manifest',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the manifest',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: `bat ${INSTALLED_PACKAGE}/releasable-crates.json`,
    },
    {
      kind: 'waitFor',
      text: '"scope": "example-tool/cli"',
      label: 'shown registry entry',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the registry',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'crate-release-dispatch --crate example-tool --root Projects/example \\',
      inShell: {
        pwsh: "crate-release-dispatch --crate example-tool --root Projects/example `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt of the dry-run command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --repo invented/example --dry-run 0.2.0 0.2.1 "add json output"',
    },
    {
      kind: 'waitFor',
      text: 'RELEASE DRY RUN STARTED https://github.com/invented/example/actions/runs/50000000001',
      label: 'started dry run',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the dry run',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'crate-release-dispatch --crate example-tool --root Projects/example \\',
      inShell: {
        pwsh: "crate-release-dispatch --crate example-tool --root Projects/example `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt of the release command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --repo invented/example 0.2.0 0.2.1 "add json output"',
    },
    {
      kind: 'waitFor',
      text: 'RELEASE STARTED https://github.com/invented/example/actions/runs/50000000002',
      label: 'started release',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the release',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'crate-release-await --crate example-tool --root Projects/example \\',
      inShell: {
        pwsh: "crate-release-await --crate example-tool --root Projects/example `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt of the await command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --repo invented/example 50000000002 0.2.1',
    },
    {
      kind: 'waitFor',
      text: 'PUBLISHED example-tool-v0.2.1',
      label: 'published release',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the publish check',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
