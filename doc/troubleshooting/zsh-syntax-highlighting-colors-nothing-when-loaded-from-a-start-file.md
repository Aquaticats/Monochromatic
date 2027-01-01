# zsh-syntax-highlighting 0.8.0 colors nothing in zsh 5.9.3 when nothing before it loaded the line editor

## Symptom

`~/.zshrc` sources `zsh-syntax-highlighting.zsh` as its README says.
Typed commands stay in one color.
Nothing is printed,
and `source` returns 0.

## Root cause

From zsh 5.9 on the plugin asks `add-zle-hook-widget` to run it before each redraw
([source](https://github.com/zsh-users/zsh-syntax-highlighting/blob/db085e4661f6aafd24e5acb5b2e17e4dd5dddf3e/zsh-syntax-highlighting.zsh#L428-L431)):

```zsh
# zsh-syntax-highlighting.zsh
  if [[ -o zle ]]; then
    add-zle-hook-widget zle-line-pre-redraw _zsh_highlight__zle-line-pre-redraw
    add-zle-hook-widget zle-line-finish _zsh_highlight__zle-line-finish
  fi
```

The option `zle` is on in an interactive shell before the module of the line editor is loaded.
`add-zle-hook-widget` looks for the module and gives up without a message
([source](https://github.com/zsh-users/zsh/blob/b028730f2476139d657ff4e329ff5c9a6f9781f7/Functions/Misc/add-zle-hook-widget#L22)):

```zsh
# Functions/Misc/add-zle-hook-widget
zmodload -e zsh/zle || return 1
```

zsh loads the module by itself at the first prompt or at the first use of a builtin of it,
such as `bindkey`.
Most start files use one before the plugin,
so most people never meet this.

A first guess was wrong:
that the staged `ZDOTDIR` or `--no-globalrcs` of the terminal recorder kept the plugin from loading.
`_zsh_highlight` was defined and `source` had returned 0;
only the hook was missing.

## Verification

Run on 2026-12-31 in the recording image,
with zsh 5.9.3-2.1 and zsh-syntax-highlighting 0.8.0-2 of Arch Linux.
Each start file was read by `zsh --no-globalrcs -i` on a pseudo-terminal from `script`,
`echo hi` was typed,
and the green that the plugin gives a known command was counted in the output:

```sh
# each folder under /zc holds one .zshrc
(sleep .8; printf 'echo hi'; sleep .4; printf '\r'; sleep .2; printf 'exit\r'; sleep .3) \
  | ZDOTDIR=/zc/c0 script --quiet --return --command 'zsh --no-globalrcs -i' /dev/null \
  | cat -v | grep --count '\^\[\[32m'
```

Colored:

- `zmodload zsh/zle` in front of the plugin.
- `bindkey -e` in front of the plugin.

Not colored:

- The plugin alone.
- `zmodload zsh/zle` behind the plugin.

## Verified workarounds

- Put `zmodload zsh/zle` in front of the line that sources the plugin.
  It loads what the first prompt would load a moment later.
  It costs nothing in an interactive shell;
  a start file that non-interactive shells read as well would load the module there for nothing.
  The recorder does this
  (`package/terminal-recording/recorder/src/shell-start-files.ts`).
- Hook the two widgets with `zle -N` behind the plugin.
  This colored a recording as well,
  but it replaces a hook that another plugin has set on the same widgets.

## What does not work

- Loading the module behind the plugin:
  the plugin asks once,
  when it is sourced.
- Sourcing the plugin from a `precmd` hook,
  so that it runs just before the first prompt:
  the module is not loaded at that moment either.

## Upstream filing decision

Nothing to add.
[Issue 992](https://github.com/zsh-users/zsh-syntax-highlighting/issues/992) reports the same lines and the same cause,
and [pull request 994](https://github.com/zsh-users/zsh-syntax-highlighting/pull/994),
"driver:
load zsh/zle before registering hook widgets",
is open.
Both were found on 2026-12-31 with `gh search issues --repo zsh-users/zsh-syntax-highlighting add-zle-hook-widget` and
`gh search prs --repo zsh-users/zsh-syntax-highlighting zsh/zle`.
The workaround can go once a release of the plugin holds that change.
