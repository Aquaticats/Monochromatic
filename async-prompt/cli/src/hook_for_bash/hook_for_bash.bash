# What `async-prompt init bash` prints.
# It keeps one worker alive while a prompt is being typed,
# ends that worker when a command starts, a continuation prompt appears or the
# next prompt appears, and starts a fresh one for each new prompt.
# `PS1` names a shell variable holding the rows `render` printed,
# `PS0` notes when a command started for the duration and ends the worker,
# and `PS2` ends the worker when bash shows a continuation line.
# `__async_prompt_liveness_fd` is the shell's open end of the current worker's
# liveness pipe, or unset when no worker is held.
# `__async_prompt_counter` numbers this shell's liveness pipes so no two
# prompts use one path.
# `__async_prompt_mark` is a one-character text the `PS0` arithmetic reads to
# assign the start time without printing anything.
# `__async_prompt_text` is the encoded prompt text `render` gave.
# A start file can be loaded again in the same shell,
# so each variable and `PROMPT_COMMAND` entry is added only once.

# Ends the current worker and forgets its pipe descriptor.
# The worker sees the pipe close and ends its whole process group.
__async_prompt_close_worker() {
  local fd=${__async_prompt_liveness_fd-}
  unset __async_prompt_liveness_fd
  [[ -n $fd && -e /proc/$$/fd/$fd ]] || return 0
  exec {fd}>&-
  return 0
}

# Ends the current worker.
# A command substitution runs in a subshell that cannot close the shell's own
# descriptor, so it writes one byte through the pipe; the worker ends on either
# the byte or a closed pipe.
__async_prompt_end_worker() {
  local fd=${__async_prompt_liveness_fd-}
  [[ -n $fd && -e /proc/$$/fd/$fd ]] || return 0
  { printf '.' >&"$fd"; } 2> /dev/null || return 0
  return 0
}

# Leaves the plain prompt bash draws itself: the folder and the prompt character.
# This is used when `async-prompt` is missing or `render` or `start` fails.
__async_prompt_use_plain_prompt() {
  unset __async_prompt_text
  PS1='\w \$ '
}

