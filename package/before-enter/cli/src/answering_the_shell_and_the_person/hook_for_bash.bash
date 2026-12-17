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
# The text a rule held.
# Enter on the same text runs it without asking again.
__before_enter_held=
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
# What each of these keys did before.
__before_enter_old=()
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
__before_enter_check() {
  # Until the answer is known the second half only draws the line again,
  # so nothing runs when this function ends early.
  bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": redraw-current-line"
  # The program gets the whole command so far,
  # with the new line at the end.
  local text=$__before_enter_prior$READLINE_LINE
  if (( ! __before_enter_at_prompt )) || [[ -n $__before_enter_held && $text == "$__before_enter_held" ]]; then
    __before_enter_held=
    __before_enter_accept "$1"
    return
  fi
  __before_enter_held=
  # `type -P` looks for a program of that name and ignores functions and aliases.
  if ! type -P before-enter > /dev/null; then
    [[ -n $__before_enter_missing ]] || printf 'before-enter: command not found; commands run without checks\n' >&2
    __before_enter_missing=1
    __before_enter_accept "$1"
    return
  fi
  local out code first count
  # Command substitution drops line ends at the end of what it catches,
  # so the exit code behind `|` keeps them in.
  out=$(printf '%s\n' "$text" | command before-enter check --shell=bash --session="$__before_enter_session"; printf '|%s' "${PIPESTATUS[1]}")
  code=${out##*|}
  out=${out%$'\n'"|$code"}
  # The first line of the answer:
  # `run` or `hold`,
  # and how many lines of messages follow.
  first=${out%%$'\n'*}
  # Any other answer is no answer,
  # and the line runs as it was typed.
  if [[ $code == 0 && $first =~ ^(run|hold)\ [0-9]+$ ]]; then
    out=${out#*$'\n'}
    # bash has cleared the line on the screen by now,
    # so messages can simply be printed.
    for (( count = ${first#* }; count > 0; count-- )); do
      printf '%s\n' "${out%%$'\n'*}" >&2
      out=${out#*$'\n'}
    done
    # `READLINE_LINE` is the line being edited.
    # The earlier lines are cut off,
    # because bash already has them.
    READLINE_LINE=${out#"$__before_enter_prior"}
    READLINE_POINT=${#READLINE_LINE}
    # The second half still only draws the line,
    # so it stays at the prompt.
    if [[ $first == hold* ]]; then
      __before_enter_held=$out
      return
    fi
  # Ctrl+C ended the program,
  # and then the line is not to run.
  elif [[ $code == 130 || -z $code ]]; then
    return
  fi
  __before_enter_accept "$1"
}
__before_enter_prompt() {
  # bash calls this in front of every prompt for a new command.
  __before_enter_at_prompt=1
  __before_enter_prior=
}
# What each key did has to be read before any of them is changed,
# because one may lead to another.
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  __before_enter_old+=("$(__before_enter_binding "${__before_enter_maps[__before_enter_index]}" "${__before_enter_keys[__before_enter_index]}")")
done
# Enter now types two keys nobody has:
# the first runs the check,
# and the second does what the check decided.
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  bind -m "${__before_enter_maps[__before_enter_index]}" -x "\"\\e[99$__before_enter_index;0~\": __before_enter_check $__before_enter_index"
  bind -m "${__before_enter_maps[__before_enter_index]}" "\"${__before_enter_keys[__before_enter_index]}\": \"\\e[99$__before_enter_index;0~\\e[99$__before_enter_index;1~\""
done
unset __before_enter_index
# A person can have one command in `PROMPT_COMMAND` or a list of them,
# and either is kept.
if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
  PROMPT_COMMAND+=(__before_enter_prompt)
else
  PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__before_enter_prompt"
fi
# bash reads `PS0` right before it runs a command.
# The part in `$((...))` sets the variable to 0,
# and the rest makes the whole thing print nothing.
PS0+='${__before_enter_mark:$((__before_enter_at_prompt = 0, 0)):0}'
