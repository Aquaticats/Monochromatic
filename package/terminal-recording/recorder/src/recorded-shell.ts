/**
 The shell entries a scenario can choose.

 Each shell is one entry with its executable inside the recording image, the
 command asciinema records, and the start files staged into
 `/recording/input`. Adding a shell means adding its name and one entry here,
 installing its executable in the recording image, and adding a scenario that
 records in it.
 */

import { ScenarioError, } from './errors.ts';
import {
  INVENTED_IDENTITY,
  INVENTED_PROMPT,
} from './invented-recording-identity.ts';

/**
 Names a scenario may give its `shell` field, the first being the default
 when the field is absent.
 */
export const RECORDED_SHELL_NAMES = [
  'bash',
  'fish',
] as const;

/**
 One shell a scenario can name.
 */
export type RecordedShellName = (typeof RECORDED_SHELL_NAMES)[number];

/**
 One start file staged into `/recording/input` for a shell entry.
 */
export type RecordedShellStartupFile = {
  readonly relativePath: string;
  readonly content: string;
};

/**
 One shell entry: its executable inside the image, the asciinema command
 string and the start files staged before the shell starts.
 */
export type RecordedShell = {
  readonly name: RecordedShellName;
  readonly executable: string;
  readonly command: string;
  readonly startupFiles: readonly RecordedShellStartupFile[];
};

/**
 Start file of the invented bash shell, kept byte for byte as the bash
 recording used before a scenario could choose a shell.
 */
function bashStartupFileContent(): string {
  return `# Invented shell start-up for the recording: sets the invented prompt,\n# prepares the invented runtime folder, keeps shell history out of the\n# throwaway home, and sources a scenario's own ~/.bashrc when it has one.\nPS1='${INVENTED_PROMPT}'\nHISTFILE=\nif [[ -n "$XDG_RUNTIME_DIR" && ! -d "$XDG_RUNTIME_DIR" ]]; then\n  mkdir --parents -- "$XDG_RUNTIME_DIR"\n  chmod 700 -- "$XDG_RUNTIME_DIR"\nfi\nif [[ -f "$HOME/.bashrc" ]]; then\n  source "$HOME/.bashrc"\nfi\n`;
}

/**
 Start file of the invented fish shell. The shell runs with `--no-config`,
 so this file is the only start file fish reads, and it sources the scenario's
 own `~/.config/fish/config.fish` when one was placed there.
 */
function fishStartupFileContent(): string {
  return [
    '# Invented shell start-up for the recording: sets the invented prompt,',
    '# prepares the invented runtime folder, and sources a scenario\'s own',
    '# ~/.config/fish/config.fish when it has one. fish runs with --private,',
    '# so it stores no history in the throwaway home.',
    'function fish_greeting',
    'end',
    '# Autosuggestions print dim ghost text from the image filesystem.',
    'set -g fish_autosuggestion_enabled 0',
    'function fish_prompt',
    `  echo -n "${INVENTED_IDENTITY.user}@${INVENTED_IDENTITY.hostname}:"(string replace -- "$HOME" "~" "$PWD")\\$" "`,
    'end',
    'if test -n "$XDG_RUNTIME_DIR"; and not test -d "$XDG_RUNTIME_DIR"',
    '  mkdir --parents -- "$XDG_RUNTIME_DIR"',
    '  chmod 700 -- "$XDG_RUNTIME_DIR"',
    'end',
    'if test -f "$HOME/.config/fish/config.fish"',
    '  source "$HOME/.config/fish/config.fish"',
    'end',
    '',
  ].join('\n',);
}

/**
 Every shell entry by the name a scenario writes in its `shell` field.
 */
export const RECORDED_SHELLS: Readonly<Record<RecordedShellName, RecordedShell>> = {
  bash: {
    name: 'bash',
    executable: INVENTED_IDENTITY.shell,
    command:
      '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    startupFiles: [
      {
        relativePath: 'recording-bashrc',
        content: bashStartupFileContent(),
      },
    ],
  },
  fish: {
    name: 'fish',
    executable: '/usr/bin/fish',
    // no-query-term keeps fish from waiting for terminal answers the
    // recording pseudo-terminal never sends, no-mark-prompt keeps OSC 133
    // prompt markers out of the cast, and --private keeps history out.
    command:
      "/usr/bin/fish --no-config --private --interactive --features=no-query-term,no-mark-prompt --init-command 'source /recording/input/recording-fish'",
    startupFiles: [
      {
        relativePath: 'recording-fish',
        content: fishStartupFileContent(),
      },
    ],
  },
};

/**
 Whether a value names a shell entry the recorder has.

 @param value - unknown shell choice

 @returns whether the value is a {@link RecordedShellName}

 @example
 ```ts
 const known = isRecordedShellName('fish');
 ```
 */
export function isRecordedShellName(value: unknown,): value is RecordedShellName {
  return ((typeof value) === 'string')
    && RECORDED_SHELL_NAMES.some(function matches(candidate,): boolean {
      return candidate === value;
    },);
}

/**
 Looks up the shell entry a scenario names, or bash when it names none.

 @param name - validated shell name, or absent for the default

 @returns the shell entry with its command and start files

 @throws ScenarioError when no entry exists for the name

 @example
 ```ts
 const shell = recordedShellOf('fish');
 ```
 */
export function recordedShellOf(
  name: RecordedShellName | undefined,
): RecordedShell {
  /**
   Shell name resolved from the scenario field or the default.
   */
  const chosen = name ?? 'bash';
  if (!isRecordedShellName(chosen,)) {
    throw new ScenarioError(
      `the recorder does not know shell "${String(chosen,)}"; supported shells are ${RECORDED_SHELL_NAMES.join(', ',)}`,
    );
  }
  return RECORDED_SHELLS[chosen];
}
