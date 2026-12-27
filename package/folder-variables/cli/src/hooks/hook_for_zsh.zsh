# What `folder-variables hook zsh` prints, and zsh loads from its start file.
# Everything that begins with __folder_variables_ is only for this file.
# The hook starts the program only when the folder, the project's file or the allowed file changed.

# Sets a variable and keeps what it was before.
__folder_variables_put() {
  emulate -L zsh
  local name=$1 value=$2
  if [[ -z ${__folder_variables_managed[$name]-} ]]; then
    if (( ${+parameters[$name]} )); then
      __folder_variables_before[$name]=${(P)name}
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
  emulate -L zsh
  local name=$1 appended=$2 separator=$3
  if [[ -z ${__folder_variables_managed[$name]-} ]]; then
    if (( ${+parameters[$name]} )); then
      __folder_variables_before[$name]=${(P)name}
      __folder_variables_had[$name]=1
    else
      __folder_variables_had[$name]=0
    fi
    __folder_variables_managed[$name]=1
    __folder_variables_names+=("$name")
  fi
  local current=
  if (( ${+parameters[$name]} )); then
    current=${(P)name}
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
  emulate -L zsh
  local name chunk current rest
  for name in "${__folder_variables_names[@]}"; do
    if [[ ${__folder_variables_mode[$name]-} == append ]]; then
      chunk=${__folder_variables_chunk[$name]-}
      if [[ -n $chunk ]] && (( ${+parameters[$name]} )); then
        current=${(P)name}
        if [[ $current == *"$chunk"* ]]; then
          rest=${current/"$chunk"/}
          if [[ -z $rest ]]; then
            if [[ ${__folder_variables_had[$name]} == 1 ]]; then
              export "$name=${__folder_variables_before[$name]}"
            else
              unset "$name"
            fi
          else
            export "$name=$rest"
          fi
        fi
      fi
    elif (( ${+parameters[$name]} )); then
      current=${(P)name}
      if [[ $current == "${__folder_variables_set[$name]-}" ]]; then
        if [[ ${__folder_variables_had[$name]} == 1 ]]; then
          export "$name=${__folder_variables_before[$name]}"
        else
          unset "$name"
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

# Answers whether a file is newer than the marker left by the last apply.
__folder_variables_newer() {
  emulate -L zsh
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
  emulate -L zsh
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
  emulate -L zsh
  if ! __folder_variables_changed; then
    return 0
  fi
  if ! whence -p folder-variables > /dev/null 2>&1; then
    return 0
  fi
  __folder_variables_take_back || true
  local output
  if output=$(command folder-variables apply --shell zsh --folder "$PWD" --marker "$__folder_variables_marker"); then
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
  typeset -g __folder_variables_folder=
  typeset -g __folder_variables_project=
  typeset -g __folder_variables_allowed_exists=0
  typeset -g __folder_variables_found=
  typeset -g __folder_variables_marker="${XDG_STATE_HOME:-$HOME/.local/state}/folder-variables/marker-$$"
  typeset -g __folder_variables_allowed="${XDG_CONFIG_HOME:-$HOME/.config}/folder-variables/allowed.jsonc"
  typeset -gA __folder_variables_before
  typeset -gA __folder_variables_set
  typeset -gA __folder_variables_had
  typeset -gA __folder_variables_managed
  typeset -gA __folder_variables_mode
  typeset -gA __folder_variables_chunk
  typeset -ga __folder_variables_names
  export FOLDER_VARIABLES_HOOK=1
  autoload -Uz add-zsh-hook
  add-zsh-hook chpwd __folder_variables_moved
  add-zsh-hook precmd __folder_variables_prompt
  __folder_variables_ask || true
fi
