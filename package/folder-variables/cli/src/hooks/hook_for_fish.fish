# What `folder-variables hook fish` prints, and fish loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook starts the program only when the folder, the project's file or the allowed file changed.

# Finds the nearest project file upwards and leaves it in __folder_variables_found.
function __folder_variables_find
  set -l dir $PWD
  set -g __folder_variables_found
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

# Answers whether a file is newer than the marker left by the last apply.
function __folder_variables_newer
  set -l file $argv[1]
  if test -n "$file"; and test -e "$file"; and test -e "$__folder_variables_marker"
    if test "$file" -nt "$__folder_variables_marker"
      return 0
    end
  end
  return 1
end

# Answers whether the folder or one of the two files changed.
function __folder_variables_changed
  if test -z "$__folder_variables_folder"
    return 0
  end
  if test "$PWD" != "$__folder_variables_folder"
    return 0
  end
  if not test -e "$__folder_variables_marker"
    return 0
  end
  __folder_variables_find
  if test "$__folder_variables_found" != "$__folder_variables_project"
    return 0
  end
  set -l allowed_exists no
  if test -e "$__folder_variables_allowed"
    set allowed_exists yes
  end
  if test "$allowed_exists" != "$__folder_variables_allowed_exists"
    return 0
  end
  if test "$allowed_exists" = yes
    if __folder_variables_newer "$__folder_variables_allowed"
      return 0
    end
  end
  if __folder_variables_newer "$__folder_variables_project"
    return 0
  end
  return 1
end

# Runs the program when something changed and evaluates the code it prints.
function __folder_variables_ask
  if not __folder_variables_changed
    return 0
  end
  if not command -q folder-variables
    return 0
  end
  set -l output (command folder-variables apply --shell fish --folder "$PWD" --marker "$__folder_variables_marker" | string collect)
  set -l code $pipestatus[1]
  if test "$code" = 0; and test -n "$output"
    eval "$output"
  end
  set -g __folder_variables_folder $PWD
  __folder_variables_find
  set -g __folder_variables_project $__folder_variables_found
  if test -e "$__folder_variables_allowed"
    set -g __folder_variables_allowed_exists yes
  else
    set -g __folder_variables_allowed_exists no
  end
  return 0
end

# Applies at once when cd changed the folder, so `cd project && command` sees the variables.
function __folder_variables_moved --on-variable PWD
  __folder_variables_ask
end

# Checks the two files at a prompt or before a command without starting a program when nothing changed.
function __folder_variables_prompt --on-event fish_prompt
  __folder_variables_ask
end

function __folder_variables_before_command --on-event fish_preexec
  __folder_variables_ask
end

# Sets everything up once when the hook is loaded.
if not set -q __folder_variables_loaded
  set -g __folder_variables_loaded 1
  set -g __folder_variables_folder
  set -g __folder_variables_project
  set -g __folder_variables_allowed_exists no
  set -g __folder_variables_found
  if set -q XDG_STATE_HOME; and test -n "$XDG_STATE_HOME"
    set -g __folder_variables_marker "$XDG_STATE_HOME/folder-variables/marker-$fish_pid"
  else
    set -g __folder_variables_marker "$HOME/.local/state/folder-variables/marker-$fish_pid"
  end
  if set -q XDG_CONFIG_HOME; and test -n "$XDG_CONFIG_HOME"
    set -g __folder_variables_allowed "$XDG_CONFIG_HOME/folder-variables/allowed.jsonc"
  else
    set -g __folder_variables_allowed "$HOME/.config/folder-variables/allowed.jsonc"
  end
  set -gx FOLDER_VARIABLES_HOOK 1
  __folder_variables_ask
end
