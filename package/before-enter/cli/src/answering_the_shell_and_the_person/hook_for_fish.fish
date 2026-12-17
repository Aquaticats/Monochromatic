# What `before-enter init fish` prints.
# Enter calls a function that asks before-enter about the line, then does what the key did before.
# The text a rule held.
# Enter on the same text runs it without asking again.
set -g __before_enter_held
# Set once the person was told that the program is missing.
set -g __before_enter_missing
# Set while the program runs.
set -g __before_enter_checking
# Names this shell,
# so each mistake in a rule file is told to it once.
set -g __before_enter_session $fish_pid-(random)
# fish calls this in front of every prompt and when Ctrl+C drops a line.
# A held line counts only at the prompt where it was held.
function __before_enter_prompt --on-event fish_prompt --on-event fish_cancel
  set -g __before_enter_held
end
# Prints below the typed line.
function __before_enter_show
  printf '\n' >&2
  printf '%s\n' $argv >&2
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
  # `string collect` keeps a text of several lines in one piece;
  # fish would make a list of it.
  set -l line (commandline | string collect)
  # Answers 2 when the command is not finished;
  # Enter then only adds a line.
  commandline --is-valid
  # `status current-command` is `fish` only while a command is being typed and not while a program or `read` asks something.
  if test $status -eq 2; or test (status current-command) != fish; or test "$line" = "$__before_enter_held"
    set -g __before_enter_held
    __before_enter_accept $argv[1]
    return
  end
  set -g __before_enter_held
  # `command -q` looks for a program of that name and ignores functions.
  if not command -q before-enter
    set -q __before_enter_missing[1]; or __before_enter_show 'before-enter: command not found; commands run without checks'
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
    test $first[3] -gt 0; and __before_enter_show $out[2..(math $first[3] + 1)]
    # fish made a list of the lines,
    # and here they become one text again.
    set -l new (string join \n -- $out[(math $first[3] + 2)..-1] | string collect)
    test "$new" = "$line"; or commandline --replace -- $new
    # Leaving without accepting keeps the line at the prompt,
    # and `repaint` draws both again below the messages.
    # A line that runs is drawn by fish itself,
    # and asking for it here would mix up lines that were typed ahead.
    if test $first[2] = hold
      set -g __before_enter_held $new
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
