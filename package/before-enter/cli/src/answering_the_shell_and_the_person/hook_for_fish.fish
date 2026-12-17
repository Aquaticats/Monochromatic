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
# With vi keys Enter also goes back to the mode for typing.
# Without that the next command would be read as keys that move and delete.
function __before_enter_type_again
  # What fish does itself is looked up now,
  # because a person can switch to vi keys at any time.
  set -l next __before_enter_mode_$argv[1]
  set next $$next
  test -n "$next"; or set next (bind --preset --mode "$fish_bind_mode" enter 2> /dev/null | string match --regex --groups-only '^bind --preset (?:-M \S+ )?-m (\S+)')
  test -n "$next"; and set -g fish_bind_mode $next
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
  __before_enter_type_again $argv[1]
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
  # It draws below the text and has to know how much of it is below the cursor,
  # which only matters when the cursor is not at the end.
  set -l cursor (commandline --cursor)
  set -l place
  test $cursor -lt (string length -- $line); and set place --cursor=$cursor
  set -l out (printf '%s\n' $line | command before-enter check --shell=fish --hook=HOOK_MARK --session=$__before_enter_session --ask $place)
  # `pipestatus` has the exit code of every part of the pipe;
  # the second part is the program.
  set -l code $pipestatus[2]
  set -g __before_enter_checking
  # `ask` comes before the answer when the program asks the person.
  set -l asked
  if test "$out[1]" = ask
    set asked yes
    set --erase out[1]
  end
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
    if test $first[2] = drop
      __before_enter_type_again $argv[1]
      # Some prompts show the mode.
      commandline -f repaint-mode
    end
    test $first[2] = run; or return
  else if set -q asked[1]; or test -z "$code"; or test "$code" = 130
    # The program ended without an answer.
    # When it had asked,
    # nobody has agreed to the line,
    # and Ctrl+C says that it is not to run.
    # What the question has changed is put back:
    # its rows go,
    # the cursor is shown,
    # long rows are wrapped,
    # and the line is drawn again.
    printf '\e7\r\n\e[J\e8\e[?25h\e[?7h' >&2
    commandline -f repaint
    return
  end
  __before_enter_accept $argv[1]
end
# Puts the check in front of Enter and Ctrl+J with and without vi keys.
# What the person bound themselves is read first and called afterwards.
# fish runs `fish_user_key_bindings` at the first prompt,
# after all start files,
# so everything is looked at once more then.
function __before_enter_load --on-event fish_prompt
  set -l index 0
  for mode in default insert replace
    for key in enter ctrl-j
      set index (math $index + 1)
      set -l binding (bind --mode $mode --user $key 2> /dev/null)
      set -l old (string replace --regex "^bind (?:(?:-M|-m|--mode|--sets-mode) \S+ )*$key " '' -- $binding)
      # After a start file was loaded again the key already leads here,
      # and what it did before that is known.
      string match --quiet '*__before_enter_check*' -- $old; and continue
      set -g __before_enter_old_$index execute
      set -g __before_enter_mode_$index
      if test -n "$old[1]"
        eval "set -g __before_enter_old_$index $old[1]"
        # A binding that names no other mode stays in its own.
        set -g __before_enter_mode_$index (string match --regex --groups-only '^bind (?:-M \S+ )?-m (\S+)' -- $binding[1]; or echo $mode)
      end
      bind --mode $mode $key "__before_enter_check $index"
    end
  end
  test "$argv[1]" = now; or functions --erase __before_enter_load
end
__before_enter_load now
