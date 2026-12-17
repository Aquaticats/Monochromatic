//! What:
//! The shell startup text printed by `before-enter init`.
//! Why:
//! Each shell needs a thin piece of its own code to install the hook;
//! every decision about rules stays in the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hookText(shell: Shell): string;
//! ```

/// Imports a dependency this module uses.
use crate::shell::Shell;

/// What:
/// Returns the one shell snippet a person's start file loads.
/// Why:
/// `before-enter init bash|zsh|fish` prints this text;
/// the snippet only saves and restores the person's own bindings and passes
/// the typed line to `check`.
pub fn hook_text(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => BASH_HOOK,
        Shell::Zsh => ZSH_HOOK,
        Shell::Fish => FISH_HOOK,
    };
}

/// What:
/// The bash hook text.
/// Why:
/// Bash binds Enter and Ctrl+J to readline macros;
/// `PROMPT_COMMAND` marks a prompt and `PS0` clears the mark.
const BASH_HOOK: &str = r##"__before_enter_mark=x
__before_enter_at_prompt=0
__before_enter_prior=
__before_enter_held=
__before_enter_missing=
__before_enter_session=$$-$RANDOM
__before_enter_maps=(emacs-standard emacs-standard vi-insert vi-insert vi-command vi-command)
__before_enter_keys=('\C-m' '\C-j' '\C-m' '\C-j' '\C-m' '\C-j')
__before_enter_old=()
# Prints how a key is bound in a keymap, as bind reads it back.
__before_enter_binding() {
  local line start="\"$2\":"
  while IFS= read -r line; do
    [[ $line == "$start"* ]] && { printf '%s' "${line#"$start" }"; return; }
  done <<< "$(bind -m "$1" -p; bind -m "$1" -s)"
  while IFS= read -r line; do
    [[ $line == "$start"* ]] && { printf 'x%s' "${line#"$start" }"; return; }
    [[ $line == "\"$2\" "* ]] && { printf 'x%s' "${line#"\"$2\" "}"; return; }
  done <<< "$(bind -m "$1" -X)"
  printf accept-line
}
# Lets the second half of Enter do what Enter did before this hook.
__before_enter_accept() {
  local old=${__before_enter_old[$1]}
  __before_enter_prior+="$READLINE_LINE"$'\n'
  if [[ $old == x* ]]; then
    bind -m "${__before_enter_maps[$1]}" -x "\"\\e[99$1;1~\":${old:1}"
  else
    bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": $old"
  fi
}
__before_enter_check() {
  bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": redraw-current-line"
  local text=$__before_enter_prior$READLINE_LINE
  if (( ! __before_enter_at_prompt )) || [[ -n $__before_enter_held && $text == "$__before_enter_held" ]]; then
    __before_enter_held=
    __before_enter_accept "$1"
    return
  fi
  __before_enter_held=
  if ! type -P before-enter > /dev/null; then
    [[ -n $__before_enter_missing ]] || printf 'before-enter: command not found; commands run without checks\n' >&2
    __before_enter_missing=1
    __before_enter_accept "$1"
    return
  fi
  local out code first count
  out=$(printf '%s\n' "$text" | command before-enter check --shell=bash --session="$__before_enter_session"; printf '|%s' "${PIPESTATUS[1]}")
  code=${out##*|}
  out=${out%$'\n'"|$code"}
  first=${out%%$'\n'*}
  if [[ $code == 0 && $first =~ ^(run|hold)\ [0-9]+$ ]]; then
    out=${out#*$'\n'}
    for (( count = ${first#* }; count > 0; count-- )); do
      printf '%s\n' "${out%%$'\n'*}" >&2
      out=${out#*$'\n'}
    done
    READLINE_LINE=${out#"$__before_enter_prior"}
    READLINE_POINT=${#READLINE_LINE}
    if [[ $first == hold* ]]; then
      __before_enter_held=$out
      return
    fi
  elif [[ $code == 130 || -z $code ]]; then
    return
  fi
  __before_enter_accept "$1"
}
__before_enter_prompt() {
  __before_enter_at_prompt=1
  __before_enter_prior=
}
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  __before_enter_old+=("$(__before_enter_binding "${__before_enter_maps[__before_enter_index]}" "${__before_enter_keys[__before_enter_index]}")")
done
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  bind -m "${__before_enter_maps[__before_enter_index]}" -x "\"\\e[99$__before_enter_index;0~\": __before_enter_check $__before_enter_index"
  bind -m "${__before_enter_maps[__before_enter_index]}" "\"${__before_enter_keys[__before_enter_index]}\": \"\\e[99$__before_enter_index;0~\\e[99$__before_enter_index;1~\""
done
unset __before_enter_index
if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
  PROMPT_COMMAND+=(__before_enter_prompt)
else
  PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__before_enter_prompt"
fi
PS0+='${__before_enter_mark:$((__before_enter_at_prompt = 0, 0)):0}'
"##;

/// What:
/// The zsh hook text.
/// Why:
/// Zsh replaces the `accept-line` widget and calls the widget it replaced;
/// `CONTEXT` keeps it off prompts of `vared` and other widgets.
const ZSH_HOOK: &str = r##"typeset -g __before_enter_held= __before_enter_missing=
typeset -g __before_enter_session=$$-$RANDOM
__before_enter_prompt() { __before_enter_held= }
precmd_functions+=(__before_enter_prompt)
zle -A accept-line __before_enter_old_accept
__before_enter_check() {
  local text=$PREBUFFER$BUFFER out code first count
  if [[ $CONTEXT != (start|cont) || ( -n $__before_enter_held && $text == "$__before_enter_held" ) ]]; then
    __before_enter_held=
    zle __before_enter_old_accept -- "$@"
    return
  fi
  __before_enter_held=
  if ! whence -p before-enter > /dev/null; then
    if [[ -z $__before_enter_missing ]]; then
      zle -I
      print -u2 -r -- 'before-enter: command not found; commands run without checks'
    fi
    __before_enter_missing=1
    zle __before_enter_old_accept -- "$@"
    return
  fi
  out=$(print -r -- "$text" | command before-enter check --shell=zsh --session="$__before_enter_session"; print -rn -- "|$pipestatus[2]")
  code=${out##*|}
  out=${out%$'\n'"|$code"}
  first=${out%%$'\n'*}
  if [[ $code == 0 && $first == (run|hold)' '<-> ]]; then
    out=${out#*$'\n'}
    count=${first#* }
    # zle steps aside, so a message starts on a line of its own below the typed one.
    (( count )) && zle -I
    for (( ; count > 0; count-- )); do
      print -u2 -r -- "${out%%$'\n'*}"
      out=${out#*$'\n'}
    done
    BUFFER=${out#"$PREBUFFER"}
    CURSOR=$#BUFFER
    if [[ $first == hold* ]]; then
      __before_enter_held=$out
      return
    fi
  elif [[ $code == 130 || -z $code ]]; then
    return
  fi
  zle __before_enter_old_accept -- "$@"
}
zle -N accept-line __before_enter_check
"##;

/// What:
/// The fish hook text.
/// Why:
/// Fish binds Enter and Ctrl+J in its default and insert modes;
/// each binding keeps the command it had before by gating it with `and`.
const FISH_HOOK: &str = r##"set -g __before_enter_held
set -g __before_enter_missing
set -g __before_enter_checking
set -g __before_enter_session $fish_pid-(random)
function __before_enter_prompt --on-event fish_prompt
  set -g __before_enter_held
end
# Prints below the typed line; fish then draws the prompt and the line again.
function __before_enter_show
  printf '\n' >&2
  printf '%s\n' $argv >&2
  commandline -f repaint
end
# Does what the key did before this hook.
function __before_enter_accept
  set -l old __before_enter_old_$argv[1]
  for action in $$old
    if contains -- $action (bind --function-names)
      commandline -f $action
    else
      eval $action
    end
  end
end
# fish stops a running function on Ctrl+C, so the line is dropped here, as Ctrl+C at the prompt does.
function __before_enter_interrupted --on-signal INT
  set -q __before_enter_checking[1]; or return
  set -g __before_enter_checking
  commandline --replace ''
  commandline -f repaint
end
function __before_enter_check
  set -l line (commandline | string collect)
  commandline --is-valid
  if test $status -eq 2; or test (status current-command) != fish; or test "$line" = "$__before_enter_held"
    set -g __before_enter_held
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_held
  if not command -q before-enter
    set -q __before_enter_missing[1]; or __before_enter_show 'before-enter: command not found; commands run without checks'
    set -g __before_enter_missing 1
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_checking 1
  set -l out (printf '%s\n' $line | command before-enter check --shell=fish --session=$__before_enter_session)
  set -l code $pipestatus[2]
  set -g __before_enter_checking
  set -l first (string match --regex '^(run|hold) (\d+)$' -- $out[1])
  if test "$code" = 0; and set -q first[3]; and set -q out[(math $first[3] + 2)]
    test $first[3] -gt 0; and __before_enter_show $out[2..(math $first[3] + 1)]
    set -l new (string join \n -- $out[(math $first[3] + 2)..-1] | string collect)
    test "$new" = "$line"; or commandline --replace -- $new
    if test $first[2] = hold
      set -g __before_enter_held $new
      return
    end
  else if test "$code" = 130; or test -z "$code"
    return
  end
  __before_enter_accept $argv[1]
end
set -l index 0
for mode in default insert
  for key in enter ctrl-j
    set index (math $index + 1)
    set -g __before_enter_old_$index execute
    set -l old (bind --mode $mode --user $key 2> /dev/null | string replace --regex "^bind (?:(?:-M|-m|--mode|--sets-mode) \S+ )*$key " '')
    test -n "$old[1]"; and eval "set -g __before_enter_old_$index $old[1]"
    bind --mode $mode $key "__before_enter_check $index"
  end
end
"##;
