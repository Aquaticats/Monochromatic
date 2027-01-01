# What `before-enter init bash --without-a-prompt` prints.
# bash reads this file before the command it was started for (`bash -c`) when `BASH_ENV` names it.
# A script file has no such command,
# and nothing happens there.
if [[ -n ${BASH_EXECUTION_STRING+x} ]] && command -v before-enter > /dev/null 2>&1; then
  # The answer is a word and a count, that many lines of messages, and the line to use.
  # A failure gives no answer, and the command runs as it was given.
  # The `x` at the end keeps the line ends in front of it, which bash would drop.
  if __before_enter_answer=$(printf '%s\n' "$BASH_EXECUTION_STRING" | before-enter check --shell=bash --nobody-to-ask 2> /dev/null && printf x); then
    __before_enter_answer=${__before_enter_answer%$'\n'x}
    __before_enter_word=${__before_enter_answer%%[[:space:]]*}
    __before_enter_rest=${__before_enter_answer#*$'\n'}
    __before_enter_count=${__before_enter_answer%%$'\n'*}
    __before_enter_count=${__before_enter_count#* }
    while [[ $__before_enter_count == [1-9]* ]]; do
      printf '%s\n' "${__before_enter_rest%%$'\n'*}" >&2
      __before_enter_rest=${__before_enter_rest#*$'\n'}
      __before_enter_count=$((__before_enter_count - 1))
    done
    # 126 is what a shell gives for a command that was found and could not be run.
    [[ $__before_enter_word == stop ]] && exit 126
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
