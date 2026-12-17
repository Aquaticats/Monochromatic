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
__before_enter_missing=0
__before_enter_session=$$-$RANDOM
__before_enter_noop() { :; }
__before_enter_binding() {
  local key=$1 line prefix action lines
  prefix="\"$key\": "
  lines=$(bind -p; bind -s)
  while IFS= read -r line; do
    if [[ $line == "$prefix"* ]]; then
      printf 'b%s' "${line#"$prefix"}"
      return
    fi
  done <<< "$lines"
  prefix="\"$key\" "
  lines=$(bind -X)
  while IFS= read -r line; do
    if [[ $line == "$prefix"* ]]; then
      eval "action=${line#"$prefix"}"
      printf 'x%s' "$action"
      return
    fi
  done <<< "$lines"
  printf 'baccept-line'
}
__before_enter_set_finish_noop() {
  bind -x "\"$1\": __before_enter_noop"
}
__before_enter_set_finish_original() {
  local key=$1 spec=$2 kind=${spec:0:1} action=${spec:1}
  if [[ $kind == x ]]; then
    bind -x "\"$key\": $action"
  else
    bind "\"$key\": $action"
  fi
}
__before_enter_enter_spec=$(__before_enter_binding '\C-m')
__before_enter_j_spec=$(__before_enter_binding '\C-j')
__before_enter_hook() {
  local spec=$1 finish=$2 text out status rest decision body
  __before_enter_set_finish_noop "$finish"
  if [[ $__before_enter_at_prompt -ne 1 ]]; then
    __before_enter_set_finish_original "$finish" "$spec"
    return
  fi
  text="${__before_enter_prior}${READLINE_LINE}"
  if [[ -n $__before_enter_held && $text == "$__before_enter_held" ]]; then
    __before_enter_held=
    __before_enter_prior+="$READLINE_LINE"$'\n'
    __before_enter_set_finish_original "$finish" "$spec"
    return
  fi
  __before_enter_held=
  if ! command -v before-enter >/dev/null 2>&1; then
    if (( __before_enter_missing == 0 )); then
      printf 'before-enter: command not found; commands run without checks\n' >&2
      __before_enter_missing=1
    fi
    __before_enter_prior+="$READLINE_LINE"$'\n'
    __before_enter_set_finish_original "$finish" "$spec"
    return
  fi
  out=$( { printf '%s\n' "$text" | command before-enter check --shell=bash --session="$__before_enter_session"; printf '|%s' "$?"; } )
  status=${out##*|}
  rest=${out%|*}
  rest=${rest%$'\n'}
  decision=${rest%%$'\n'*}
  body=${rest#*$'\n'}
  if [[ $status == 130 ]]; then
    return
  fi
  if [[ $status != 0 || ( $decision != run && $decision != hold ) ]]; then
    __before_enter_prior+="$READLINE_LINE"$'\n'
    __before_enter_set_finish_original "$finish" "$spec"
    return
  fi
  if [[ $decision == hold ]]; then
    __before_enter_held=$text
    return
  fi
  READLINE_LINE=${body#"$__before_enter_prior"}
  READLINE_POINT=${#READLINE_LINE}
  __before_enter_prior+="$READLINE_LINE"$'\n'
  __before_enter_set_finish_original "$finish" "$spec"
}
__before_enter_enter() { __before_enter_hook "$__before_enter_enter_spec" '\C-x\C-q'; }
__before_enter_j() { __before_enter_hook "$__before_enter_j_spec" '\C-x\C-r'; }
bind -x '"\C-x\C-p": __before_enter_enter'
bind -x '"\C-x\C-o": __before_enter_j'
bind '"\C-m": "\C-x\C-p\C-x\C-q"'
bind '"\C-j": "\C-x\C-o\C-x\C-r"'
__before_enter_prompt() {
  __before_enter_at_prompt=1
  __before_enter_prior=
  __before_enter_held=
}
if [[ $(declare -p PROMPT_COMMAND 2>/dev/null) == "declare -a"* ]]; then
  PROMPT_COMMAND+=(__before_enter_prompt)
else
  PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__before_enter_prompt"
fi
PS0="${PS0}"'${__before_enter_mark:$((__before_enter_at_prompt=0,0)):0}'
"##;

/// What:
/// The zsh hook text.
/// Why:
/// Zsh replaces the `accept-line` widget and calls the widget it replaced;
/// `CONTEXT` keeps it off prompts of `vared` and other widgets.
const ZSH_HOOK: &str = r##"typeset -g __before_enter_held=
typeset -g __before_enter_missing=0
typeset -g __before_enter_session=$$-$RANDOM
__before_enter_precmd() { __before_enter_held=; }
precmd_functions+=(__before_enter_precmd)
zle -A accept-line __before_enter_previous_accept
__before_enter_accept() {
  if [[ $CONTEXT == (start|cont) ]]; then
    local text="$PREBUFFER$BUFFER"
    if [[ -n $__before_enter_held && $text == "$__before_enter_held" ]]; then
      __before_enter_held=
      zle __before_enter_previous_accept -- "$@"
      return
    fi
    __before_enter_held=
    if ! command -v before-enter >/dev/null 2>&1; then
      if (( __before_enter_missing == 0 )); then
        print -u2 -r -- 'before-enter: command not found; commands run without checks'
        __before_enter_missing=1
      fi
      zle __before_enter_previous_accept -- "$@"
      return
    fi
    local out_text state_text rest_text decision_text body_text
    out_text=$( { print -r -- "$text" | command before-enter check --shell=zsh --session="$__before_enter_session"; print -rn -- "|$?"; } )
    state_text=${out_text##*|}
    rest_text=${out_text%|*}
    rest_text=${rest_text%$'\n'}
    decision_text=${rest_text%%$'\n'*}
    body_text=${rest_text#*$'\n'}
    if [[ $state_text == 130 ]]; then
      return
    fi
    if [[ $state_text != 0 || ( $decision_text != run && $decision_text != hold ) ]]; then
      zle __before_enter_previous_accept -- "$@"
      return
    fi
    if [[ $decision_text == hold ]]; then
      __before_enter_held=$text
      return
    fi
    BUFFER=${body_text#"$PREBUFFER"}
    CURSOR=$#BUFFER
    zle __before_enter_previous_accept -- "$@"
    return
  fi
  zle __before_enter_previous_accept -- "$@"
}
zle -N accept-line __before_enter_accept
"##;

/// What:
/// The fish hook text.
/// Why:
/// Fish binds Enter and Ctrl+J in its default and insert modes;
/// each binding keeps the command it had before by gating it with `and`.
const FISH_HOOK: &str = r##"set -g __before_enter_held ''
set -g __before_enter_missing 0
set -g __before_enter_session $fish_pid-(random)
set -g __before_enter_previous_index 1
function __before_enter_precmd --on-event fish_prompt
  set -g __before_enter_held ''
end
function __before_enter_run_previous
  eval "$__before_enter_previous_code[$__before_enter_previous_index]"
end
function __before_enter_hook
  set -l line (commandline | string collect)
  commandline --is-valid
  set -l valid_status $status
  if test $valid_status -eq 2
    __before_enter_run_previous
    return 0
  end
  if test (status current-command) != fish
    __before_enter_run_previous
    return 0
  end
  if test -n "$__before_enter_held"; and test "$line" = "$__before_enter_held"
    set -g __before_enter_held ''
    __before_enter_run_previous
    return 0
  end
  set -g __before_enter_held ''
  if not command -q before-enter
    if test $__before_enter_missing -eq 0
      echo 'before-enter: command not found; commands run without checks' >&2
      set -g __before_enter_missing 1
    end
    __before_enter_run_previous
    return 0
  end
  set -l out (begin
    printf '%s\n' "$line" | command before-enter check --shell=fish --session="$__before_enter_session"
    set -l code $pipestatus[2]
    printf '|%s' $code
  end | string collect -N)
  set -l parts (string split \n -- "$out")
  if test (count $parts) -lt 3; or not string match -qr '^\|[0-9]+$' -- "$parts[-1]"
    __before_enter_run_previous
    return 0
  end
  set -l status_text (string sub -s 2 -- "$parts[-1]")
  set -l decision $parts[1]
  set -l body_parts $parts[2..-2]
  set -l body (string join \n -- $body_parts | string collect -N --allow-empty)
  if test "$status_text" = 130
    return 1
  end
  if test "$status_text" != 0
    __before_enter_run_previous
    return 0
  end
  if test "$decision" != run; and test "$decision" != hold
    __before_enter_run_previous
    return 0
  end
  if test "$decision" = hold
    set -g __before_enter_held "$line"
    return 1
  end
  commandline --replace -- "$body"
  __before_enter_run_previous
  return 0
end
set -g __before_enter_previous_code
set -l __before_enter_input_functions (bind --function-names)
set -l __before_enter_index 0
for __before_enter_mode in default insert
  for __before_enter_key in enter ctrl-j
    set __before_enter_index (math $__before_enter_index + 1)
    set -l __before_enter_old (bind -M $__before_enter_mode --user $__before_enter_key 2>/dev/null | string collect)
    set -l __before_enter_tokens execute
    if test -n "$__before_enter_old"
      if test "$__before_enter_key" = enter
        set __before_enter_old (string replace -r '^bind( -M \S+)? enter ' '' -- "$__before_enter_old")
      else
        set __before_enter_old (string replace -r '^bind( -M \S+)? ctrl-j ' '' -- "$__before_enter_old")
      end
      set __before_enter_tokens
      eval "set __before_enter_tokens $__before_enter_old"
    end
    set -l __before_enter_code_lines
    for __before_enter_token in $__before_enter_tokens
      if contains -- "$__before_enter_token" $__before_enter_input_functions
        set -a __before_enter_code_lines "commandline -f $__before_enter_token"
      else
        set -a __before_enter_code_lines "$__before_enter_token"
      end
    end
    if test (count $__before_enter_code_lines) -eq 0
      set __before_enter_code_lines "commandline -f execute"
    end
    set -g __before_enter_previous_code $__before_enter_previous_code (string join \n -- $__before_enter_code_lines | string collect -N)
    bind -M $__before_enter_mode $__before_enter_key "set -g __before_enter_previous_index $__before_enter_index; __before_enter_hook"
  end
end
"##;
