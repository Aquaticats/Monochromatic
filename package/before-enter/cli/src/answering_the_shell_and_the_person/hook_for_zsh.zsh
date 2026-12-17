# What `before-enter init zsh` prints.
# zsh calls the widget `accept-line` on Enter; this one takes its place and calls the earlier one when the line may run.
typeset -g __before_enter_held= __before_enter_missing=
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
