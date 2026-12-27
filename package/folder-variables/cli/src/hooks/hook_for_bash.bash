# What `folder-variables init bash` prints, and bash loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook compares the project's file and the text of both files with builtins alone,
# and starts the program only when one of them changed.

# Finds the nearest project file upwards and leaves it in __folder_variables_found.
__folder_variables_find() {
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

# Reads one file's exact bytes into __folder_variables_read_result with builtins alone.
__folder_variables_read_file() {
  local file=$1
  if [[ ! -f $file || ! -r $file ]]; then
    __folder_variables_read_result=
    return 1
  fi
  local value=''
  local read_status=0
  IFS= read -r -d '' value < "$file" || read_status=$?
  # Status 1 is the end of the file without a NUL byte; any other status is a refusal.
  if [[ $read_status -ne 1 ]]; then
    __folder_variables_read_result=
    return 1
  fi
  __folder_variables_read_result=$value
  return 0
}

# Captures which project file counts and the text of both files into __folder_variables_now_*.
__folder_variables_capture() {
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
  if ! __folder_variables_changed; then
    return 0
  fi
  if ! command -v folder-variables > /dev/null 2>&1; then
    return 0
  fi
  local output
  if output=$(command folder-variables apply --shell bash --folder "$PWD"); then
    eval "$output" || true
  fi
  __folder_variables_remember
  return 0
}

# Runs before every prompt; it never fails under set -e, and bash keeps the last status itself.
__folder_variables_prompt() {
  __folder_variables_ask || true
  return 0
}

# Copies a function that was there before under another name and wraps it.
__folder_variables_chain() {
  local name=$1
  if declare -F "$name" > /dev/null 2>&1; then
    local definition
    definition=$(declare -f "$name")
    definition=${definition/#"$name ()"/"__folder_variables_previous_$name ()"}
    eval "$definition"
    printf -v "__folder_variables_had_previous_$name" '%s' 1
  else
    printf -v "__folder_variables_had_previous_$name" '%s' 0
  fi
  eval "__folder_variables_run_$name() {
    local code=0
    if [[ \"\${__folder_variables_had_previous_$name-0}\" == 1 ]]; then
      __folder_variables_previous_$name \"\$@\" || code=\$?
    else
      builtin $name \"\$@\" || code=\$?
    fi
    if (( code == 0 )); then
      __folder_variables_ask || true
    fi
    return \"\$code\"
  }
  $name() { __folder_variables_run_$name \"\$@\"; }"
}

# Sets everything up once when the hook is loaded.
if [[ -z ${__folder_variables_loaded-} ]]; then
  __folder_variables_loaded=1
  __folder_variables_allowed="${XDG_CONFIG_HOME:-$HOME/.config}/folder-variables/allowed.jsonc"
  __folder_variables_applied_ready=0
  export FOLDER_VARIABLES_HOOK=$$
  __folder_variables_chain cd
  __folder_variables_chain pushd
  __folder_variables_chain popd
  if [[ ${PROMPT_COMMAND[*]-} != *__folder_variables_prompt* ]]; then
    if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
      PROMPT_COMMAND+=(__folder_variables_prompt)
    else
      PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__folder_variables_prompt"
    fi
  fi
  __folder_variables_ask || true
fi