# Runs before each new prompt.
# It first ends the previous worker, then draws the prompt known at once from
# `render`, then starts this prompt's worker holding a new liveness pipe.
__async_prompt_prompt() {
  # `$?` is the last command's status that `render` and `start` receive and
  # that the next command still sees.
  local status=$?
  # Note the prompt appearance time once; `render` and `start` give every draw
  # of this prompt the same clock and duration. Some locales use a comma.
  local appeared_at=${EPOCHREALTIME-}
  appeared_at=${appeared_at/,/.}
  # Build the start time `PS0` noted, or leave it empty when no command ran.
  local started_at=
  if [[ -n ${__async_prompt_start_seconds-} && -n ${__async_prompt_start_microseconds-} ]]; then
    printf -v started_at '%s.%06d' "$__async_prompt_start_seconds" "$__async_prompt_start_microseconds"
  fi
  unset __async_prompt_start_seconds __async_prompt_start_microseconds
  __async_prompt_close_worker

  # `type -P` finds the program on `PATH` and ignores functions and aliases.
  local binary
  binary=$(type -P async-prompt 2> /dev/null) || binary=
  if [[ -z $binary ]]; then
    __async_prompt_use_plain_prompt
    return "$status"
  fi

  # `COLUMNS` is the width bash keeps for the terminal and updates on resize;
  # 80 is used only when it is not a positive number.
  local width=${COLUMNS-}
  if [[ ! $width =~ ^[1-9][0-9]*$ ]]; then
    width=80
  fi

  # `jobs -p` lists the background jobs' process numbers, one per line;
  # the worker shows the jobs segment when at least one exists.
  local jobs=0 job_pid
  while IFS= read -r job_pid; do
    [[ -n $job_pid ]] && jobs=$((jobs + 1))
  done <<< "$(jobs -p 2> /dev/null)"

  local -a render_args=(render --shell bash --window-width "$width" --exit-status "$status" --background-jobs "$jobs")
  if [[ -n $started_at ]]; then
    render_args+=(--command-started-at "$started_at")
  fi
  if [[ -n $appeared_at ]]; then
    render_args+=(--prompt-appeared-at "$appeared_at")
  fi
  local rendered
  if ! rendered=$("$binary" "${render_args[@]}"); then
    __async_prompt_use_plain_prompt
    return "$status"
  fi

  # Bash expands a variable named in `PS1` literally and decodes no backslash or
  # `$` inside its value, so the render rows reach it through this variable.
  __async_prompt_text=$rendered
  PS1='${__async_prompt_text}'

  # The worker paints the rows the prompt reserved above the row where bash
  # waits for typing, which is one row for every newline `render` printed.
  local reserved=0 newlines
  if [[ -n $rendered ]]; then
    newlines=${rendered//[^$'\n']/}
    reserved=${#newlines}
  fi

  # A named pipe holds this prompt's liveness pipe open. The shell starts no
  # background process, which would change `$!`; `start` removes the path once
  # it has opened the pipe.
  local runtime=${XDG_RUNTIME_DIR-} liveness_path
  if [[ -z $runtime || $runtime != /* || ! -d $runtime ]]; then
    __async_prompt_use_plain_prompt
    return "$status"
  fi
  __async_prompt_counter=$(( ${__async_prompt_counter-0} + 1 ))
  liveness_path="${runtime%/}/async-prompt-liveness-$$-$__async_prompt_counter-$RANDOM"
  if ! command mkfifo -- "$liveness_path" 2> /dev/null; then
    __async_prompt_use_plain_prompt
    return "$status"
  fi
  # One read-write descriptor holds the pipe open; a read-only duplicate goes
  # to `start`, and closing the holder only in the child keeps the shell's
  # writing end open for the worker.
  exec {__async_prompt_liveness_fd}<> "$liveness_path"
  local reader
  exec {reader}<"/proc/self/fd/$__async_prompt_liveness_fd"

  local -a start_args=(start --liveness-fd="$reader" --shell bash --window-width "$width" --reserved-rows "$reserved" --exit-status "$status" --background-jobs "$jobs")
  if [[ -n $started_at ]]; then
    start_args+=(--command-started-at "$started_at")
  fi
  if [[ -n $appeared_at ]]; then
    start_args+=(--prompt-appeared-at "$appeared_at")
  fi
  local start_code=0
  "$binary" "${start_args[@]}" {__async_prompt_liveness_fd}>&- > /dev/null || start_code=$?
  exec {reader}>&-
  if (( start_code != 0 )); then
    __async_prompt_close_worker
    __async_prompt_use_plain_prompt
    return "$status"
  fi
  return "$status"
}

# Puts the prompt hook, the command-start step and the continuation step in
# place without replacing an earlier copy from another loading of this file.
__async_prompt_load() {
  if [[ ${PROMPT_COMMAND[*]-} != *__async_prompt_prompt* ]]; then
    if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
      PROMPT_COMMAND+=(__async_prompt_prompt)
    else
      PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__async_prompt_prompt"
    fi
  fi
  # Bash expands `PS0` right before it runs a command. Inside the substring
  # `${__async_prompt_mark:offset:0}` the offset is an arithmetic expression
  # evaluated in this shell, so it assigns the seconds and the microseconds
  # without printing anything. The command substitution ends the worker from
  # its subshell through the pipe.
  if [[ ${PS0-} != *__async_prompt_start_seconds* ]]; then
    PS0="${PS0-}"'${__async_prompt_mark:$((__async_prompt_start_seconds = ${EPOCHREALTIME%%[.,]*}, 0)):0}${__async_prompt_mark:$((__async_prompt_start_microseconds = 10#${EPOCHREALTIME#*[.,]}, 0)):0}$(__async_prompt_end_worker)'
  fi
  # Bash shows `PS2` on a continuation line; its command substitution ends the
  # worker so a command of several lines is not painted over.
  if [[ ${PS2-} != *__async_prompt_end_worker* ]]; then
    PS2="${PS2-> }"'$(__async_prompt_end_worker)'
  fi
}

# Without a person at the keyboard there is no prompt to hook.
__async_prompt_mark=x
unset __async_prompt_start_seconds __async_prompt_start_microseconds
[[ $- != *i* ]] || __async_prompt_load
