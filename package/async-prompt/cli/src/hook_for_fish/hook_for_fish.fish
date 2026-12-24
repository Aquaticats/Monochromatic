# What `async-prompt init fish` prints.
# It keeps one worker alive while a prompt is being typed,
# ends that worker when a command starts, a prompt is cleared, or the next
# prompt appears, and starts a fresh one for each new prompt.
# `fish_prompt` prints what `async-prompt render` gives, and a `SIGUSR1`
# handler asks fish for `commandline --function repaint` when a result arrives.
# `__async_prompt_liveness_path` is the named pipe fish writes one byte to
# to end the current worker, or empty when no worker is held.
# After drawing, fish writes one newline to it for each result it had not drawn
# before; the worker asks again until every result was drawn, because fish drops
# a repaint asked for during a repaint.
# `__async_prompt_drawn_results` counts the results drawn at this prompt.
# `__async_prompt_worker_pid` is that worker's process number, which fish only
# uses to ask whether the worker still runs, never to send it a signal.
# `__async_prompt_results_folder` is the results folder `start` printed for the
# current prompt, or empty on a plain prompt.
# `__async_prompt_counter` numbers this shell's liveness paths so no two
# prompts use one path.
# `__async_prompt_command_started_at` is the time `fish_preexec` noted for a
# just finished command, or empty when none ran.
# `__async_prompt_prompt_started_at` is the command start time stored for the
# current prompt's redraws, or empty when this prompt followed no command.
# `__async_prompt_prompt_appeared_at` is the time this prompt appeared, noted
# once before its first render so every redraw shows the same clock and duration.
# `__async_prompt_has_prompt` is 1 while the current prompt's worker is held.
# A start file can be loaded again in the same shell,
# so each variable and handler is added only once and only interactive shells
# hook the prompt.

set -q __async_prompt_loaded[1]; and return
status is-interactive; or return
set -g __async_prompt_loaded 1

set -q __async_prompt_counter[1]; or set -g __async_prompt_counter 0
set -q __async_prompt_liveness_path[1]; or set -g __async_prompt_liveness_path ''
set -q __async_prompt_results_folder[1]; or set -g __async_prompt_results_folder ''
set -q __async_prompt_worker_pid[1]; or set -g __async_prompt_worker_pid ''
set -q __async_prompt_drawn_results[1]; or set -g __async_prompt_drawn_results 0
set -q __async_prompt_command_started_at[1]; or set -g __async_prompt_command_started_at ''
set -q __async_prompt_prompt_started_at[1]; or set -g __async_prompt_prompt_started_at ''
set -q __async_prompt_prompt_appeared_at[1]; or set -g __async_prompt_prompt_appeared_at ''
set -q __async_prompt_binary[1]; or set -g __async_prompt_binary ''
set -q __async_prompt_exit_status[1]; or set -g __async_prompt_exit_status 0
set -q __async_prompt_background_jobs[1]; or set -g __async_prompt_background_jobs 0
set -q __async_prompt_has_prompt[1]; or set -g __async_prompt_has_prompt 0

# Says whether this prompt's worker still runs. Opening a named pipe for writing
# waits until something reads it, so fish would hang there after the worker was
# killed. The worker's command line names this prompt's pipe, which no other
# process does, so a process that got the same number later is not taken for it.
# An older program gives no number, and its worker is taken to run.
function __async_prompt_worker_runs --argument-names worker_pid liveness_path
  test -z "$worker_pid"; and return 0
  test -r "/proc/$worker_pid/cmdline"; or return 1
  contains -- "$liveness_path" (string split0 < "/proc/$worker_pid/cmdline")
end

