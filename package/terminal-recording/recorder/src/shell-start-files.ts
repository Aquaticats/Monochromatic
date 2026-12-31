/**
 Texts of the start files each recorded shell reads.

 bash runs the scenario's own `~/.bashrc` in every shell, so sample files and
 variables are prepared once. Every shell loads `async-prompt` the way its
 README says and gives typed text the same terminal colors.
 */

/**
 One start file staged into `/recording/input` for a shell entry.
 */
export type RecordedShellStartupFile = {
  readonly relativePath: string;
  readonly content: string;
};

/**
 Commands that make the runtime folder `XDG_RUNTIME_DIR` names, where prompts
 keep their sockets and private folders. Every shell is started by bash.
 */
const RUNTIME_FOLDER_LINES = [
  'if [[ -n "$XDG_RUNTIME_DIR" && ! -d "$XDG_RUNTIME_DIR" ]]; then',
  '  mkdir --parents -- "$XDG_RUNTIME_DIR"',
  '  chmod 700 -- "$XDG_RUNTIME_DIR"',
  'fi',
] as const;

/**
 Commands that run the scenario's own `~/.bashrc` once, which prepares its
 sample files and variables in every shell. A scenario that needs a namespace of
 its own enters one there and starts the recorded shell again with
 `eval "exec $RECORDING_START"`.
 */
const SCENARIO_SETUP_LINES = [
  'if [[ -f "$HOME/.bashrc" && -z "${RECORDING_SETUP_DONE-}" ]]; then',
  '  export RECORDING_SETUP_DONE=1',
  '  source "$HOME/.bashrc"',
  'fi',
] as const;

/**
 Program bash runs before a shell other than bash. It prepares the scenario and
 then becomes that shell, which keeps the folder and the variables.
 */
export const SETUP_FILE: RecordedShellStartupFile = {
  relativePath: 'recording-setup.bash',
  content: [
    '# Prepares the scenario with its own ~/.bashrc and then becomes the recorded shell.',
    ...RUNTIME_FOLDER_LINES,
    "printf -v RECORDING_START '%q ' /bin/bash \"$0\" \"$@\"",
    'export RECORDING_START',
    ...SCENARIO_SETUP_LINES,
    'exec "$@"',
    '',
  ].join('\n',),
};

/**
 Command that starts a shell through {@link SETUP_FILE}.

 @param shellCommand - command of the shell itself

 @returns asciinema command string

 @internal
 */
export function afterSetup(shellCommand: string,): string {
  return `/bin/bash /recording/input/${SETUP_FILE.relativePath} ${shellCommand}`;
}

/**
 Command of the bash shell, which needs no other shell to prepare it.
 */
export const BASH_COMMAND = '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i';

/**
 Start file of the bash shell.

 @returns start file text staged as `recording-bashrc`

 @internal
 */
export function bashStartupFileContent(): string {
  return [
    '# Loads async-prompt, keeps shell history out of the throwaway home and',
    "# runs the scenario's own ~/.bashrc when it has one.",
    'HISTFILE=',
    ...RUNTIME_FOLDER_LINES,
    'eval "$(async-prompt init bash)"',
    `export RECORDING_START='${BASH_COMMAND}'`,
    ...SCENARIO_SETUP_LINES,
    '',
  ].join('\n',);
}

/**
 Start file of the fish shell. The shell runs with `--no-config`, so this file
 is the only start file fish reads, and it sources the scenario's own
 `~/.config/fish/config.fish` when one was placed there.

 @returns start file text staged as `recording-fish`

 @internal
 */
export function fishStartupFileContent(): string {
  return [
    "# Loads async-prompt and sources a scenario's own ~/.config/fish/config.fish.",
    '# fish runs with --private, so it stores no history in the throwaway home.',
    'function fish_greeting',
    'end',
    '# Autosuggestions print dim ghost text from the image filesystem.',
    'set -g fish_autosuggestion_enabled 0',
    '# --no-config leaves fish without colors. These are terminal colors, so a light and a dark theme both fit.',
    'set -g fish_color_command --bold cyan',
    'set -g fish_color_keyword --bold cyan',
    'set -g fish_color_param normal',
    'set -g fish_color_option magenta',
    'set -g fish_color_quote yellow',
    'set -g fish_color_error brred',
    'set -g fish_color_operator brcyan',
    'set -g fish_color_end brcyan',
    'set -g fish_color_redirection brcyan',
    'set -g fish_color_comment brblack',
    'set -g fish_color_valid_path --underline',
    'async-prompt init fish | source',
    'if test -f "$HOME/.config/fish/config.fish"',
    '  source "$HOME/.config/fish/config.fish"',
    'end',
    '',
  ].join('\n',);
}

