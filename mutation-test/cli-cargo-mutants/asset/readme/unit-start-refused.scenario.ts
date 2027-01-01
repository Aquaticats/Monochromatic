/**
 Records `cargo-mutants-parallel` starting the units it can when the
 `systemd-run` stand-in refuses one unit, naming the failed file and exiting
 with status 1.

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
 Invented full image ID of the gate image, shaped like a SHA-256 digest.
 */
const SAMPLE_IMAGE_ID = 'a'.repeat(FULL_IMAGE_ID_LENGTH,);

/**
 Unit name the scenario's shell start-up asks the `systemd-run` stand-in to refuse.
 */
const REFUSED_UNIT = 'mutpar-calc-sub';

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
 Shell start-up that enters the invented crate, puts the labelled stand-ins
 for `podman` and `systemd-run` first on `PATH`, and tells the stand-in to
 refuse the unit of `sub.rs`.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: enters the invented crate,',
    '# puts the labelled stand-ins for podman and systemd-run first on PATH, and',
    '# asks the stand-in to refuse one unit.',
    'cd "$HOME/Projects/calc"',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/podman-and-systemd-run.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/podman-and-systemd-run.ts" "$HOME/bin/podman"',
    'ln --symbolic --force -- "$HOME/stand-in/podman-and-systemd-run.ts" "$HOME/bin/systemd-run"',
    'export PATH="$HOME/bin:$PATH"',
    `export STAND_IN_REFUSE_UNIT=${REFUSED_UNIT}`,
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'unit-start-refused',
  title: 'cargo-mutants-parallel keeps the started units and names a unit that did not start',
  columns: 100,
  rows: 21,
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
        { 'calc:gate': SAMPLE_IMAGE_ID, },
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
      text: '"calc:gate"',
      label: 'sample image registry',
      readingPauseMs: 700,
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
      text: '--tag-env TAG --image-repository calc --from-tag gate --root . \\',
      inShell: {
        pwsh: "--tag-env TAG --image-repository calc --from-tag gate --root . `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt after the image options',
      readingPauseMs: 150,
    },
    {
      kind: 'type',
      text: '--scope-prefix src/ calc add.rs sub.rs',
    },
    {
      kind: 'waitFor',
      text: 'mutpar-calc-sub: Failed to start transient service unit: the stand-in was asked to refuse this start',
      label: 'refused unit line',
      readingPauseMs: 1_000,
    },
    {
      kind: 'waitFor',
      text: 'wait with: systemctl --user is-active mutpar-calc-add',
      label: 'summary and wait command for the started unit',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refused unit',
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
