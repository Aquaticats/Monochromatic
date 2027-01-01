# What `before-enter init zsh --without-a-prompt` prints.
# zsh reads `.zshenv` before the command it was started for (`zsh -c`), and a line there names this file.
# A script file has no such command, and nothing happens there.
# The command can read `.zshenv` itself, so a shell that was checked keeps its own process number.
if [[ -n ${ZSH_EXECUTION_STRING+x} && ${__before_enter_checked-} != $$ ]]; then
  typeset -g __before_enter_checked=$$
  # A function without a name runs at once and keeps its variables and options to itself.
  () {
    emulate -L zsh
    setopt local_options no_err_exit no_err_return unset
    local program answer word rest itself
    local -i count place
    local -a words
    # A login can lose the folders a person added to PATH, so the usual places are tried as well.
    for program in "$(whence -p before-enter)" "${HOME-}/.local/bin/before-enter" "${HOME-}/.cargo/bin/before-enter"; do
      [[ -x $program ]] && break
      program=
    done
    [[ -n $program ]] || return 0
    # The answer is a word and a count, that many lines of messages, and the line to use.
    # A failure gives no answer, and the command runs as it was given.
    # The `x` at the end keeps the line ends in front of it, which zsh would drop.
    answer=$(print -r -- "$ZSH_EXECUTION_STRING" | "$program" check --shell=zsh --nobody-to-ask --shell-process=$$ 2> /dev/null && print -n x) || return 0
    answer=${answer%$'\n'x}
    word=${answer%%[[:space:]]*}
    rest=${answer#*$'\n'}
    count=${${answer%%$'\n'*}#* }
    while (( count-- > 0 )); do
      print -r -u 2 -- "${rest%%$'\n'*}"
      rest=${rest#*$'\n'}
    done
    # 126 is what a shell gives for a command that was found and could not be run.
    [[ $word == stop ]] && exit 126
    [[ $word == run && $rest != "$ZSH_EXECUTION_STRING" ]] || return 0
    # This same shell starts again with the changed line in place of the old one,
    # so its options, its arguments and its other start files count as before.
    words=("${(@0)$(< /proc/$$/cmdline)}")
    # Every word ends with a zero byte, and nothing stands behind the last one.
    words[-1]=()
    itself=/proc/$$/exe
    for (( place = 2; place <= ${#words}; place++ )); do
      [[ ${words[place]} == "$ZSH_EXECUTION_STRING" ]] || continue
      words[place]=$rest
      export __before_enter_checked
      exec -a "${words[1]}" "${itself:A}" "${(@)words[2,-1]}"
    done
  }
elif [[ -n ${__before_enter_checked-} ]]; then
  # Programs that this shell starts are other shells and get no such number.
  typeset -g +x __before_enter_checked
fi
