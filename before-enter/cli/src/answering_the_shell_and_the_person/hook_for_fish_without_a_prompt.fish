# What `before-enter init fish --without-a-prompt` prints.
# fish reads `config.fish` before the command it was started for (`fish -c`), and a line there names this file.
# A script file and a terminal have no such command, and nothing happens there.
# The command can read `config.fish` itself, so a shell that was checked keeps its own process number.
function __before_enter_command_of_this_shell
  # fish keeps the command in no variable, so it is taken from the words that fish was started with.
  test -r /proc/$fish_pid/cmdline; or return
  set -l words (string split0 < /proc/$fish_pid/cmdline)
  set -q words[2]; or return
  # These are the options of fish itself. Reading stops at the first word that is none, as fish does.
  argparse --name=before-enter --stop-nonopt 'c/command=+' 'C/init-command=+' 'd/debug=+' 'D/debug-stack-frames=+' 'f/features=+' 'o/debug-output=+' 'p/profile=+' profile-startup=+ i/interactive l/login N/no-config n/no-execute P/private print-debug-categories print-rusage-self h/help v/version -- $words[2..] 2> /dev/null; or return
  set -q _flag_command[1]; or return
  # A login can lose the folders a person added to PATH, so the usual places are tried as well.
  set -l program
  for place in (command --search before-enter) $HOME/.local/bin/before-enter $HOME/.cargo/bin/before-enter
    test -x "$place"; or continue
    set program $place
    break
  end
  set -q program[1]; or return
  # fish runs the commands of `-C` first and then those of `-c`.
  # `string join` puts one line end behind them, and `string collect` keeps it.
  set -l line (string join \n -- $_flag_init_command $_flag_command | string collect --no-trim-newlines)
  # The answer is a word and a count, that many lines of messages, and the line to use.
  # A failure gives no answer, and the command runs as it was given.
  set -l answer (printf '%s' $line | $program check --shell=fish --nobody-to-ask --shell-process=$fish_pid 2> /dev/null)
  test "$pipestatus[2]" = 0; or return
  set -l first (string match --regex '^(run|stop) (\d+)$' -- $answer[1]); or return
  set -l behind (math $first[3] + 2)
  test $first[3] -gt 0; and printf '%s\n' $answer[2..(math $first[3] + 1)] >&2
  # `exit` in a start file does not end fish, and `exec` does.
  # 126 is what a shell gives for a command that was found and could not be run.
  test $first[2] = stop; and exec /bin/sh -c 'exit 126'
  set -l new (string join \n -- $answer[$behind..-1] | string collect --no-trim-newlines)
  test "$new" = "$line"; and return
  # This same shell starts again with the changed line in place of the old one,
  # so its options and its arguments count as before.
  set -l options $_flag_interactive $_flag_login $_flag_no_execute $_flag_private
  for name in debug debug-stack-frames features debug-output profile profile-startup
    set -l values _flag_(string replace --all - _ -- $name)
    for value in $$values
      set --append options --$name=$value
    end
  end
  set -gx __before_enter_checked $fish_pid
  # fish 4.2 takes no command substitution in the place of a program.
  set -l itself (status fish-path)
  exec $itself $options --command=$new -- $argv
end
if test "$__before_enter_checked" != "$fish_pid"
  __before_enter_command_of_this_shell
  set -g __before_enter_checked $fish_pid
else
  # Programs that this shell starts are other shells and get no such number.
  set -gu __before_enter_checked $fish_pid
end
functions --erase __before_enter_command_of_this_shell
