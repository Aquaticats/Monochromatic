# What `before-enter init fish` prints.
# Enter calls a function that asks before-enter about the line, then does what the key did before.
# The text a rule held.
# Enter on the same text runs it without asking again.
set -g __before_enter_held
# Set once the person was told that the program is missing.
set -g __before_enter_missing
# Set while the program runs.
set -g __before_enter_checking
# What the person is told about a line that is about to run.
set -g __before_enter_messages
# Names this shell,
# so each mistake in a rule file is told to it once.
set -g __before_enter_session $fish_pid-(random)
# fish calls this in front of every prompt and when Ctrl+C drops a line.
# A held line counts only at the prompt where it was held.
function __before_enter_prompt --on-event fish_prompt --on-event fish_cancel
  set -g __before_enter_held
end
# fish calls this after it has drawn the line for the last time and before it runs it.
# Printing earlier would need `commandline -f repaint`,
# and while a repaint waits,
# fish puts `execute` behind everything that was typed ahead,
# so several lines would become one.
function __before_enter_tell --on-event fish_preexec
  set -q __before_enter_messages[1]; and printf '%s\n' $__before_enter_messages >&2
  set -g __before_enter_messages
end
# Does what the key did before this hook.
function __before_enter_accept
  set -l old __before_enter_old_$argv[1]
  # `$$old` is the value of the variable whose name is in `old`.
  for action in $$old
    if contains -- $action (bind --function-names)
      commandline -f $action
    else
      eval $action
    end
  end
end
# fish stops a running function on Ctrl+C, so the line is dropped here, as Ctrl+C at the prompt does.
function __before_enter_interrupted --on-signal INT
  set -q __before_enter_checking[1]; or return
  set -g __before_enter_checking
  commandline --replace ''
  commandline -f repaint
end
function __before_enter_check
  # In the menu of completions Enter picks an entry and runs nothing.
  if commandline --paging-mode
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_messages
  # `string collect` keeps a text of several lines in one piece;
  # fish would make a list of it.
  set -l line (commandline | string collect)
  # fish runs a command only when it is finished and without mistakes.
  # Enter adds a line to any other or shows the mistake.
  # `status current-command` is `fish` only while a command is being typed and not while a program or `read` asks something.
  if not commandline --is-valid; or test (status current-command) != fish; or test "$line" = "$__before_enter_held"
    set -g __before_enter_held
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_held
  # `command -q` looks for a program of that name and ignores functions.
  if not command -q before-enter
    set -q __before_enter_missing[1]; or set -g __before_enter_messages 'before-enter: command not found; commands run without checks'
    set -g __before_enter_missing 1
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_checking 1
  set -l out (printf '%s\n' $line | command before-enter check --shell=fish --session=$__before_enter_session)
  # `pipestatus` has the exit code of every part of the pipe;
  # the second part is the program.
  set -l code $pipestatus[2]
  set -g __before_enter_checking
  # The first line of the answer:
  # `run` or `hold`,
  # and how many lines of messages follow.
  set -l first (string match --regex '^(run|hold) (\d+)$' -- $out[1])
  # Any other answer is no answer,
  # and the line runs as it was typed.
  if test "$code" = 0; and set -q first[3]; and set -q out[(math $first[3] + 2)]
    test $first[3] -gt 0; and set -g __before_enter_messages $out[2..(math $first[3] + 1)]
    # fish made a list of the lines,
    # and here they become one text again.
    set -l new (string join \n -- $out[(math $first[3] + 2)..-1] | string collect)
    # Where the typed text stands on the screen,
    # which is needed below and changes with the next line.
    set -l row (commandline --line)
    set -l rows (commandline | count)
    test "$new" = "$line"; or commandline --replace -- $new
    # Leaving without accepting keeps the line at the prompt,
    # and `repaint` draws both again below the messages.
    # fish would not run a line that a rule has broken,
    # so that one stays as well.
    if test $first[2] = hold; or not commandline --is-valid
      set -g __before_enter_held $new
      # `repaint` starts at the first line of the prompt,
      # which fish expects as far above the cursor as it was before.
      # So the messages go below the last typed line,
      # and behind them comes a line end for everything that is drawn above the cursor.
      string repeat --no-newline --count (math $rows - $row + 1) \n >&2
      __before_enter_tell
      string repeat --no-newline --count (math "max(0, $(count (fish_prompt)) + $row - 2)") \n >&2
      commandline -f repaint
      return
    end
  else if test "$code" = 130; or test -z "$code"
    return
  end
  __before_enter_accept $argv[1]
end
set -l index 0
# Enter and Ctrl+J with and without vi keys.
# What the person bound themselves is read first and called afterwards.
for mode in default insert
  for key in enter ctrl-j
    set index (math $index + 1)
    set -l old (bind --mode $mode --user $key 2> /dev/null | string replace --regex "^bind (?:(?:-M|-m|--mode|--sets-mode) \S+ )*$key " '')
    # After a start file was loaded again the key already leads here,
    # and what it did before that is known.
    string match --quiet '*__before_enter_check*' -- $old; and continue
    set -g __before_enter_old_$index execute
    test -n "$old[1]"; and eval "set -g __before_enter_old_$index $old[1]"
    bind --mode $mode $key "__before_enter_check $index"
  end
end