/**
 Start file of the zsh shell. zsh runs with `ZDOTDIR` pointing at the folder
 holding this file and with global rc files off, so this file is the only
 start file zsh reads, and it sources the scenario's own `~/.zshrc` when one
 was placed there. Because a start file exists, zsh never asks the new-user
 questions of `zsh-newuser-install`.

 @returns start file text staged as `recording-zsh/.zshrc`

 @internal
 */
export function zshStartupFileContent(): string {
  return [
    '# Loads async-prompt and colors typed commands, keeps shell history out of the',
    "# throwaway home, and sources a scenario's own ~/.zshrc when it has one.",
    '# The option prints zsh\'s end-of-line mark and clears the row at every',
    '# prompt in the recording pseudo-terminal.',
    'unsetopt PROMPT_SP',
    'HISTFILE=',
    'SAVEHIST=0',
    'unset ZDOTDIR',
    '# The highlighting hooks into the line editor, and add-zle-hook-widget gives up while its module is not loaded',
    '# (doc/troubleshooting/zsh-syntax-highlighting-colors-nothing-when-loaded-from-a-start-file.md).',
    'zmodload zsh/zle',
    'source /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh',
    'for style in command builtin alias function precommand hashed-command reserved-word; do',
    '  ZSH_HIGHLIGHT_STYLES[$style]=fg=cyan,bold',
    'done',
    'ZSH_HIGHLIGHT_STYLES[single-hyphen-option]=fg=magenta',
    'ZSH_HIGHLIGHT_STYLES[double-hyphen-option]=fg=magenta',
    'ZSH_HIGHLIGHT_STYLES[unknown-token]=fg=9',
    'unset style',
    'eval "$(async-prompt init zsh)"',
    'if [[ -f "$HOME/.zshrc" ]]; then',
    '  source "$HOME/.zshrc"',
    'fi',
    '',
  ].join('\n',);
}

/**
 Start file of the pwsh shell. PowerShell runs with `XDG_CONFIG_HOME` pointing
 at the folder holding this profile and without its logo, so this file is the
 only staged profile PowerShell reads, and it sources the scenario's own
 `~/.config/powershell/Microsoft.PowerShell_profile.ps1` when one was placed
 there.

 @returns start file text staged as
   `recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1`

 @internal
 */
export function pwshStartupFileContent(): string {
  return [
    '# Loads async-prompt, keeps shell history out of the throwaway home, turns',
    "# history suggestions off, and sources a scenario's own PowerShell profile.",
    'Import-Module PSReadLine -ErrorAction SilentlyContinue',
    'Set-PSReadLineOption -HistorySaveStyle SaveNothing -PredictionSource None',
    '# Terminal colors, so a light and a dark theme both fit.',
    'Set-PSReadLineOption -Colors @{',
    '  Command = "`e[1;36m"; Keyword = "`e[1;36m"; Parameter = "`e[35m"; Operator = "`e[96m"',
    '  String = "`e[33m"; Variable = "`e[92m"; Comment = "`e[90m"; Error = "`e[91m"',
    '  Default = "`e[39m"; Number = "`e[39m"; Member = "`e[39m"; Type = "`e[39m"',
    '}',
    '# The staged XDG_CONFIG_HOME only finds this profile; restore the invented home config folder.',
    'Remove-Item Env:XDG_CONFIG_HOME -ErrorAction SilentlyContinue',
    'Invoke-Expression (async-prompt init pwsh | Out-String)',
    '$scenarioProfile = "$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1"',
    'if (Test-Path -LiteralPath $scenarioProfile -PathType Leaf) {',
    '  . $scenarioProfile',
    '}',
    '',
  ].join('\n',);
}
