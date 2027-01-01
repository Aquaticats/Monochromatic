# What `before-enter init bash --without-a-prompt` prints.
# bash reads this file before the command it was started for (`bash -c`),
# because `BASH_ENV` or a line in `~/.bashrc` names it.
# A script file has no such command, and nothing happens there.
# One shell can read it twice, and the command can read `~/.bashrc` itself,
# so a shell that was checked keeps its own process number.
if [[ -n ${BASH_EXECUTION_STRING+x} && ${__before_enter_checked-} != "$$" ]]; then
  # A login can lose the folders a person added to PATH, so the usual places are tried as well.
  for __before_enter_program in "$(type -P before-enter)" "${HOME-}/.local/bin/before-enter" "${HOME-}/.cargo/bin/before-enter"; do
    [[ -x $__before_enter_program ]] && break
    __before_enter_program=
  done
  # The answer is a word and a count, that many lines of messages, and the line to use.
  # A failure gives no answer, and the command runs as it was given.
  # The `x` at the end keeps the line ends in front of it, which bash would drop.
  if [[ -n $__before_enter_program ]] && __before_enter_answer=$(printf '%s\n' "$BASH_EXECUTION_STRING" | "$__before_enter_program" check --shell=bash --nobody-to-ask --shell-process="$$" 2> /dev/null && printf x); then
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
      # This same shell starts again with the changed line in place of the old one,
      # so its options, its arguments and its other start files count as before.
      mapfile -d '' -t __before_enter_words < "/proc/$$/cmdline"
      for __before_enter_place in "${!__before_enter_words[@]}"; do
        [[ $__before_enter_place != 0 && ${__before_enter_words[__before_enter_place]} == "$BASH_EXECUTION_STRING" ]] || continue
        __before_enter_words[__before_enter_place]=$__before_enter_rest
        export __before_enter_checked=$$
        exec -a "${__before_enter_words[0]}" "$BASH" "${__before_enter_words[@]:1}"
      done
    fi
  fi
  unset "${!__before_enter_@}"
  __before_enter_checked=$$
elif [[ -n ${__before_enter_checked-} ]]; then
  # Programs that this shell starts are other shells and get no such number.
  export -n __before_enter_checked
fi
