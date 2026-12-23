# What `async-prompt init zsh` prints.
# It keeps one worker alive while a prompt is being typed,
# ends that worker when a command starts or the next prompt appears,
# and starts a fresh one for each new prompt.
# The worker writes one result notification line to a pipe the shell watches
# with `zle -F`; the handler runs `async-prompt render`, sets `PROMPT` from it
# and calls `zle reset-prompt`.
# After drawing a result the handler writes one newline through the liveness
# pipe, which tells the worker the results folder was read before it ends.
# `__async_prompt_liveness_fd` is the shell's open end of the current worker's
# liveness pipe, or empty when no worker is held.
# `__async_prompt_results_fd` is the shell's open end of the current worker's
# result notification pipe that `zle -F` watches.
# `__async_prompt_results_folder` is the results folder `start` printed for the
# current prompt, or empty on a plain prompt.
# `__async_prompt_counter` numbers this shell's pipes so no two prompts use one
# path.
# `__async_prompt_command_started_at` is the time `preexec` noted for a just
# finished command, or empty when none ran.
# `__async_prompt_prompt_started_at` is the command start time stored for the
# current prompt's redraws, or empty when this prompt followed no command.
# `__async_prompt_prompt_appeared_at` is the time this prompt appeared, noted
# once before its first render so every redraw shows the same clock and duration.
# A start file can be loaded again in the same shell,
# so each variable, hook entry and trap is added only once.

(( ${+__async_prompt_counter} )) || typeset -g __async_prompt_counter=0
(( ${+__async_prompt_liveness_fd} )) || typeset -g __async_prompt_liveness_fd=
(( ${+__async_prompt_results_fd} )) || typeset -g __async_prompt_results_fd=
(( ${+__async_prompt_results_folder} )) || typeset -g __async_prompt_results_folder=
(( ${+__async_prompt_command_started_at} )) || typeset -g __async_prompt_command_started_at=
(( ${+__async_prompt_prompt_started_at} )) || typeset -g __async_prompt_prompt_started_at=
(( ${+__async_prompt_prompt_appeared_at} )) || typeset -g __async_prompt_prompt_appeared_at=
(( ${+__async_prompt_binary} )) || typeset -g __async_prompt_binary=
(( ${+__async_prompt_exit_status} )) || typeset -g __async_prompt_exit_status=0
(( ${+__async_prompt_background_jobs} )) || typeset -g __async_prompt_background_jobs=0
(( ${+__async_prompt_has_prompt} )) || typeset -g __async_prompt_has_prompt=0

# Ends the current worker and forgets both of its pipe descriptors.
# The worker sees the liveness pipe close and ends its whole process group.
__async_prompt_end_worker() {
  local results_fd=${__async_prompt_results_fd-}
  local liveness_fd=${__async_prompt_liveness_fd-}
  __async_prompt_results_fd=
  __async_prompt_liveness_fd=
  if [[ -n $results_fd ]]; then
    zle -F "$results_fd" 2>/dev/null
    [[ -e /proc/$$/fd/$results_fd ]] && exec {results_fd}>&-
  fi
  if [[ -n $liveness_fd && -e /proc/$$/fd/$liveness_fd ]]; then
    exec {liveness_fd}>&-
  fi
  return 0
}

# Leaves the plain prompt zsh draws itself: the folder and the prompt character.
# This is used when `async-prompt` is missing or `render` or `start` fails.
__async_prompt_use_plain_prompt() {
  __async_prompt_has_prompt=0
  __async_prompt_results_folder=
  PROMPT='%~ %# '
  return 0
}

# Draws one prompt with `render` for the values stored for this prompt.
# The rendered rows go to standard output, and a failed render returns nonzero.
__async_prompt_render_rows() {
  emulate -L zsh
  local width=${COLUMNS-}
  if [[ $width != <-> || $width -le 0 ]]; then
    width=80
  fi
  local -a render_args=(render --shell zsh --window-width "$width" --exit-status "$__async_prompt_exit_status" --background-jobs "$__async_prompt_background_jobs")
  if [[ -n $__async_prompt_prompt_started_at ]]; then
    render_args+=(--command-started-at "$__async_prompt_prompt_started_at")
  fi
  if [[ -n $__async_prompt_prompt_appeared_at ]]; then
    render_args+=(--prompt-appeared-at "$__async_prompt_prompt_appeared_at")
  fi
  if [[ -n $__async_prompt_results_folder ]]; then
    render_args+=(--results-folder "$__async_prompt_results_folder")
  fi
  "$__async_prompt_binary" "${render_args[@]}"
}

# Runs when the worker writes a result notification line.
# It consumes one line, redraws `PROMPT` from the results folder and asks zle to repaint.
__async_prompt_result_arrived() {
  local fd=$1
  emulate -L zsh
  if [[ $fd != $__async_prompt_results_fd ]]; then
    zle -F "$fd" 2>/dev/null
    return 0
  fi
  local notification
  if ! IFS= read -r -u "$fd" notification; then
    zle -F "$fd" 2>/dev/null
    return 0
  fi
  local rendered
  if rendered=$(__async_prompt_render_rows); then
    PROMPT=$rendered
    if zle; then
      zle reset-prompt
    fi
  fi
  # Acknowledge this notification after `render` has read the results folder,
  # so the worker keeps the folder until the result has been drawn.
  if [[ -n ${__async_prompt_liveness_fd-} && -e /proc/$$/fd/$__async_prompt_liveness_fd ]]; then
    printf '\n' >&"$__async_prompt_liveness_fd" 2>/dev/null
  fi
  return 0
}

