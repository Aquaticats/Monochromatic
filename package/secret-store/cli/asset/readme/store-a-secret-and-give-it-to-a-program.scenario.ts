/**
 Records `secret` storing a made-up secret and giving a program named
 in the rules its real value while the shell keeps only a stand-in.

 The container installs the built program and its service as root before the
 recording begins, writes the rules and an invented password for the recorded
 user, and turns the hook of every shell on with `secret init --every-shell`.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Name of the invented secret stored and given out in the recording.
 */
const SECRET_NAME = 'DEMO_TOKEN';

/**
 Invented value of the secret; the shell comparison and the program print it.
 */
const SECRET_VALUE = 'made-up-value';

/**
 Invented password typed to the sudo prompt; the terminal never shows it.
 */
const PASSWORD = 'made-up-password';

/**
 Path of the rules file inside the invented home, as shown to the viewer.
 */
const RULES_PATH = '~/.config/secret/rules.jsonc';

/**
 Rules file text: the secret goes to one invented site and the program named
 in `realValueWithoutLimitsFor` gets the real value.
 */
const RULES_TEXT = [
  '{',
  '  "secrets": {',
  `    "${SECRET_NAME}": {`,
  '      "goesTo": ["api[.]invented[.]test"],',
  '      "sentIn": ["authorization"],',
  '      "realValueWithoutLimitsFor": ["/usr/bin/printenv"]',
  '    }',
  '  }',
  '}',
  '',
].join('\n',);

/**
 Root shell command that writes the rules file into the installed store.
 */
const WRITE_RULES_COMMAND = [
  "printf '%s\\n'",
  ...RULES_TEXT.trimEnd()
    .split('\n',)
    .map(function quoteLine(line,): string {
      return `'${line}'`;
    },),
  '> /home/recorder/.config/secret/rules.jsonc',
].join(' ',);

/**
 Root shell command that lets the recorded user confirm the installed command
 with a password, as a person in the sudo group does. sudo's lecture is turned
 off so the recording shows only the words of secret; the password is still
 asked.
 */
const ALLOW_SUDO_INSTALLED_COMMAND =
  "printf '%s\\n' 'Defaults !lecture' 'recorder ALL=(root) /usr/local/bin/secret' > /etc/sudoers.d/recording-secret; chmod 0440 /etc/sudoers.d/recording-secret; /usr/bin/visudo --check --file /etc/sudoers.d/recording-secret";

/**
 Root shell command that sets the invented password of the recorded user.
 */
const SET_PASSWORD_COMMAND =
  'H=$(/usr/bin/openssl passwd -6 made-up-password); /usr/bin/sed -i "s|^recorder:[^:]*:|recorder:$H:|" /etc/shadow';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'store-a-secret-and-give-it-to-a-program',
  title: 'secret stores a secret, a program named in the rules gets its real value, and the shell keeps only a stand-in',
  columns: 120,
  rows: 30,
  characterIntervalMs: 100,
  container: {
    serviceManager: 'systemd',
    beforeRecording: [
      {
        program: '/usr/bin/sudo',
        arguments: ['--non-interactive', '/recording/input/bin/secret', 'install',],
      },
      {
        program: '/bin/sh',
        arguments: ['-c', WRITE_RULES_COMMAND,],
        asRoot: true,
      },
      {
        program: '/bin/sh',
        arguments: ['-c', ALLOW_SUDO_INSTALLED_COMMAND,],
        asRoot: true,
      },
      {
        program: '/bin/sh',
        arguments: ['-c', SET_PASSWORD_COMMAND,],
        asRoot: true,
      },
      {
        program: '/usr/local/bin/secret',
        arguments: ['init', '--every-shell',],
      },
      {
        program: '/usr/local/bin/secret',
        arguments: ['status',],
      },
    ],
  },
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `bat ${RULES_PATH}`,
    },
    {
      kind: 'waitFor',
      text: 'realValueWithoutLimitsFor',
      label: 'rules file contents',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the rules',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: `secret set ${SECRET_NAME}`,
    },
    {
      kind: 'waitFor',
      text: `If this computer were gone, could you simply get a new ${SECRET_NAME}? (y or n) `,
      label: 'question about the master key',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'y',
    },
    {
      kind: 'waitFor',
      text: `New value for ${SECRET_NAME}, which is not shown: `,
      label: 'question for the hidden value',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: SECRET_VALUE,
    },
    {
      kind: 'waitFor',
      text: `(${String(SECRET_VALUE.length,)} characters)`,
      label: 'length of the hidden value',
    },
    {
      kind: 'waitFor',
      text: 'Next, sudo asks whether it is you.',
      label: 'what sudo will allow',
      readingPauseMs: 500,
    },
    {
      kind: 'waitFor',
      text: 'password for recorder: ',
      label: 'sudo password prompt',
    },
    {
      kind: 'type',
      text: PASSWORD,
    },
    {
      kind: 'waitFor',
      text: `${SECRET_NAME} was added.`,
      label: 'secret stored',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after storing the secret',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: `test "$${SECRET_NAME}" = ${SECRET_VALUE} || echo "the shell does not have it"`,
      inShell: {
        fish: `test "$${SECRET_NAME}" = ${SECRET_VALUE}; or echo "the shell does not have it"`,
        pwsh: `if ($env:${SECRET_NAME} -ne "${SECRET_VALUE}") { echo "the shell does not have it" }`,
      },
    },
    {
      kind: 'waitFor',
      text: 'the shell does not have it',
      label: 'the shell lacks the real value',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after comparing the shell variable',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: `printenv ${SECRET_NAME}`,
    },
    {
      kind: 'waitFor',
      text: SECRET_VALUE,
      label: 'program named in the rules prints the real value',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the program printed the value',
      readingPauseMs: 2_000,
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
