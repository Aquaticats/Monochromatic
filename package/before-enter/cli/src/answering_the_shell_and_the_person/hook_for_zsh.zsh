# What `before-enter init zsh` prints.
# zsh calls the widget `accept-line` on Enter; this one takes its place and calls the earlier one when the line may run.
# The text a rule held,
# and whether the person was told that the program is missing.
typeset -g __before_enter_held= __before_enter_missing=
# Names this shell,
# so each mistake in a rule file is told to it once.
# `$$` is its process number.
typeset -g __before_enter_session=$$-$RANDOM
__before_enter_prompt() { __before_enter_held= }
# zsh calls these in front of every prompt.
# A held line counts only at the prompt where it was held.
precmd_functions+=(__before_enter_prompt)
# Keeps whatever Enter did before under another name.
zle -A accept-line __before_enter_old_accept
__before_enter_check() {
  # `PREBUFFER` holds the earlier lines of an unfinished command and `BUFFER` the line being edited.
  local text=$PREBUFFER$BUFFER out code first count
  # `start` and `cont` mean that a command is being typed;
  # an answer to `vared` or a search is something else.
  if [[ $CONTEXT != (start|cont) || ( -n $__before_enter_held && $text == "$__before_enter_held" ) ]]; then
    __before_enter_held=
    zle __before_enter_old_accept -- "$@"
    return
  fi
  __before_enter_held=
  # `whence -p` looks for a program of that name and ignores functions and aliases.
  if ! whence -p before-enter > /dev/null; then
    if [[ -z $__before_enter_missing ]]; then
      # Tells the line editor that something will be printed,
      # so it draws the prompt again below it.
      zle -I
      print -u2 -r -- 'before-enter: command not found; commands run without checks'
    fi
    __before_enter_missing=1
    zle __before_enter_old_accept -- "$@"
    return
  fi
  # Command substitution drops line ends at the end of what it catches,
  # so the exit code behind `|` keeps them in.
  out=$(print -r -- "$text" | command before-enter check --shell=zsh --session="$__before_enter_session"; print -rn -- "|$pipestatus[2]")
  code=${out##*|}
  out=${out%$'\n'"|$code"}
  # The first line of the answer:
  # `run` or `hold`,
  # and how many lines of messages follow.
  first=${out%%$'\n'*}
  # Any other answer is no answer,
  # and the line runs as it was typed.
  if [[ $code == 0 && $first == (run|hold)' '<-> ]]; then
    out=${out#*$'\n'}
    count=${first#* }
    # zle steps aside, so a message starts on a line of its own below the typed one.
    (( count )) && zle -I
    for (( ; count > 0; count-- )); do
      print -u2 -r -- "${out%%$'\n'*}"
      out=${out#*$'\n'}
    done
    # The earlier lines are cut off,
    # because zsh already has them.
    BUFFER=${out#"$PREBUFFER"}
    CURSOR=$#BUFFER
    # Leaving without accepting keeps the line at the prompt.
    if [[ $first == hold* ]]; then
      __before_enter_held=$out
      return
    fi
  # Ctrl+C ended the program,
  # and then the line is not to run.
  elif [[ $code == 130 || -z $code ]]; then
    return
  fi
  # The line may run,
  # so Enter does what it did before.
  zle __before_enter_old_accept -- "$@"
}
zle -N accept-line __before_enter_check
