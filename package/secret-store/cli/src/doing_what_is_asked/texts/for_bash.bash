# "secret init bash" prints this, and bash reads it when a terminal opens.
# Everything that begins with __secret_ is only for this file.
# The lines here start the installed command by its full path.
# Which one starts when you type "secret" is up to your PATH.

# Sets a variable in this terminal and keeps what it was before.
__secret_put() {
  if [[ -n ${!1+set} ]]; then
    export "__secret_before_$1=${!1}"
  fi
  export "$1=$2"
  # A terminal that is opened from this one has to know which variables are not its own.
  export __secret_names="${__secret_names:+$__secret_names }$1"
}

# Lets a program that needs "secret run" be typed as usual.
# A function or an alias that somebody made for this program stays as it is.
__secret_program() {
  local name=${1##*/} place
  if [[ ! $name =~ ^[A-Za-z0-9_][A-Za-z0-9_.+-]*$ ]]; then
    return
  fi
  if declare -F -- "$name" > /dev/null || alias -- "$name" > /dev/null 2>&1; then
    return
  fi
  printf -v place '%q' "$1"
  eval "$name() { /usr/local/bin/secret run $place \"\$@\"; }"
  __secret_programs+=("$name")
}

# Puts everything back as it was.
__secret_take_back() {
  local name before IFS=' '
  for name in ${__secret_names-}; do
    unset -v "$name"
    before=__secret_before_$name
    if [[ -n ${!before+set} ]]; then
      export "$name=${!before}"
      unset -v "$before"
    fi
  done
  for name in "${__secret_programs[@]}"; do
    unset -f -- "$name"
  done
  unset -v __secret_names __secret_by_folder
  __secret_programs=()
}

# This runs before each prompt, because bash has no place to do something before a command.
__secret_renew() {
  local code=$? now
  now=$(stat --format=%Y /usr/local/bin/secret ~/.config/secret/rules.jsonc 2> /dev/null)
  if [[ -n ${__secret_by_folder-} ]]; then
    now+=" $PWD"
  fi
  if [[ $now != "${__secret_known-}" ]]; then
    __secret_take_back
    # After an uninstallation nothing is left to ask, and the terminal is an ordinary one again.
    if [[ -x /usr/local/bin/secret ]]; then
      eval "$(/usr/local/bin/secret init bash --for $$)"
    fi
    if [[ -n ${__secret_by_folder-} && $now != *" $PWD" ]]; then
      now+=" $PWD"
    fi
    __secret_known=$now
  fi
  # The prompt can still show how the last command ended.
  return "$code"
}

# What can be typed after "secret". The command adds a line with the words below.
__secret_commands=''

__secret_complete() {
  local typed=${COMP_WORDS[COMP_CWORD]}
  if ((COMP_CWORD == 1)); then
    mapfile -t COMPREPLY < <(compgen -W "$__secret_commands" -- "$typed")
  elif [[ ${COMP_WORDS[1]} == @(set|show|remove|get) ]]; then
    mapfile -t COMPREPLY < <(compgen -W "$(/usr/local/bin/secret list 2> /dev/null | sed --quiet --regexp-extended 's/^([A-Za-z0-9_]+)  .*/\1/p')" -- "$typed")
  elif [[ ${COMP_WORDS[1]} == run ]]; then
    mapfile -t COMPREPLY < <(compgen -c -- "$typed")
  fi
}
complete -F __secret_complete secret

# These belong to the terminal that this one was opened from.
__secret_programs=()
__secret_take_back

if [[ "${PROMPT_COMMAND[*]-}" != *__secret_renew* ]]; then
  if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == "declare -a"* ]]; then
    PROMPT_COMMAND=(__secret_renew "${PROMPT_COMMAND[@]}")
  else
    PROMPT_COMMAND="__secret_renew${PROMPT_COMMAND:+; $PROMPT_COMMAND}"
  fi
fi
