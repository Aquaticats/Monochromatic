/**
 Records `cargo-mutants-parallel` refusing a launch before starting anything
 when one unit image tag does not exist, and exiting with status 1.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Length of a full content-addressed Podman image ID, as `isContentAddressedId`
 in `src/campaign-files.ts` checks it.
 */
const FULL_IMAGE_ID_LENGTH = 64;

/**
 Invented full image ID of the one unit tag the sample registry holds.
 */
const SAMPLE_IMAGE_ID = 'a'.repeat(FULL_IMAGE_ID_LENGTH,);

/**
 Manifest of the invented crate.
 */
const CRATE_MANIFEST = [
  '[package]',
  'name = "calc"',
  'version = "0.1.0"',
  'edition = "2024"',
  '',
].join('\n',);

/**
 Library root of the invented crate.
 */
const CRATE_LIBRARY = [
  'pub mod add;',
  'pub mod sub;',
  '',
].join('\n',);

/**
 First source file of the invented crate.
 */
const ADD_SOURCE = [
  'pub fn add(a: i32, b: i32) -> i32 {',
  '    a + b',
  '}',
  '',
].join('\n',);

/**
 Second source file of the invented crate.
 */
const SUB_SOURCE = [
  'pub fn sub(a: i32, b: i32) -> i32 {',
  '    a - b',
  '}',
  '',
].join('\n',);

/**
 Shell start-up that enters the invented crate and puts the labelled stand-ins
 for `podman` and `systemd-run` first on `PATH`.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: enters the invented crate,',
    '# puts the labelled stand-ins for podman and systemd-run first on PATH.',
    'cd "$HOME/Projects/calc"',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/podman-and-systemd-run.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/podman-and-systemd-run.ts" "$HOME/bin/podman"',
    'ln --symbolic --force -- "$HOME/stand-in/podman-and-systemd-run.ts" "$HOME/bin/systemd-run"',
    'export PATH="$HOME/bin:$PATH"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'refuse-missing-image-tag',
  title: 'cargo-mutants-parallel refuses a launch when a unit image tag is missing',
  columns: 100,
  rows: 17,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-in/podman-and-systemd-run.ts',
      from: 'files/standin-podman-and-systemd-run.ts',
    },
    {
      path: 'stand-in/podman-images.json',
      content: `${JSON.stringify(
        { 'calc:calc0': SAMPLE_IMAGE_ID, },
        null,
        2,
      )}\n`,
    },
    {
      path: 'Projects/calc/Cargo.toml',
      content: CRATE_MANIFEST,
    },
    {
      path: 'Projects/calc/src/lib.rs',
      content: CRATE_LIBRARY,
    },
    {
      path: 'Projects/calc/src/add.rs',
      content: ADD_SOURCE,
    },
    {
      path: 'Projects/calc/src/sub.rs',
      content: SUB_SOURCE,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat ~/stand-in/podman-images.json',
    },
    {
      kind: 'waitFor',
      text: '"calc:calc0"',
      label: 'sample image registry with only the first unit tag',
      readingPauseMs: 800,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the image registry',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cargo-mutants-parallel --task //demo/calc:mutation \\',
      inShell: {
        pwsh: "cargo-mutants-parallel --task //demo/calc:mutation `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt after the task',
      readingPauseMs: 150,
    },
    {
      kind: 'type',
      text: '--tag-env TAG --image-repository calc --root . --scope-prefix src/ calc add.rs sub.rs',
    },
    {
      kind: 'waitFor',
      text: 'Nothing was started: one unit image tag does not exist',
      label: 'refusal naming the missing tag',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refusal',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
      inShell: {
        fish: 'echo "exit status: $status"',
        pwsh: 'echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
      label: 'reported exit status',
      readingPauseMs: 1_500,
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