# Ends the current worker and forgets its path and results folder.
# Fish cannot hold a liveness pipe descriptor open across prompts, so it writes
# one byte to the named pipe the worker opened read-write; the worker sees the
# byte and ends its whole process group. After a worker was killed, fish removes
# what it left behind.
function __async_prompt_end_worker
  set -l path "$__async_prompt_liveness_path"
  set -l folder "$__async_prompt_results_folder"
  set -l worker_pid "$__async_prompt_worker_pid"
  set -g __async_prompt_liveness_path ''
  set -g __async_prompt_results_folder ''
  set -g __async_prompt_worker_pid ''
  set -g __async_prompt_has_prompt 0
  test -n "$path"; or return 0
  if __async_prompt_worker_runs "$worker_pid" "$path"
    if test -p "$path"
      printf '.' > "$path" 2>/dev/null
    end
    return 0
  end
  if test -p "$path"
    command rm -f -- $path 2>/dev/null
  end
  if string match --quiet '*/async-prompt-*' -- "$folder"; and test -d "$folder"
    command rm -r -f -- $folder 2>/dev/null
  end
  return 0
end

# Leaves the plain prompt fish draws itself when `async-prompt` is missing or
# `start` fails: the folder and the prompt character.
function __async_prompt_plain_prompt
  printf '%s\n❯ ' (prompt_pwd)
end

# Forgets the rendered prompt so `fish_prompt` uses the plain prompt.
function __async_prompt_use_plain_prompt
  set -g __async_prompt_has_prompt 0
  set -g __async_prompt_results_folder ''
  set -g __async_prompt_binary ''
  return 0
end

# Prints the prompt: the rows `render` gives for this prompt's stored values and
# results folder, or the plain prompt when no worker is held or render fails.
function fish_prompt --argument-names final_rendering
  set -l last_status $status
  if test "$__async_prompt_has_prompt" = 1
    set -l width $COLUMNS
    if not string match --quiet --regex '^[1-9][0-9]*$' -- "$width"
      set width 80
    end
    set -l render_args render --shell fish --window-width $width --exit-status $__async_prompt_exit_status --background-jobs $__async_prompt_background_jobs
    if test -n "$__async_prompt_prompt_started_at"
      set -a render_args --command-started-at $__async_prompt_prompt_started_at
    end
    if test -n "$__async_prompt_prompt_appeared_at"
      set -a render_args --prompt-appeared-at $__async_prompt_prompt_appeared_at
    end
    set -l result_count 0
    if test -n "$__async_prompt_results_folder"
      # Counted before `render` reads the folder, so a result that arrives in
      # between is not reported as drawn.
      set result_count (count $__async_prompt_results_folder/**/*.result)
      set -a render_args --results-folder $__async_prompt_results_folder
    end
    set -l rendered (command $__async_prompt_binary $render_args | string collect --no-trim-newlines)
    set -l render_status $pipestatus[1]
    if test $render_status -eq 0
      printf '%s' $rendered
      set -l newly_drawn (math $result_count - $__async_prompt_drawn_results)
      if test $newly_drawn -gt 0
        set -g __async_prompt_drawn_results $result_count
        if test -p "$__async_prompt_liveness_path"; and __async_prompt_worker_runs "$__async_prompt_worker_pid" "$__async_prompt_liveness_path"
          string repeat --no-newline --count $newly_drawn -- \n > "$__async_prompt_liveness_path" 2>/dev/null
        end
      end
      return $last_status
    end
  end
  __async_prompt_plain_prompt
  return $last_status
end

# Runs when the worker sends `SIGUSR1` after storing a result.
# It asks fish to execute the prompt functions again and redraw the prompt.
function __async_prompt_result_arrived --on-signal SIGUSR1
  set -l last_status $status
  if test "$__async_prompt_has_prompt" = 1
    commandline --function repaint
  end
  return $last_status
end

