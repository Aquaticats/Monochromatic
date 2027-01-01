# "secret init zsh" prints this, and zsh reads it when a terminal opens.
# Everything that begins with __secret_ is only for this file.
# The lines here start the installed command by its full path.
# Which one starts when you type "secret" is up to your PATH.

# Sets a variable in this terminal and keeps what it was before.
__secret_put() {
  emulate -L zsh
  if (( ${+parameters[$1]} )); then
    export "__secret_before_$1=${(P)1}"
  fi
  export "$1=$2"
  # A terminal that is opened from this one has to know which variables are not its own.
  export __secret_names="${__secret_names:+$__secret_names }$1"
}

# Lets a program that needs "secret run" be typed as usual.
# A function or an alias that somebody made for this program stays as it is.
__secret_program() {
  emulate -L zsh
  local name=${1:t}
  if [[ ! $name =~ '^[A-Za-z0-9_][A-Za-z0-9_.+-]*$' ]]; then
    return
  fi
  if (( ${+functions[$name]} || ${+aliases[$name]} )); then
    return
  fi
  functions[$name]="/usr/local/bin/secret run ${(q)1} \"\$@\""
  __secret_programs+=("$name")
}

# Puts everything back as it was.
__secret_take_back() {
  emulate -L zsh
  local name before
  for name in ${(s: :)__secret_names}; do
    unset "$name"
    before=__secret_before_$name
    if (( ${+parameters[$before]} )); then
      export "$name=${(P)before}"
      unset "$before"
    fi
  done
  for name in $__secret_programs; do
    unfunction -- "$name"
  done
  unset __secret_names __secret_by_folder
  __secret_programs=()
}

# This runs before each command. While nothing has changed it starts no program.
__secret_renew() {
  emulate -L zsh
  local -a times
  local now
  zstat -A times +mtime -- /usr/local/bin/secret ~/.config/secret/rules.jsonc 2> /dev/null
  now="$times"
  if [[ -n $__secret_by_folder ]]; then
    now+=" $PWD"
  fi
  if [[ $now == "$__secret_known" ]]; then
    return
  fi
  __secret_take_back
  # After an uninstallation nothing is left to ask, and the terminal is an ordinary one again.
  if [[ -x /usr/local/bin/secret ]]; then
    eval "$(/usr/local/bin/secret init zsh --for $$)"
  fi
  if [[ -n $__secret_by_folder && $now != *" $PWD" ]]; then
    now+=" $PWD"
  fi
  typeset -g __secret_known=$now
}

# This makes "cd project && program" right as well.
__secret_moved() {
  if [[ -n $__secret_by_folder ]]; then
    __secret_renew
  fi
}

# These belong to the terminal that this one was opened from.
typeset -ga __secret_programs
__secret_take_back

zmodload -F zsh/stat b:zstat
autoload -Uz add-zsh-hook
add-zsh-hook preexec __secret_renew
add-zsh-hook chpwd __secret_moved

# The service may have to start. It does so while the first command is being typed.
/usr/local/bin/secret status < /dev/null > /dev/null 2>&1 &!

__secret_complete() {
  if (( CURRENT == 2 )); then
    compadd -- ${(s: :)__secret_commands}
  elif [[ $words[2] == (set|show|remove|get) ]]; then
    compadd -- ${(f)"$(/usr/local/bin/secret list 2> /dev/null | sed --quiet --regexp-extended 's/^([A-Za-z0-9_]+)  .*/\1/p')"}
  elif [[ $words[2] == run ]]; then
    shift words
    (( CURRENT -= 1 ))
    _normal
  fi
}
if (( ${+functions[compdef]} )); then
  compdef __secret_complete secret
fi
