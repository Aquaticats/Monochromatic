# What `before-enter init bash` prints.
# Enter runs two steps: the first asks before-enter about the line, the second accepts it or does nothing.
# bash cannot accept a line from inside a function, so the first step sets what the second one does.
__before_enter_mark=x
__before_enter_at_prompt=0
__before_enter_prior=
__before_enter_held=
__before_enter_missing=
__before_enter_session=$$-$RANDOM
__before_enter_maps=(emacs-standard emacs-standard vi-insert vi-insert vi-command vi-command)
__before_enter_keys=('\C-m' '\C-j' '\C-m' '\C-j' '\C-m' '\C-j')
__before_enter_old=()
# Prints how a key is bound in a keymap, as bind reads it back.
__before_enter_binding() {
  local line start="\"$2\":"
  while IFS= read -r line; do
    [[ $line == "$start"* ]] && { printf '%s' "${line#"$start" }"; return; }
  done <<< "$(bind -m "$1" -p; bind -m "$1" -s)"
  while IFS= read -r line; do
    [[ $line == "$start"* ]] && { printf 'x%s' "${line#"$start" }"; return; }
    [[ $line == "\"$2\" "* ]] && { printf 'x%s' "${line#"\"$2\" "}"; return; }
  done <<< "$(bind -m "$1" -X)"
  printf accept-line
}
# Lets the second half of Enter do what Enter did before this hook.
__before_enter_accept() {
  local old=${__before_enter_old[$1]}
  __before_enter_prior+="$READLINE_LINE"$'\n'
  if [[ $old == x* ]]; then
    bind -m "${__before_enter_maps[$1]}" -x "\"\\e[99$1;1~\":${old:1}"
  else
    bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": $old"
  fi
}
__before_enter_check() {
  bind -m "${__before_enter_maps[$1]}" "\"\\e[99$1;1~\": redraw-current-line"
  local text=$__before_enter_prior$READLINE_LINE
  if (( ! __before_enter_at_prompt )) || [[ -n $__before_enter_held && $text == "$__before_enter_held" ]]; then
    __before_enter_held=
    __before_enter_accept "$1"
    return
  fi
  __before_enter_held=
  if ! type -P before-enter > /dev/null; then
    [[ -n $__before_enter_missing ]] || printf 'before-enter: command not found; commands run without checks\n' >&2
    __before_enter_missing=1
    __before_enter_accept "$1"
    return
  fi
  local out code first count
  out=$(printf '%s\n' "$text" | command before-enter check --shell=bash --session="$__before_enter_session"; printf '|%s' "${PIPESTATUS[1]}")
  code=${out##*|}
  out=${out%$'\n'"|$code"}
  first=${out%%$'\n'*}
  if [[ $code == 0 && $first =~ ^(run|hold)\ [0-9]+$ ]]; then
    out=${out#*$'\n'}
    for (( count = ${first#* }; count > 0; count-- )); do
      printf '%s\n' "${out%%$'\n'*}" >&2
      out=${out#*$'\n'}
    done
    READLINE_LINE=${out#"$__before_enter_prior"}
    READLINE_POINT=${#READLINE_LINE}
    if [[ $first == hold* ]]; then
      __before_enter_held=$out
      return
    fi
  elif [[ $code == 130 || -z $code ]]; then
    return
  fi
  __before_enter_accept "$1"
}
__before_enter_prompt() {
  __before_enter_at_prompt=1
  __before_enter_prior=
}
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  __before_enter_old+=("$(__before_enter_binding "${__before_enter_maps[__before_enter_index]}" "${__before_enter_keys[__before_enter_index]}")")
done
for __before_enter_index in "${!__before_enter_maps[@]}"; do
  bind -m "${__before_enter_maps[__before_enter_index]}" -x "\"\\e[99$__before_enter_index;0~\": __before_enter_check $__before_enter_index"
  bind -m "${__before_enter_maps[__before_enter_index]}" "\"${__before_enter_keys[__before_enter_index]}\": \"\\e[99$__before_enter_index;0~\\e[99$__before_enter_index;1~\""
done
unset __before_enter_index
if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then
  PROMPT_COMMAND+=(__before_enter_prompt)
else
  PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}__before_enter_prompt"
fi
PS0+='${__before_enter_mark:$((__before_enter_at_prompt = 0, 0)):0}'
