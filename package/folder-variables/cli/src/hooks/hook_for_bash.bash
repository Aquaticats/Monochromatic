# What `folder-variables hook bash` prints, and bash loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook starts the program only when the folder, the project's file or the allowed file changed.

# Sets a variable and keeps what it was before.
__folder_variables_put() {
  local name=$1 value=$2
  if [[ -z ${__folder_variables_managed[$name]-} ]]; then
    if [[ -v $name ]]; then
      __folder_variables_before[$name]=${!name}
      __folder_variables_had[$name]=1
    else
      __folder_variables_had[$name]=0
    fi
    __folder_variables_managed[$name]=1
    __folder_variables_names+=("$name")
  fi
  __folder_variables_mode[$name]=set
  __folder_variables_set[$name]=$value
  export "$name=$value"
}

# Appends a text behind what the variable holds and remembers exactly what was added.
__folder_variables_append() {
  local name=$1 appended=$2 separator=$3
  if [[ -z ${__folder_variables_managed[$name]-} ]]; then
    if [[ -v $name ]]; then
      __folder_variables_before[$name]=${!name}
      __folder_variables_had[$name]=1
    else
      __folder_variables_had[$name]=0
    fi
    __folder_variables_managed[$name]=1
    __folder_variables_names+=("$name")
  fi
  local current=
  if [[ -v $name ]]; then
    current=${!name}
  fi
  local chunk
  if [[ -z $current ]]; then
    chunk=$appended
  else
    chunk="$separator$appended"
  fi
  __folder_variables_mode[$name]=append
  __folder_variables_chunk[$name]=$chunk
  export "$name=$current$chunk"
}

# Removes what the project added, keeping a variable the person changed meanwhile.
__folder_variables_take_back() {
  local name
  for name in "${__folder_variables_names[@]}"; do
    if [[ ${__folder_variables_mode[$name]-} == append ]]; then
      local chunk=${__folder_variables_chunk[$name]-}
      if [[ -n $chunk && -v $name ]]; then
        local current=${!name}
        if [[ $current == *"$chunk"* ]]; then
          local rest=${current/"$chunk"/}
          if [[ -z $rest ]]; then
            if [[ ${__folder_variables_had[$name]} == 1 ]]; then
              export "$name=${__folder_variables_before[$name]}"
            else
              unset -v "$name"
            fi
          else
            export "$name=$rest"
          fi
        fi
      fi
    elif [[ -v $name ]]; then
      if [[ ${!name} == "${__folder_variables_set[$name]-}" ]]; then
        if [[ ${__folder_variables_had[$name]} == 1 ]]; then
          export "$name=${__folder_variables_before[$name]}"
        else
          unset -v "$name"
        fi
      fi
    fi
  done
  __folder_variables_names=()
  __folder_variables_before=()
  __folder_variables_set=()
  __folder_variables_had=()
  __folder_variables_managed=()
  __folder_variables_mode=()
  __folder_variables_chunk=()
}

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

# Answers whether a file is newer than the marker left by the last apply.
__folder_variables_newer() {
  local file=$1
  if [[ -n $file && -e $file && -e $__folder_variables_marker ]]; then
    if [[ $file -nt $__folder_variables_marker ]]; then
      return 0
    fi
  fi
  return 1
}

# Answers whether the folder or one of the two files changed.
__folder_variables_changed() {
  if [[ -z ${__folder_variables_folder-} ]]; then
    return 0
  fi
  if [[ $PWD != "$__folder_variables_folder" ]]; then
    return 0
  fi
  if [[ ! -e $__folder_variables_marker ]]; then
    return 0
  fi
  __folder_variables_find
  if [[ $__folder_variables_found != "$__folder_variables_project" ]]; then
    return 0
  fi
  local allowed_exists=0
  if [[ -e $__folder_variables_allowed ]]; then
    allowed_exists=1
  fi
  if [[ $allowed_exists != "$__folder_variables_allowed_exists" ]]; then
    return 0
  fi
  if (( allowed_exists )); then
    if __folder_variables_newer "$__folder_variables_allowed"; then
      return 0
    fi
  fi
  if __folder_variables_newer "$__folder_variables_project"; then
    return 0
  fi
  return 1
}

# Runs the program when something changed and evaluates the code it prints.
__folder_variables_ask() {
  if ! __folder_variables_changed; then
    return 0
  fi
  if ! command -v folder-variables > /dev/null 2>&1; then
    return 0
  fi
  __folder_variables_take_back || true
  local output
  if output=$(command folder-variables apply --shell bash --folder "$PWD" --marker "$__folder_variables_marker"); then
    eval "$output" || true
  fi
  __folder_variables_folder=$PWD
  __folder_variables_find
  __folder_variables_project=$__folder_variables_found
  if [[ -e $__folder_variables_allowed ]]; then
    __folder_variables_allowed_exists=1
  else
    __folder_variables_allowed_exists=0
  fi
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
  __folder_variables_folder=
  __folder_variables_project=
  __folder_variables_allowed_exists=0
  __folder_variables_marker="${XDG_STATE_HOME:-$HOME/.local/state}/folder-variables/marker-$$"
  __folder_variables_allowed="${XDG_CONFIG_HOME:-$HOME/.config}/folder-variables/allowed.jsonc"
  declare -gA __folder_variables_before=()
  declare -gA __folder_variables_set=()
  declare -gA __folder_variables_had=()
  declare -gA __folder_variables_managed=()
  declare -gA __folder_variables_mode=()
  declare -gA __folder_variables_chunk=()
  declare -ga __folder_variables_names=()
  export FOLDER_VARIABLES_HOOK=1
  __folder_variables_chain cd
  if [[ ${PROMPT_COMMAND[*]-} != *__folder_variables_prompt* ]]; then
    if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
      PROMPT_COMMAND+=(__folder_variables_prompt)
    else
      PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__folder_variables_prompt"
    fi
  fi
  __folder_variables_ask || true
fi
