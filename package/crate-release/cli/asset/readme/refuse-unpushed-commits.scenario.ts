/**
 Records `crate-release-dispatch` refusing to start a release because the
 local default branch holds a commit that origin lacks.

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
 Shell start-up that prepares the sample Git repository, pushes its first
 commit to a bare origin remote, then commits one more change that stays
 unpushed.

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
    String.raw`printf 'packages:\n  - package/*\n  - tools/*\n' > pnpm-workspace.yaml`,
    'git add -- pnpm-workspace.yaml',
    "GIT_AUTHOR_DATE='2026-01-03T00:00:00+00:00' GIT_COMMITTER_DATE='2026-01-03T00:00:00+00:00' git commit --quiet --message \"add tools to the workspace\" -- pnpm-workspace.yaml",
    'mkdir --parents "$HOME/Projects/example/.cache/chromapm-bin"',
    'chmod u+x "$HOME/stand-in/gh.ts" "$HOME/stand-in/curl.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/gh.ts" "$HOME/Projects/example/.cache/chromapm-bin/gh"',
    'ln --symbolic --force -- "$HOME/stand-in/curl.ts" "$HOME/Projects/example/.cache/chromapm-bin/curl"',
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
  name: 'refuse-unpushed-commits',
  title: 'crate-release-dispatch refuses to start a release while origin lacks a local commit',
  columns: 100,
  rows: 24,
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
      text: `bat node_modules/@monochromatic-dev/crate-release-cli/releasable-crates.json`,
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
      text: 'git -C Projects/example log --oneline origin/main..main',
    },
    {
      kind: 'waitFor',
      text: 'add tools to the workspace',
      label: 'shown unpushed commit',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the commit list',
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
      label: 'continuation prompt of the dispatch command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --repo invented/example 0.2.0 0.2.1 "add json output"',
    },
    {
      kind: 'waitFor',
      text: 'then run the same release command again.',
      label: 'refusal naming the ways out',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refusal',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