# Runs before each new prompt: ends the previous worker, stores the values this
# prompt renders with, creates this prompt's liveness named pipe, and starts
# this prompt's worker.
function __async_prompt_prompt --on-event fish_prompt
  # `$status` is the last command's status that `render` and `start` receive and
  # that the next command still sees.
  set -l last_status $status
  set -l started_at $__async_prompt_command_started_at
  set -g __async_prompt_command_started_at ''
  set -g __async_prompt_prompt_appeared_at (command date +%s.%N 2>/dev/null)
  __async_prompt_end_worker
  set -g __async_prompt_drawn_results 0

  # `command -s` finds the program on `PATH` and ignores functions and aliases.
  set -l binary (command -s async-prompt 2>/dev/null)
  set -g __async_prompt_binary $binary
  if test -z "$binary"
    __async_prompt_use_plain_prompt
    return $last_status
  end

  # `COLUMNS` is the width fish keeps for the terminal and updates on resize;
  # 80 is used only when it is not a positive number.
  set -l width $COLUMNS
  if not string match --quiet --regex '^[1-9][0-9]*$' -- "$width"
    set width 80
  end

  # `jobs -p` lists the background jobs' process numbers, one per line;
  # the worker shows the jobs segment when at least one exists.
  set -l job_pids (jobs -p 2>/dev/null)
  set -l jobs (count $job_pids)

  set -g __async_prompt_exit_status $last_status
  set -g __async_prompt_prompt_started_at $started_at
  set -g __async_prompt_background_jobs $jobs

  set -l runtime $XDG_RUNTIME_DIR
  if test -z "$runtime"; or not string match --quiet '/*' -- "$runtime"; or not test -d "$runtime"
    __async_prompt_use_plain_prompt
    return $last_status
  end

  set -g __async_prompt_counter (math $__async_prompt_counter + 1)
  set -l liveness_path "$runtime/async-prompt-liveness-$fish_pid-$__async_prompt_counter"
  if not command mkfifo -- $liveness_path 2>/dev/null
    __async_prompt_use_plain_prompt
    return $last_status
  end

  set -l start_args start --liveness-path $liveness_path --shell-pid $fish_pid --shell fish --window-width $width --reserved-rows 0 --exit-status $last_status --background-jobs $jobs
  if test -n "$started_at"
    set -a start_args --command-started-at $started_at
  end
  if test -n "$__async_prompt_prompt_appeared_at"
    set -a start_args --prompt-appeared-at $__async_prompt_prompt_appeared_at
  end
  # Standard error carries configuration notices and must reach the screen;
  # only standard output is captured: the results folder path and, on the next
  # line, the worker's process number.
  set -l started (command $binary $start_args)
  set -l start_status $status
  if test $start_status -ne 0; or test -z "$started[1]"
    command rm -- $liveness_path 2>/dev/null
    __async_prompt_use_plain_prompt
    return $last_status
  end

  set -g __async_prompt_liveness_path $liveness_path
  set -g __async_prompt_results_folder $started[1]
  set -g __async_prompt_worker_pid "$started[2]"
  set -g __async_prompt_has_prompt 1
  return $last_status
end

# Runs when a command starts: notes its start time and ends the prompt's worker.
function __async_prompt_preexec --on-event fish_preexec
  set -l last_status $status
  set -g __async_prompt_command_started_at (command date +%s.%N 2>/dev/null)
  __async_prompt_end_worker
  return $last_status
end

# Runs when a typed commandline is cleared: ends the prompt's worker.
function __async_prompt_cancelled --on-event fish_cancel
  set -l last_status $status
  __async_prompt_end_worker
  return $last_status
end

# Runs when fish receives Ctrl+C: at an empty prompt this is the whole Ctrl+C,
# and during before-enter's check the worker goes on painting the same prompt.
function __async_prompt_interrupted --on-signal INT
  set -l last_status $status
  if not set -q __before_enter_checking[1]
    set -l line (commandline | string collect)
    if test -z "$line"
      __async_prompt_end_worker
    end
  end
  return $last_status
end

# Runs before fish exits: ends the prompt's worker so none outlives the shell.
function __async_prompt_exit --on-event fish_exit
  __async_prompt_end_worker
end
