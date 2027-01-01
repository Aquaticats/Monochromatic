# What `before-enter init bash` prints.
# Enter runs two steps: the first asks before-enter about the line, the second accepts it or does nothing.
# bash cannot accept a line from inside a function, so the first step sets what the second one does.
# Only there so that `PS0` at the end of this file has a variable to look at.
__before_enter_mark=x
# 1 while bash waits for a command.
# At a `read` prompt it is 0,
# and Enter there is not checked.
__before_enter_at_prompt=0
# The earlier lines of a command that is not finished yet.
__before_enter_prior=
# Set once the person was told that the program is missing.
__before_enter_missing=
# Names this shell,
# so each mistake in a rule file is told to it once.
# `$$` is its process number.
__before_enter_session=$$-$RANDOM
# Enter and Ctrl+J in each of the keymaps of bash;
# an entry here and the one at the same place below belong together.
__before_enter_maps=(emacs-standard emacs-standard vi-insert vi-insert vi-command vi-command)
__before_enter_keys=('\C-m' '\C-j' '\C-m' '\C-j' '\C-m' '\C-j')
# Prints how a key is bound in a keymap, as bind reads it back.
__before_enter_binding() {
  # `bind -p` lists keys with a readline command,
  # `bind -s` those that type other keys,
  # and `bind -X` those that run shell code.
  local line start="\"$2\":"
  while IFS= read -r line; do
    [[ $line == "$start"* ]] && { printf '%s' "${line#"$start" }"; return; }
  done <<< "$(bind -m "$1" -p; bind -m "$1" -s)"
  while IFS= read -r line; do
    # The `x` in front says that the rest is shell code.
    [[ $line == "$start"* ]] && { printf 'x%s' "${line#"$start" }"; return; }
    [[ $line == "\"$2\" "* ]] && { printf 'x%s' "${line#"\"$2\" "}"; return; }
  done <<< "$(bind -m "$1" -X)"
  # A key without any entry is Enter as bash brings it.
  printf accept-line
}
# Lets the second half of Enter do what Enter did before this hook.
__before_enter_accept() {
  local old=${__before_enter_old[$1]}
  # If the command is not finished,
  # the next check needs this line as well.
  __before_enter_prior+="$READLINE_LINE"$'\n'
  # The second half of Enter is a key nobody can type;
  # here it gets to do what Enter did before.
  if [[ $old == x* ]]; then
    bind -m "${__before_enter_maps[$1]}" -x "\"\\e[99$1;1~\":${old:1}"
  else
    bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": $old"
  fi
}
# Asks before-enter about the line.
# `$1` says which key it was;
# `$2` is only there for `$_`,
# see where the keys are bound.
__before_enter_check() {
  # How the last command ended, which a prompt may show.
  local status=$?
  # Until the answer is known the second half only draws the line again,
  # so nothing runs when this function ends early.
  bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": redraw-current-line"
  # The program gets the whole command so far,
  # with the new text at the end.
  local text=$__before_enter_prior$READLINE_LINE
  # A blank line runs nothing.
  if (( ! __before_enter_at_prompt )) || [[ $text != *[![:space:]]* ]]; then
    __before_enter_accept "$1"
    return
  fi
  # `type -P` looks for a program of that name and ignores functions and aliases.
  if ! type -P before-enter > /dev/null; then
    [[ -n $__before_enter_missing ]] || printf 'before-enter: command not found; commands run without checks\n' >&2
    __before_enter_missing=1
    __before_enter_accept "$1"
    return
  fi
  # Everything but the line ends is taken out,
  # so this has one letter for each line that bash already has.
  local earlier=${__before_enter_prior//[!$'\n']/}
  local out count
  local -a lines
  local -a call=(before-enter check --shell=bash --hook=HOOK_MARK --session="$__before_enter_session" --earlier-lines="${#earlier}")
  # Command substitution drops line ends at the end of what it catches,
  # so the exit code behind `|` keeps them in.
  out=$(printf '%s\n' "$text" | command "${call[@]}" --ask-later; printf '|%s' "${PIPESTATUS[1]}")
  if [[ $out == $'ask\n|0' ]]; then
    # A rule holds the line, and the program asks on the terminal.
    # bash has cleared the line on the screen by now,
    # so the program gets the prompt and draws both above its question.
    # An unfinished command goes on behind the other prompt,
    # and only the last row of a prompt was cleared.
    local prompt=${PS1-}
    (( ! ${#earlier} )) || prompt=${PS2-}
    (exit "$status")
    prompt=${prompt@P}
    # The answer comes when the person has decided.
    out=$(printf '%s\n' "$text" | command "${call[@]}" --ask --prompt="${prompt##*$'\n'}"; printf '|%s' "${PIPESTATUS[1]}")
  fi
  mapfile -t lines <<< "$out"
  # `ask` comes before the answer when the program asks the person.
  local asked=
  if [[ ${lines[0]} == ask ]]; then
    asked=1
    lines=("${lines[@]:1}")
  fi
  # A whole answer is `run`, `edit` or `drop` with the number of messages,
  # these messages,
  # the text to use and the exit code in a line of its own.
  # Anything else is no answer,
  # and the line runs as it was typed.
  if [[ ${lines[-1]} == '|0' && ${lines[0]} =~ ^(run|edit|drop)\ (0|[1-9][0-9]{0,3})$ ]] && (( ${#lines[@]} > BASH_REMATCH[2] + ${#earlier} + 2 )); then
    count=${BASH_REMATCH[2]}
    # bash has cleared the line on the screen by now,
    # so messages can simply be printed.
    (( count )) && printf '%s\n' "${lines[@]:1:count}" >&2
    # The text begins behind the messages and the earlier lines,
    # which bash already has.
    count=$(( count + ${#earlier} + 1 ))
    printf -v out '%s\n' "${lines[@]:count:${#lines[@]} - count - 1}"
    # `READLINE_LINE` is the line being edited.
    READLINE_LINE=${out%$'\n'}
    READLINE_POINT=${#READLINE_LINE}
    # The second half still only draws the line,
    # so a line to edit and the empty one after a drop stay at the prompt.
    case ${lines[0]} in
      run*) __before_enter_accept "$1" ;;
      # With vi keys the next command is typed and not read as keys that move and delete.
      drop*) [[ ${__before_enter_maps[$1]} != vi-command ]] || bind -m vi-command "\"\e[99$1;1~\": vi-insertion-mode" ;;
    esac
    return 0
  fi
  # The program ended without an answer.
  # When it had asked,
  # nobody has agreed to the line,
  # and Ctrl+C says that it is not to run.
  # What the question has changed is put back:
  # its rows go,
  # the cursor is shown,
  # long rows are wrapped,
  # and Ctrl+C works again.
  if [[ -n $asked || -z $out || ${lines[-1]} == *'|130' ]]; then
    printf '\e7\r\n\e[J\e8\e[?25h\e[?7h' >&2
    stty isig iexten opost < /dev/tty 2> /dev/null
    return 0
  fi
  __before_enter_accept "$1"
}
# bash calls this in front of every prompt for a new command,
# also after Ctrl+C.
__before_enter_prompt() {
  __before_enter_at_prompt=1
  __before_enter_prior=
}
# Puts the check in front of Enter.
# A start file can be loaded again in the same shell,
# so everything in here looks first whether it is done.
__before_enter_load() {
  local index old
  # What each key did has to be read before any of them is changed,
  # because one may lead to another.
  for index in "${!__before_enter_maps[@]}"; do
    old=$(__before_enter_binding "${__before_enter_maps[index]}" "${__before_enter_keys[index]}")
    [[ $old == *"\\e[99$index;0~"* ]] || __before_enter_old[index]=$old
  done
  # Enter now types two keys nobody has:
  # the first runs the check,
  # and the second does what the check decided.
  # bash remembers the last argument of a command in `$_`,
  # and the check hands it back by having it as its own last argument.
  for index in "${!__before_enter_maps[@]}"; do
    bind -m "${__before_enter_maps[index]}" -x "\"\\e[99$index;0~\": __before_enter_check $index \"\$_\""
    bind -m "${__before_enter_maps[index]}" "\"${__before_enter_keys[index]}\": \"\\e[99$index;0~\\e[99$index;1~\""
  done
  # A person can have one command in `PROMPT_COMMAND` or a list of them,
  # and either is kept.
  if [[ ${PROMPT_COMMAND[*]-} != *__before_enter_prompt* ]]; then
    if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
      PROMPT_COMMAND+=(__before_enter_prompt)
    else
      PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__before_enter_prompt"
    fi
  fi
  # bash reads `PS0` right before it runs a command.
  # The part in `$((...))` sets the variable to 0,
  # and the rest makes the whole thing print nothing.
  [[ ${PS0-} == *__before_enter_mark* ]] || PS0+='${__before_enter_mark:$((__before_enter_at_prompt = 0, 0)):0}'
}
# Without a person at the keyboard there is no Enter,
# and bash would complain about the keys.
[[ $- != *i* ]] || __before_enter_load
