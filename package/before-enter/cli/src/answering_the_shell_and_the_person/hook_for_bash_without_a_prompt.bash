# What `before-enter init bash --without-a-prompt` prints.
# bash reads this file before the command it was started for (`bash -c`) when `BASH_ENV` names it.
# A script file has no such command,
# and nothing happens there.
if [[ -n ${BASH_EXECUTION_STRING+x} ]]; then
  # A login can lose the folders a person added to PATH, so the usual places are tried as well.
  for __before_enter_program in "$(type -P before-enter)" "${HOME-}/.local/bin/before-enter" "${HOME-}/.cargo/bin/before-enter"; do
    [[ -x $__before_enter_program ]] && break
    __before_enter_program=
  done
  # The answer is a word and a count, that many lines of messages, and the line to use.
  # A failure gives no answer, and the command runs as it was given.
  # The `x` at the end keeps the line ends in front of it, which bash would drop.
  if [[ -n $__before_enter_program ]] && __before_enter_answer=$(printf '%s\n' "$BASH_EXECUTION_STRING" | "$__before_enter_program" check --shell=bash --nobody-to-ask 2> /dev/null && printf x); then
    __before_enter_answer=${__before_enter_answer%$'\n'x}
    __before_enter_word=${__before_enter_answer%%[[:space:]]*}
    __before_enter_rest=${__before_enter_answer#*$'\n'}
    __before_enter_count=${__before_enter_answer%%$'\n'*}
    __before_enter_count=${__before_enter_count#* }
    __before_enter_rules=
    while [[ $__before_enter_count == [1-9]* ]]; do
      __before_enter_message=${__before_enter_rest%%$'\n'*}
      printf '%s\n' "$__before_enter_message" >&2
      [[ $__before_enter_message == 'before-enter: rule "'* ]] && __before_enter_rules+="; ${__before_enter_message#before-enter: }"
      __before_enter_rest=${__before_enter_rest#*$'\n'}
      __before_enter_count=$((__before_enter_count - 1))
    done
    if [[ $__before_enter_word == stop ]]; then
      # Many programs throw this error output away, so what was stopped can be read later:
      # when, which program, and which rule. The command is left out, because it can hold a secret.
      __before_enter_folder=${XDG_STATE_HOME:-${HOME-}/.local/state}/monochromatic-dev/before-enter
      { read -r __before_enter_caller < "/proc/$PPID/comm"; } 2> /dev/null || __before_enter_caller='a program that is gone'
      { mkdir -p -- "$__before_enter_folder" && printf '%(%FT%T%z)T %s (process %s)%s\n' -1 "$__before_enter_caller" "$PPID" "$__before_enter_rules" >> "$__before_enter_folder/stopped-commands.log"; } 2> /dev/null
      # 126 is what a shell gives for a command that was found and could not be run.
      exit 126
    fi
    if [[ $__before_enter_word == run && $__before_enter_rest != "$BASH_EXECUTION_STRING" ]]; then
      # The changed line runs in this same shell, so its arguments and options stay.
      # Only `-e` is off while bash reads this file, so it is switched on again.
      [[ $- == *e* ]] && __before_enter_rest="set -e"$'\n'"$__before_enter_rest"
      eval "unset \${!__before_enter_*}"$'\n'"$__before_enter_rest"
      exit
    fi
  fi
  unset "${!__before_enter_@}"
fi
