/**
 The places the supported shells keep command history inside an account home,
 and which shell each place belongs to. The private-material scan and the
 image trace removal both read this one list.

 The paths are the shells' default locations:
 bash's `HISTFILE` defaults to `~/.bash_history`
 (https://www.gnu.org/software/bash/manual/html_node/Bash-Variables.html#index-HISTFILE),
 zsh's `HISTFILE` defaults to `~/.zsh_history`
 (https://zsh.sourceforge.io/Doc/Release/Parameters.html#index-HISTFILE),
 fish writes `$XDG_DATA_HOME/fish/<session>_history`, with session `fish` by
 default
 (https://fishshell.com/docs/current/cmds/history.html),
 pwsh on Linux writes under `~/.local/share/powershell/PSReadLine` and
 PowerShell on Windows writes under `%APPDATA%\Microsoft\Windows\PowerShell\PSReadLine`
 (https://learn.microsoft.com/powershell/module/psreadline/about/about_psreadline_faqs).

 A non-default fish `fish_history` session name or zsh `HISTFILE` path is not
 on this fixed list: no pattern over unknown names is used, so removal reaches
 only these exact files.

 @module
 */

//region Shapes

/**
 One shell whose command history can sit in an account home.

 @example
 ```ts
 const shell: ShellHistoryShell = 'fish';
 ```
 */
export type ShellHistoryShell = 'bash' | 'fish' | 'powershell' | 'pwsh' | 'zsh';

/**
 One history file inside an account home, with every shell that keeps its
 history there.

 @example
 ```ts
 const location: ShellHistoryLocation = {
   accountRelativePath: '.bash_history',
   shells: ['bash'],
 };
 ```
 */
export type ShellHistoryLocation = {
  /**
   Path of the history file relative to `/root/` or `/home/<name>/`.
   */
  readonly accountRelativePath: string;
  /**
   Shells that write history to this file.
   */
  readonly shells: readonly ShellHistoryShell[];
};

//endregion Shapes

//region Locations

/**
 Every known shell history file inside an account home, with the shells that
 write it.

 @example
 ```ts
 SHELL_HISTORY_LOCATIONS.some(function isFish(entry) { return entry.shells.includes('fish'); }); // true
 ```
 */
export const SHELL_HISTORY_LOCATIONS: readonly ShellHistoryLocation[] = [
  {
    accountRelativePath: '.bash_history',
    shells: ['bash'],
  },
  {
    accountRelativePath: '.zsh_history',
    shells: ['zsh'],
  },
  {
    accountRelativePath: '.local/share/fish/fish_history',
    shells: ['fish'],
  },
  {
    accountRelativePath: '.local/share/powershell/PSReadLine/ConsoleHost_history.txt',
    shells: ['pwsh'],
  },
  {
    accountRelativePath: 'AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine/ConsoleHost_history.txt',
    shells: [
      'powershell',
      'pwsh',
    ],
  },
];

//endregion Locations
