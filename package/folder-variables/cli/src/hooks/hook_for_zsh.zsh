# What `folder-variables init zsh` prints, and zsh loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook compares the project's file and the text of both files with builtins alone,
# and starts the program only when one of them changed.

# Finds the nearest project file upwards and leaves it in __folder_variables_found.
__folder_variables_find() {
  emulate -L zsh
  local dir=$PWD candidate
  __folder_variables_found=
  while :; do
    candidate="$dir/.folder-variables.jsonc"
    if [[ -f $candidate ]]; then
      __folder_variables_found=$candidate
      return 0
    fi
    if [[ $dir == / ]]; then
      return 0
    fi
    dir=${dir%/*}
    if [[ -z $dir ]]; then
      dir=/
    fi
  done
}

# What: loads the module that brings `sysread`.
# Why: a zsh built without it says nothing here, and the function below goes on with `read`.
zmodload zsh/system 2>/dev/null

# What: reads one file's exact bytes into __folder_variables_read_result with builtins alone.
#  `sysread` takes a large piece at once and ends with status 5 at the end of the file.
#  A text with a NUL byte is refused, as in the other shells.
# Why: `read` asks the system for every single character,
#  thousands of them at every prompt for two files of ordinary length.
#
# In TS you'd write (pseudocode):
# ```ts
# try { const text = readFileSync(file, 'utf8'); return text.includes('\0') ? undefined : text; } catch { return undefined; }
# ```
__folder_variables_read_file() {
  emulate -L zsh
  local file=$1
  if [[ ! -f $file || ! -r $file ]]; then
    __folder_variables_read_result=
    return 1
  fi
  local value=''
  local piece=''
  local read_status=0
  local at_the_end=5
  if (( ${+builtins[sysread]} )); then
    {
      while (( read_status == 0 )); do
        sysread -s 65536 piece
        read_status=$?
        if (( read_status == 0 )); then
          value+=$piece
        fi
      done
    } < "$file"
  else
    at_the_end=1
    IFS= read -r -d '' value < "$file" || read_status=$?
  fi
  if (( read_status != at_the_end )) || [[ $value == *$'\0'* ]]; then
    __folder_variables_read_result=
    return 1
  fi
  __folder_variables_read_result=$value
  return 0
}

# Captures which project file counts and the text of both files into __folder_variables_now_*.
__folder_variables_capture() {
  emulate -L zsh
  __folder_variables_find
  __folder_variables_now_project=$__folder_variables_found
  __folder_variables_now_project_exists=0
  __folder_variables_now_project_read=0
  __folder_variables_now_project_text=
  if [[ -n $__folder_variables_now_project ]]; then
    __folder_variables_now_project_exists=1
    if __folder_variables_read_file "$__folder_variables_now_project"; then
      __folder_variables_now_project_read=1
      __folder_variables_now_project_text=$__folder_variables_read_result
    fi
  fi
  if [[ -z ${__folder_variables_allowed-} ]]; then
    __folder_variables_allowed="${XDG_CONFIG_HOME:-$HOME/.config}/folder-variables/allowed.jsonc"
  fi
  __folder_variables_now_allowed_exists=0
  __folder_variables_now_allowed_read=0
  __folder_variables_now_allowed_text=
  if [[ -e $__folder_variables_allowed ]]; then
    __folder_variables_now_allowed_exists=1
    if __folder_variables_read_file "$__folder_variables_allowed"; then
      __folder_variables_now_allowed_read=1
      __folder_variables_now_allowed_text=$__folder_variables_read_result
    fi
  fi
}

# Answers whether the remembered project or the text of either file changed.
__folder_variables_changed() {
  emulate -L zsh
  __folder_variables_capture
  if [[ ${__folder_variables_applied_ready-0} != 1 ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_project != "${__folder_variables_applied_project-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_project_exists != "${__folder_variables_applied_project_exists-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_project_read != "${__folder_variables_applied_project_read-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_project_text != "${__folder_variables_applied_project_text-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_allowed_exists != "${__folder_variables_applied_allowed_exists-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_allowed_read != "${__folder_variables_applied_allowed_read-}" ]]; then
    return 0
  fi
  if [[ $__folder_variables_now_allowed_text != "${__folder_variables_applied_allowed_text-}" ]]; then
    return 0
  fi
  return 1
}

# Remembers what the last apply saw.
__folder_variables_remember() {
  emulate -L zsh
  __folder_variables_applied_ready=1
  __folder_variables_applied_project=$__folder_variables_now_project
  __folder_variables_applied_project_exists=$__folder_variables_now_project_exists
  __folder_variables_applied_project_read=$__folder_variables_now_project_read
  __folder_variables_applied_project_text=$__folder_variables_now_project_text
  __folder_variables_applied_allowed_exists=$__folder_variables_now_allowed_exists
  __folder_variables_applied_allowed_read=$__folder_variables_now_allowed_read
  __folder_variables_applied_allowed_text=$__folder_variables_now_allowed_text
}

# Runs the program when something changed and evaluates the plain lines it prints.
__folder_variables_ask() {
  emulate -L zsh
  if ! __folder_variables_changed; then
    return 0
  fi
  if ! whence -p folder-variables > /dev/null 2>&1; then
    return 0
  fi
  local output
  if output=$(command folder-variables apply --shell zsh --folder "$PWD"); then
    eval "$output" || true
  fi
  __folder_variables_remember
  return 0
}

# Runs before every prompt; it never fails, and zsh keeps the last status itself.
__folder_variables_prompt() {
  __folder_variables_ask || true
  return 0
}

# Runs after cd and applies at once so `cd project && command` sees the variables.
__folder_variables_moved() {
  __folder_variables_ask || true
}

# Sets everything up once when the hook is loaded.
if [[ -z ${__folder_variables_loaded-} ]]; then
  __folder_variables_loaded=1
  typeset -g __folder_variables_allowed="${XDG_CONFIG_HOME:-$HOME/.config}/folder-variables/allowed.jsonc"
  typeset -g __folder_variables_applied_ready=0
  export FOLDER_VARIABLES_HOOK=$$
  autoload -Uz add-zsh-hook
  add-zsh-hook chpwd __folder_variables_moved
  add-zsh-hook precmd __folder_variables_prompt
  __folder_variables_ask || true
fi
