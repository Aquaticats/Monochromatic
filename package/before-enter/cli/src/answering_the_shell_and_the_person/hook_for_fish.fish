# What `before-enter init fish` prints.
# Enter calls a function that asks before-enter about the line, then does what the key did before.
# Set once the person was told that the program is missing.
set -g __before_enter_missing
# Set while the program runs.
set -g __before_enter_checking
# What the person is told about a line that is about to run.
set -g __before_enter_messages
# Names this shell,
# so each mistake in a rule file is told to it once.
set -g __before_enter_session $fish_pid-(random)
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
  if not commandline --is-valid; or test (status current-command) != fish
    __before_enter_accept $argv[1]
    return
  end
  # `command -q` looks for a program of that name and ignores functions.
  if not command -q before-enter
    set -q __before_enter_missing[1]; or set -g __before_enter_messages 'before-enter: command not found; commands run without checks'
    set -g __before_enter_missing 1
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_checking 1
  # When a rule holds the line the program asks on the terminal,
  # and the answer comes when the person has decided.
  # It draws below the text and has to know how much of it is below the cursor.
  set -l below (math (commandline | count) - (commandline --line))
  set -l out (printf '%s\n' $line | command before-enter check --shell=fish --hook=HOOK_MARK --session=$__before_enter_session --ask --rows-below=$below)
  # `pipestatus` has the exit code of every part of the pipe;
  # the second part is the program.
  set -l code $pipestatus[2]
  set -g __before_enter_checking
  # The first line of the answer:
  # `run`, `edit` or `drop`,
  # and how many lines of messages follow.
  set -l first (string match --regex '^(run|edit|drop) (\d+)$' -- $out[1])
  # Any other answer is no answer,
  # and the line runs as it was typed.
  if test "$code" = 0; and set -q first[3]; and set -q out[(math $first[3] + 2)]
    test $first[3] -gt 0; and set -g __before_enter_messages $out[2..(math $first[3] + 1)]
    # fish made a list of the lines,
    # and here they become one text again.
    set -l new (string join \n -- $out[(math $first[3] + 2)..-1] | string collect)
    test "$new" = "$line"; or commandline --replace -- $new
    # A line to edit and the empty one after a drop stay at the prompt.
    test $first[2] = run; or return
  else if test -z "$code"; or contains -- "$code" 129 130 137 143
    # Something from outside has ended the program:
    # Ctrl+C,
    # a closed terminal,
    # or a system without memory.
    # It may have been asking,
    # so nobody has agreed to the line and it stays at the prompt.
    # The codes show the cursor and wrap long rows again,
    # which the question had changed.
    printf '\e[?25h\e[?7h' >&2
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
