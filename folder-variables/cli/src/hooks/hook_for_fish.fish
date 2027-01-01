# What `folder-variables init fish` prints, and fish loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook compares the project's file and the text of both files with builtins alone,
# and starts the program only when one of them changed.

# Finds the nearest project file upwards and leaves it in __folder_variables_found.
function __folder_variables_find
  set -l dir $PWD
  set -g __folder_variables_found ''
  while true
    set -l candidate "$dir/.folder-variables.jsonc"
    if test -f "$candidate"
      set -g __folder_variables_found $candidate
      return 0
    end
    if test "$dir" = /
      return 0
    end
    set dir (path dirname -- $dir)
  end
end

# Reads one file's exact bytes into __folder_variables_read_result with builtins alone.
function __folder_variables_read_file --argument-names file
  set --global __folder_variables_read_result ''
  if not test -f "$file"; or not test -r "$file"
    return 1
  end
  set --local value ''
  set --local rest ''
  begin
    read -z value
    read -z rest
  end < "$file"
  if test -n "$rest"
    return 1
  end
  set --global __folder_variables_read_result "$value"
  return 0
end

# Captures which project file counts and the text of both files into __folder_variables_now_*.
function __folder_variables_capture
  __folder_variables_find
  set -g __folder_variables_now_project "$__folder_variables_found"
  set -g __folder_variables_now_project_exists 0
  set -g __folder_variables_now_project_read 0
  set -g __folder_variables_now_project_text ''
  if test -n "$__folder_variables_now_project"
    set -g __folder_variables_now_project_exists 1
    if __folder_variables_read_file "$__folder_variables_now_project"
      set -g __folder_variables_now_project_read 1
      set -g __folder_variables_now_project_text "$__folder_variables_read_result"
    end
  end
  if not set -q __folder_variables_allowed; or test -z "$__folder_variables_allowed"
    if set -q XDG_CONFIG_HOME; and test -n "$XDG_CONFIG_HOME"
      set -g __folder_variables_allowed "$XDG_CONFIG_HOME/folder-variables/allowed.jsonc"
    else
      set -g __folder_variables_allowed "$HOME/.config/folder-variables/allowed.jsonc"
    end
  end
  set -g __folder_variables_now_allowed_exists 0
  set -g __folder_variables_now_allowed_read 0
  set -g __folder_variables_now_allowed_text ''
  if test -e "$__folder_variables_allowed"
    set -g __folder_variables_now_allowed_exists 1
    if __folder_variables_read_file "$__folder_variables_allowed"
      set -g __folder_variables_now_allowed_read 1
      set -g __folder_variables_now_allowed_text "$__folder_variables_read_result"
    end
  end
end

# Answers whether the remembered project or the text of either file changed.
function __folder_variables_changed
  __folder_variables_capture
  if test "$__folder_variables_applied_ready" != 1
    return 0
  end
  if test "x$__folder_variables_now_project" != "x$__folder_variables_applied_project"
    return 0
  end
  if test "$__folder_variables_now_project_exists" != "$__folder_variables_applied_project_exists"
    return 0
  end
  if test "$__folder_variables_now_project_read" != "$__folder_variables_applied_project_read"
    return 0
  end
  if test "x$__folder_variables_now_project_text" != "x$__folder_variables_applied_project_text"
    return 0
  end
  if test "$__folder_variables_now_allowed_exists" != "$__folder_variables_applied_allowed_exists"
    return 0
  end
  if test "$__folder_variables_now_allowed_read" != "$__folder_variables_applied_allowed_read"
    return 0
  end
  if test "x$__folder_variables_now_allowed_text" != "x$__folder_variables_applied_allowed_text"
    return 0
  end
  return 1
end

# Remembers what the last apply saw.
function __folder_variables_remember
  set -g __folder_variables_applied_ready 1
  set -g __folder_variables_applied_project "$__folder_variables_now_project"
  set -g __folder_variables_applied_project_exists $__folder_variables_now_project_exists
  set -g __folder_variables_applied_project_read $__folder_variables_now_project_read
  set -g __folder_variables_applied_project_text "$__folder_variables_now_project_text"
  set -g __folder_variables_applied_allowed_exists $__folder_variables_now_allowed_exists
  set -g __folder_variables_applied_allowed_read $__folder_variables_now_allowed_read
  set -g __folder_variables_applied_allowed_text "$__folder_variables_now_allowed_text"
end

# Runs the program when something changed and evaluates the plain lines it prints.
function __folder_variables_ask
  if not __folder_variables_changed
    return 0
  end
  if not command -q folder-variables
    return 0
  end
  set -l output (command folder-variables apply --shell fish --folder "$PWD" | string collect)
  set -l code $pipestatus[1]
  if test "$code" = 0; and test -n "$output"
    eval "$output"
  end
  __folder_variables_remember
  return 0
end

# Applies at once when cd changed the folder, so `cd project && command` sees the variables.
function __folder_variables_moved --on-variable PWD
  __folder_variables_ask
end

# Checks the two files at a prompt without starting a program when nothing changed.
function __folder_variables_prompt --on-event fish_prompt
  __folder_variables_ask
end

function __folder_variables_before_command --on-event fish_preexec
  __folder_variables_ask
end

# Sets everything up once when the hook is loaded.
if not set -q __folder_variables_loaded
  set -g __folder_variables_loaded 1
  set -g __folder_variables_allowed ''
  set -g __folder_variables_applied_ready 0
  set -gx FOLDER_VARIABLES_HOOK $fish_pid
  __folder_variables_ask
end
