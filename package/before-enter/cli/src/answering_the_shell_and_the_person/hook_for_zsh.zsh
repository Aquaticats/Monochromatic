# What `before-enter init zsh` prints.
# zsh calls the widget `accept-line` on Enter; this one takes its place and calls the earlier one when the line may run.
# Set once the person was told that the program is missing.
typeset -g __before_enter_missing=
# Names this shell,
# so each mistake in a rule file is told to it once.
# `$$` is its process number.
typeset -g __before_enter_session=$$-$RANDOM
# Asks before-enter about the line, prints the messages and puts in the new text.
# Success means that the line may run.
__before_enter_ask() {
  # Options that the person set for their own code would change what the code in here means.
  emulate -L zsh
  # `PREBUFFER` holds the earlier lines of an unfinished command and `BUFFER` the text being edited.
  local text=$PREBUFFER$BUFFER out count
  # `start` and `cont` mean that a command is being typed;
  # an answer to `vared` or a search is something else.
  # A blank line runs nothing.
  if [[ ( $CONTEXT != start && $CONTEXT != cont ) || $text != *[![:space:]]* ]]; then
    return 0
  fi
  # `whence -p` looks for a program of that name and ignores functions and aliases.
  if ! whence -p before-enter > /dev/null; then
    if [[ -z $__before_enter_missing ]]; then
      # Tells the line editor that something will be printed,
      # so it draws the prompt again below it.
      zle -I
      print -u2 -r -- 'before-enter: command not found; commands run without checks'
    fi
    __before_enter_missing=1
    return 0
  fi
  # Everything but the line ends is taken out,
  # so this has one letter for each line that zsh already has.
  local earlier=${PREBUFFER//[!$'\n']/}
  local -a lines
  # When a rule holds the line the program asks on the terminal,
  # and the answer comes when the person has decided.
  # It draws below the cursor,
  # so the cursor has to stand at the end of the text;
  # `zle -R` draws it there now.
  CURSOR=${#BUFFER}
  zle -R
  # Command substitution drops line ends at the end of what it catches,
  # so the exit code behind `|` keeps them in.
  out=$(print -r -- "$text" | command before-enter check --shell=zsh --hook=HOOK_MARK --session="$__before_enter_session" --earlier-lines=${#earlier} --ask; print -rn -- "|${pipestatus[2]}")
  # `(f)` splits at line ends,
  # and `(@)` keeps empty lines.
  lines=("${(@f)out}")
  # Something from outside has ended the program:
  # Ctrl+C,
  # a closed terminal,
  # or a system without memory.
  # It may have been asking,
  # so nobody has agreed to the line and it stays at the prompt.
  # The codes show the cursor and wrap long rows again,
  # which the question had changed.
  case $out in
    ''|*'|129'|*'|130'|*'|137'|*'|143')
      print -u2 -n '\e[?25h\e[?7h'
      return 1
      ;;
  esac
  # A whole answer is `run`, `edit` or `drop` with the number of messages,
  # these messages,
  # the text to use and the exit code in a line of its own.
  # Anything else is no answer,
  # and the line runs as it was typed.
  count=${lines[1]#* }
  if [[ ${lines[-1]} != '|0' || ( ${lines[1]} != "run $count" && ${lines[1]} != "edit $count" && ${lines[1]} != "drop $count" ) ]]; then
    return 0
  fi
  if [[ -z $count || $count == *[!0-9]* || ${#count} -gt 4 ]] || (( ${#lines} < count + ${#earlier} + 3 )); then
    return 0
  fi
  if (( count )); then
    # zle steps aside, so a message starts on a line of its own below the typed one.
    zle -I
    print -u2 -rl -- "${(@)lines[2,count + 1]}"
  fi
  # The text begins behind the messages and the earlier lines,
  # which zsh already has.
  # `(F)` puts line ends between the lines again.
  BUFFER="${(F)lines[count + ${#earlier} + 2,-2]}"
  CURSOR=${#BUFFER}
  # A line to edit and the empty one after a drop stay at the prompt.
  [[ ${lines[1]} == run* ]]
}
# Takes the place of `accept-line`.
# It leaves the options alone,
# because what Enter did before runs in here.
__before_enter_check() {
  # After a start file was loaded again,
  # a widget of another tool can lead back to this one.
  # The variables of a function are seen by everything it calls,
  # and that is how the second call knows.
  if [[ -n ${__before_enter_accepting-} ]]; then
    zle .accept-line -- "$@"
    return
  fi
  # Leaving without accepting keeps the line at the prompt.
  __before_enter_ask || return 0
  local __before_enter_accepting=1
  zle __before_enter_old_accept -- "$@"
}
# A start file can be loaded again in the same shell,
# and then this is done already.
# Keeps whatever Enter did before under another name.
[[ ${widgets[accept-line]} == user:__before_enter_check ]] || zle -A accept-line __before_enter_old_accept
zle -N accept-line __before_enter_check