# Runs before each new prompt, ends the previous worker, draws the prompt known
# at once and starts this prompt's worker.
__async_prompt_prompt() {
  # `$?` is the last command's status that `render` and `start` receive and
  # that the next command still sees.
  local last_status=$?
  emulate -L zsh
  __async_prompt_prompt_appeared_at=$EPOCHREALTIME
  local started_at=${__async_prompt_command_started_at-}
  __async_prompt_command_started_at=
  __async_prompt_end_worker
  __async_prompt_results_folder=

  # `whence -p` finds the program on `PATH` and ignores functions and aliases.
  local binary
  binary=$(whence -p async-prompt 2>/dev/null) || binary=
  __async_prompt_binary=$binary
  if [[ -z $binary ]]; then
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi

  # `COLUMNS` is the width zsh keeps for the terminal and updates on resize;
  # 80 is used only when it is not a positive number.
  local width=${COLUMNS-}
  if [[ $width != <-> || $width -le 0 ]]; then
    width=80
  fi

  # `jobstates` from `zsh/parameter` holds one entry per background job;
  # the worker shows the jobs segment when at least one exists.
  local jobs=${#jobstates}

  __async_prompt_exit_status=$last_status
  __async_prompt_prompt_started_at=$started_at
  __async_prompt_background_jobs=$jobs

  local rendered
  if ! rendered=$(__async_prompt_render_rows); then
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi
  PROMPT=$rendered
  __async_prompt_has_prompt=1

  local runtime=${XDG_RUNTIME_DIR-}
  if [[ -z $runtime || $runtime != /* || ! -d $runtime ]]; then
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi

  __async_prompt_counter=$((__async_prompt_counter + 1))
  local liveness_path="${runtime%/}/async-prompt-liveness-$$-$__async_prompt_counter-$RANDOM"
  local results_path="${runtime%/}/async-prompt-results-$$-$__async_prompt_counter-$RANDOM"
  if ! command mkfifo -- "$liveness_path" 2>/dev/null; then
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi
  if ! command mkfifo -- "$results_path" 2>/dev/null; then
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi

  # One read-write descriptor holds each named pipe open without starting a
  # background process, which would change `$!` and the job count. `start`
  # removes both paths once it has opened the pipes.
  local liveness_fd results_fd reader
  exec {liveness_fd}<> "$liveness_path"
  exec {reader}<"/proc/self/fd/$liveness_fd"
  exec {results_fd}<> "$results_path"

  local -a start_args=(start --liveness-fd="$reader" --result-pipe-fd="$results_fd" --shell zsh --window-width "$width" --reserved-rows 0 --exit-status "$last_status" --background-jobs "$jobs")
  if [[ -n $started_at ]]; then
    start_args+=(--command-started-at "$started_at")
  fi
  if [[ -n $__async_prompt_prompt_appeared_at ]]; then
    start_args+=(--prompt-appeared-at "$__async_prompt_prompt_appeared_at")
  fi
  local folder start_code=0
  folder=$("$binary" "${start_args[@]}" {liveness_fd}>&-) || start_code=$?
  exec {reader}>&-
  if (( start_code != 0 )) || [[ -z $folder ]]; then
    exec {results_fd}>&- 2>/dev/null
    exec {liveness_fd}>&- 2>/dev/null
    __async_prompt_use_plain_prompt
    return "$last_status"
  fi

  __async_prompt_liveness_fd=$liveness_fd
  __async_prompt_results_fd=$results_fd
  __async_prompt_results_folder=$folder
  zle -F "$results_fd" __async_prompt_result_arrived
  return "$last_status"
}

# Runs when a command starts, notes its start time and ends the prompt's worker.
__async_prompt_preexec() {
  emulate -L zsh
  __async_prompt_command_started_at=$EPOCHREALTIME
  __async_prompt_end_worker
  return 0
}

# Redraws the prompt at the new window width when zle is active.
__async_prompt_winch() {
  emulate -L zsh
  if (( ! __async_prompt_has_prompt )) || ! zle; then
    return 0
  fi
  local rendered
  if ! rendered=$(__async_prompt_render_rows); then
    return 0
  fi
  PROMPT=$rendered
  zle reset-prompt
  return 0
}

# Puts the prompt, command-start and window-resize hooks in place without
# replacing an earlier copy from another loading of this file or a handler the
# person already had.
__async_prompt_load() {
  emulate -L zsh
  # `emulate -L zsh` turns on `local_traps`, which resets a trap set inside a
  # function when the function returns. Turning it off for this function keeps
  # `TRAPWINCH` defined after the load function returns.
  setopt no_local_traps
  typeset -ga precmd_functions preexec_functions
  if (( ${precmd_functions[(Ie)__async_prompt_prompt]} == 0 )); then
    precmd_functions+=(__async_prompt_prompt)
  fi
  if (( ${preexec_functions[(Ie)__async_prompt_preexec]} == 0 )); then
    preexec_functions+=(__async_prompt_preexec)
  fi
  if (( $+functions[TRAPWINCH] )) && [[ $functions[TRAPWINCH] != *__async_prompt_winch* ]]; then
    functions[__async_prompt_earlier_winch]=$functions[TRAPWINCH]
  fi
  TRAPWINCH() {
    emulate -L zsh
    if (( $+functions[__async_prompt_earlier_winch] )); then
      __async_prompt_earlier_winch
    fi
    __async_prompt_winch
  }
}

# Without a person at the keyboard there is no prompt to hook.
if [[ -o interactive ]]; then
  zmodload zsh/datetime
  zmodload zsh/parameter
  __async_prompt_load
fi
