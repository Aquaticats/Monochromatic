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
  'zsh',
  'pwsh',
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

 @returns start file text staged as `recording-bashrc`
 */
function bashStartupFileContent(): string {
  return `# Invented shell start-up for the recording: sets the invented prompt,\n# prepares the invented runtime folder, keeps shell history out of the\n# throwaway home, and sources a scenario's own ~/.bashrc when it has one.\nPS1='${INVENTED_PROMPT}'\nHISTFILE=\nif [[ -n "$XDG_RUNTIME_DIR" && ! -d "$XDG_RUNTIME_DIR" ]]; then\n  mkdir --parents -- "$XDG_RUNTIME_DIR"\n  chmod 700 -- "$XDG_RUNTIME_DIR"\nfi\nif [[ -f "$HOME/.bashrc" ]]; then\n  source "$HOME/.bashrc"\nfi\n`;
}

/**
 Start file of the invented fish shell. The shell runs with `--no-config`,
 so this file is the only start file fish reads, and it sources the scenario's
 own `~/.config/fish/config.fish` when one was placed there.

 @returns start file text staged as `recording-fish`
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
 Start file of the invented zsh shell. zsh runs with `ZDOTDIR` pointing at
 the folder holding this file and with global rc files off, so this file is
 the only start file zsh reads, and it sources the scenario's own `~/.zshrc`
 when one was placed there. Because a start file exists, zsh never asks the
 new-user questions of `zsh-newuser-install`.

 @returns start file text staged as `recording-zsh/.zshrc`
 */
function zshStartupFileContent(): string {
  return [
    '# Invented shell start-up for the recording: sets the invented prompt,',
    '# prepares the invented runtime folder, keeps shell history out of the',
    '# throwaway home, and sources a scenario\'s own ~/.zshrc when it has one.',
    `PROMPT='${INVENTED_IDENTITY.user}@${INVENTED_IDENTITY.hostname}:%~$ '`,
    '# The option prints zsh\'s end-of-line mark and clears the row at every',
    '# prompt in the recording pseudo-terminal; off, the prompt stays plain.',
    'unsetopt PROMPT_SP',
    'HISTFILE=',
    'SAVEHIST=0',
    'unset ZDOTDIR',
    'if [[ -n "$XDG_RUNTIME_DIR" && ! -d "$XDG_RUNTIME_DIR" ]]; then',
    '  mkdir --parents -- "$XDG_RUNTIME_DIR"',
    '  chmod 700 -- "$XDG_RUNTIME_DIR"',
    'fi',
    'if [[ -f "$HOME/.zshrc" ]]; then',
    '  source "$HOME/.zshrc"',
    'fi',
    '',
  ].join('\n',);
}

/**
 Start file of the invented pwsh shell. PowerShell runs with `XDG_CONFIG_HOME`
 pointing at the folder holding this profile and without its logo, so this
 file is the only staged profile PowerShell reads, and it sources the
 scenario's own `~/.config/powershell/Microsoft.PowerShell_profile.ps1` when
 one was placed there. It turns history suggestions and history saving off
 while keeping PSReadLine's default colors.

 @returns start file text staged as
   `recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1`
 */
function pwshStartupFileContent(): string {
  return [
    '# Invented PowerShell start-up for the recording: sets the invented prompt,',
    '# prepares the invented runtime folder, keeps shell history out of the',
    '# throwaway home, turns history suggestions off while keeping PSReadLine',
    '# colors, and sources a scenario\'s own PowerShell profile when it has one.',
    'function prompt {',
    '  $place = $PWD.Path',
    '  if ($place -eq $HOME) {',
    "    $place = '~'",
    '  } elseif ($place.StartsWith("$HOME/")) {',
    "    $place = '~' + $place.Substring($HOME.Length)",
    '  }',
    `  return '${INVENTED_IDENTITY.user}@${INVENTED_IDENTITY.hostname}:' + $place + '$ '`,
    '}',
    'if (-not [string]::IsNullOrEmpty($env:XDG_RUNTIME_DIR) -and -not (Test-Path -LiteralPath $env:XDG_RUNTIME_DIR -PathType Container)) {',
    '  $null = New-Item -ItemType Directory -Path $env:XDG_RUNTIME_DIR -Force',
    '  & chmod 700 -- $env:XDG_RUNTIME_DIR',
    '}',
    'Import-Module PSReadLine -ErrorAction SilentlyContinue',
    'Set-PSReadLineOption -HistorySaveStyle SaveNothing -PredictionSource None',
    '# The staged XDG_CONFIG_HOME only finds this profile; restore the invented home config folder.',
    'Remove-Item Env:XDG_CONFIG_HOME -ErrorAction SilentlyContinue',
    '$scenarioProfile = "$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1"',
    'if (Test-Path -LiteralPath $scenarioProfile -PathType Leaf) {',
    '  . $scenarioProfile',
    '}',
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
  zsh: {
    name: 'zsh',
    executable: '/usr/bin/zsh',
    // ZDOTDIR points zsh at the staged start file, so zsh reads it and not a
    // person's files; a start file there also stops the new-user questions
    // of zsh-newuser-install. --no-globalrcs keeps the image's /etc/zshrc out.
    command:
      'ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh --no-globalrcs --interactive',
    startupFiles: [
      {
        relativePath: 'recording-zsh/.zshrc',
        content: zshStartupFileContent(),
      },
    ],
  },
  pwsh: {
    name: 'pwsh',
    executable: '/usr/local/bin/pwsh',
    // XDG_CONFIG_HOME points PowerShell at the staged profile folder, so
    // PowerShell reads the staged profile and not a person's; the profile
    // restores the invented home config folder before sourcing the scenario's
    // own profile. -NoLogo keeps the banner out and -Interactive reads keys.
    command:
      'XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh -NoLogo -Interactive',
    startupFiles: [
      {
        relativePath: 'recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1',
        content: pwshStartupFileContent(),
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
  /**
   The same list, typed so that any value can be looked up in it.
   */
  const known: readonly unknown[] = RECORDED_SHELL_NAMES;
  return known.includes(value,);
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
  name: RecordedShellName = 'bash',
): RecordedShell {
  if (!isRecordedShellName(name,)) {
    throw new ScenarioError(
      `the recorder does not know shell "${String(name,)}"; supported shells are ${RECORDED_SHELL_NAMES.join(', ',)}`,
    );
  }
  return RECORDED_SHELLS[name];
}
