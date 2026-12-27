# What `chromapm hook bash` prints.
# It puts the folders a checkout's list names on PATH while the shell is inside that checkout,
# behind the person's own folders,
# and takes exactly those folders away on leaving.
# It reads the checkout list and the copy this computer allowed with builtins alone,
# so a prompt or a `cd` starts no program and no regular expression engine.

# What:
#   Reads one file's exact bytes into `__chromapm_read_result`.
# Why:
#   A checkout's list counts only when the allowed copy equals it byte for byte,
#   and bash can compare two variables without starting a program.
#   `read -d ''` with an empty delimiter reads the whole file and keeps its line ends,
#   but it stops at a NUL byte, so a read that ends with status 0 met a NUL and is refused.
#
# In TS you'd write (pseudocode):
# ```ts
# function readFile(file: string): { ok: boolean; text: string } {
#   try { const text = readFileSync(file, 'utf8'); if (text.includes('\0')) return { ok: false, text: '' }; return { ok: true, text }; }
#   catch { return { ok: false, text: '' }; }
# }
# ```
__chromapm_read_file() {
  local file=$1
  local value=''
  local read_status=0
  IFS= read -r -d '' value < "$file" || read_status=$?
  # What: status 1 is the end of the file without a NUL delimiter; any other status is a refusal.
  # Why: A file bash cannot hold whole must not compare equal to another file.
  if [[ $read_status -ne 1 ]]; then
    __chromapm_read_result=''
    return 1
  fi
  __chromapm_read_result=$value
  return 0
}

# What:
#   Removes one occurrence of one folder from PATH.
# Why:
#   Leaving a checkout takes away exactly the folders this hook added,
#   while a folder the person had or added stays where they left it.
#   `${text/"a"/b}` replaces the first `a` in a text,
#   and the colons put around PATH let a folder at its beginning or end be found like any other.
#   Looking at one part of PATH after the other took a fifth of a second
#   for the hundred folders of a large checkout.
#
# In TS you'd write (pseudocode):
# ```ts
# function removeFromPath(target: string): void {
#   const around = `:${process.env.PATH}:`.replace(`:${target}:`, () => ':');
#   process.env.PATH = around.slice(1, -1);
# }
# ```
__chromapm_remove_from_path() {
  local around=":$PATH:"
  around=${around/":$1:"/:}
  around=${around#:}
  PATH=${around%:}
  export PATH
}

# What:
#   Writes the folders this hook added into the single exported record.
# Why:
#   A shell started from this one inherits PATH but not this hook's own state,
#   so the record lets it take those folders away before adding what its folder needs.
#
# In TS you'd write (pseudocode):
# ```ts
# function exportRecord(): void {
#   if (added.length === 0) { delete process.env.CHROMAPM_FOLDERS_ON_PATH; return; }
#   process.env.CHROMAPM_FOLDERS_ON_PATH = added.join(':');
# }
# ```
__chromapm_export_record() {
  if [[ ${#__chromapm_added[@]} -eq 0 ]]; then
    unset CHROMAPM_FOLDERS_ON_PATH
    return 0
  fi
  local joined=''
  local separator=''
  local folder=''
  for folder in "${__chromapm_added[@]}"; do
    joined="${joined}${separator}${folder}"
    separator=:
  done
  export CHROMAPM_FOLDERS_ON_PATH="$joined"
}

# What:
#   Puts one folder first on PATH, taking away an earlier occurrence of it.
# Why:
#   In an agent shell the shadow folders must stand first even when one was already on PATH for another reason,
#   and a folder that was already there stays without being recorded as added.
#
# In TS you'd write (pseudocode):
# ```ts
# function moveToFront(target: string): void {
#   const wasPresent = PATH.includes(target);
#   if (wasPresent) removeFromPath(target);
#   PATH = [target, ...PATH];
#   if (!wasPresent) added.push(target);
# }
# ```
__chromapm_move_to_front() {
  local target=$1
  local was_present=0
  if [[ ":$PATH:" == *":$target:"* ]]; then
    was_present=1
    __chromapm_remove_from_path "$target"
  fi
  PATH="$target${PATH:+:$PATH}"
  export PATH
  if [[ $was_present -eq 0 ]]; then
    __chromapm_added=("$target" "${__chromapm_added[@]}")
  fi
}

# What:
#   Takes away the folders this hook added last time.
# Why:
#   A new folder, a changed list or a revoked allowance must replace what was applied before,
#   and only the recorded folders may go.
#
# In TS you'd write (pseudocode):
# ```ts
# function restore(): void {
#   for (const folder of added) removeFromPath(folder);
#   added = [];
#   exportRecord();
# }
# ```
__chromapm_restore() {
  local folder
  if [[ ${#__chromapm_added[@]} -gt 0 ]]; then
    for folder in "${__chromapm_added[@]}"; do
      __chromapm_remove_from_path "$folder"
    done
  fi
  __chromapm_added=()
  __chromapm_export_record
}

# What:
#   Takes the inherited record as this shell's own additions for folders still on PATH.
# Why:
#   A shell started from inside a checkout inherits PATH and the record,
#   and its first refresh must take those folders away before adding what its own folder needs.
#
# In TS you'd write (pseudocode):
# ```ts
# function adoptRecord(): void {
#   const record = process.env.CHROMAPM_FOLDERS_ON_PATH ?? '';
#   for (const folder of record.split(':').filter(Boolean)) {
#     if (PATH.includes(folder)) added.push(folder);
#   }
# }
# ```
__chromapm_adopt_record() {
  local record=${CHROMAPM_FOLDERS_ON_PATH-}
  if [[ -z $record ]]; then
    return 0
  fi
  local remaining=$record
  local folder=''
  while [[ -n $remaining ]]; do
    if [[ $remaining == *:* ]]; then
      folder=${remaining%%:*}
      remaining=${remaining#*:}
    else
      folder=$remaining
      remaining=''
    fi
    # What: only a recorded folder still on PATH becomes this shell's own addition.
    # Why: A folder the person removed meanwhile is left gone, and nothing outside the record is touched.
    if [[ -n $folder && ":$PATH:" == *":$folder:"* ]]; then
      __chromapm_added+=("$folder")
    fi
  done
}

# What:
#   Makes the state variables exist after the shell starts or after exported functions arrive.
# Why:
#   A non-interactive bash that inherited exported functions inherits no shell variables,
#   so the first refresh in it must create the state it reads.
#
# In TS you'd write (pseudocode):
# ```ts
# function initState(): void {
#   if (initialized) return;
#   added = []; appliedRoot = 'chromapm-not-applied-yet'; appliedText = ''; appliedAllowed = false; hintedRoot = ''; cachedRoot = ''; cachedPhys = ''; initialized = true;
#   adoptRecord();
# }
# ```
__chromapm_init_state() {
  if [[ -z ${__chromapm_initialized-} ]]; then
    __chromapm_added=()
    # What: the initial applied root is a value no checkout's physical path can have.
    # Why: An inherited record must meet a refresh that takes its folders away even outside every checkout.
    __chromapm_applied_root='chromapm-not-applied-yet'
    __chromapm_applied_text=''
    __chromapm_applied_allowed=0
    __chromapm_hinted_root=''
    __chromapm_cached_root=''
    __chromapm_cached_phys=''
    __chromapm_initialized=1
    __chromapm_adopt_record
  fi
}

# What:
#   Checks whether this shell carries one of the variables that mark an agent shell.
# Why:
#   `.cache/path.bash` puts the three shadow folders first in an agent shell,
#   and the hook must do the same for the same five variables.
#
# In TS you'd write (pseudocode):
# ```ts
# function isAgentShell(): boolean {
#   return ['CLAUDECODE', 'CLAUDE_CODE_ENTRYPOINT', 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING', 'PI_CODING_AGENT', 'CODEX_THREAD_ID']
#     .some((name) => name in process.env);
# }
# ```
__chromapm_is_agent_shell() {
  if [[ -n ${CLAUDECODE+x} || -n ${CLAUDE_CODE_ENTRYPOINT+x} || -n ${MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING+x} || -n ${PI_CODING_AGENT+x} || -n ${CODEX_THREAD_ID+x} ]]; then
    return 0
  fi
  return 1
}

# What:
#   Answers whether a link stands somewhere on the way to a folder.
#   `[[ -L path ]]` is true for a link, and `${at%/*}` cuts the last part of the path off.
# Why:
#   Only then the real path of the folder is another one.
#   Finding that one starts a copy of the shell,
#   which is most of what a `cd` into a checkout would cost.
#
# In TS you'd write (pseudocode):
# ```ts
# function passesALink(folder: string): boolean {
#   for (let at = folder; at !== ''; at = at.slice(0, at.lastIndexOf('/'))) if (lstatSync(at).isSymbolicLink()) return true;
#   return false;
# }
# ```
__chromapm_passes_a_link() {
  local at=$1
  while [[ -n $at ]]; do
    if [[ -L $at ]]; then
      return 0
    fi
    at=${at%/*}
  done
  return 1
}

# What:
#   Splits the text of a list into the array `__chromapm_lines`, one folder in each place.
#   An unquoted `$text` is split at the characters in `IFS`, which is only the line break here,
#   and `set -f` keeps a `*` in it from being replaced by names of files.
# Why:
#   A loop that reads the text line by line asks the system for every single character,
#   thousands of them for a long list.
#   The text itself has to be split, and not the file read again,
#   because only this text was compared with the allowed copy.
#
# In TS you'd write (pseudocode):
# ```ts
# lines = text.split('\n').filter((line) => line !== '');
# ```
__chromapm_split_lines() {
  local text=$1
  local IFS=$'\n'
  local names_of_files_were_off=0
  case $- in
    *f*) names_of_files_were_off=1 ;;
    *) set -f ;;
  esac
  __chromapm_lines=($text)
  if [[ $names_of_files_were_off -eq 0 ]]; then
    set +f
  fi
}

# What:
#   Reads the current folder, its list, the allowed copy, and applies what holds.
# Why:
#   It runs at shell start, after each `cd`, `pushd` or `popd`, and before each prompt,
#   so a change made in this terminal by `chromapm allow`, `forbid` or `install` counts at the next command.
#
# In TS you'd write (pseudocode):
# ```ts
# function refresh(): void {
#   const root = findCheckoutRoot(process.cwd());
#   const physical = root ? canonical(root) : '';
#   const list = physical ? readFile(`${physical}/.chromapm/environment.list`) : '';
#   const allowed = physical && list.ok && sameBytes(list.text, allowedCopy(physical));
#   if (stateUnchanged(physical, allowed, list.text)) { warnOnceIfNeeded(); return; }
#   restore();
#   state = { physical, allowed, list };
#   if (!physical || !allowed) { warnOnceIfNeeded(); return; }
#   apply(physical, list.text);
# }
# ```
__chromapm_refresh() {
  __chromapm_init_state
  local dir=$PWD
  local root=''
  # What: the loop walks from the current folder up until it meets a list or a checkout edge.
  # Why: The nearest list is the worktree's own list, and `.git` stops a worktree from using an outer checkout's list.
  while :; do
    if [[ -f $dir/.chromapm/environment.list ]]; then
      root=$dir
      break
    fi
    if [[ -e $dir/.git ]]; then
      break
    fi
    if [[ $dir == / ]]; then
      break
    fi
    dir=${dir%/*}
    if [[ -z $dir ]]; then
      dir=/
    fi
  done
  local root_phys=''
  if [[ -n $root ]]; then
    # What: the physical path is reused while the logical root stays the same.
    # Why: Canonicalizing starts a subshell, and an ordinary prompt in one folder should not pay for it.
    if [[ $root == "$__chromapm_cached_root" && -n $__chromapm_cached_phys ]]; then
      root_phys=$__chromapm_cached_phys
    else
      if ! __chromapm_passes_a_link "$root"; then
        root_phys=$root
      elif ! root_phys=$( builtin cd -P -- "$root" 2>/dev/null && builtin pwd -P ); then
        root_phys=$root
      fi
      if [[ -z $root_phys ]]; then
        root_phys=$root
      fi
      __chromapm_cached_root=$root
      __chromapm_cached_phys=$root_phys
    fi
  else
    __chromapm_cached_root=''
    __chromapm_cached_phys=''
  fi
  local list_text=''
  local allowed=0
  local list_file=''
  local has_list=0
  if [[ -n $root_phys ]]; then
    list_file="$root_phys/.chromapm/environment.list"
    if [[ -f $list_file ]]; then
      has_list=1
      if __chromapm_read_file "$list_file"; then
        list_text=$__chromapm_read_result
        local state_home=${XDG_STATE_HOME:-$HOME/.local/state}
        local relative=${root_phys#/}
        local allowed_file="$state_home/monochromatic-dev/allowed-lists/$relative/list"
        # What: the allowed copy is the copy of this checkout's list under the state folder, named by the checkout's real path.
        # Why: A list counts only when the two files hold the same bytes, so a changed list asks again.
        if [[ -f $allowed_file ]] && __chromapm_read_file "$allowed_file" && [[ $list_text == "$__chromapm_read_result" ]]; then
          allowed=1
        fi
      fi
    fi
  fi
  if [[ $root_phys == "$__chromapm_applied_root" && $allowed == "$__chromapm_applied_allowed" && $list_text == "$__chromapm_applied_text" ]]; then
    if [[ -n $root_phys && $allowed == 1 ]]; then
      __chromapm_hinted_root=''
    elif [[ -n $root_phys && $has_list == 1 && $__chromapm_hinted_root != "$root_phys" ]]; then
      printf 'chromapm: %s has a folders list that is not allowed on this computer. Type: chromapm allow\n' "$root_phys" >&2
      __chromapm_hinted_root=$root_phys
    fi
    return 0
  fi
  __chromapm_restore
  __chromapm_applied_root=$root_phys
  __chromapm_applied_text=$list_text
  __chromapm_applied_allowed=$allowed
  # What: a change of the checkout, of its list or of what is allowed forgets the last hint.
  # Why: a person who enters the project again, or whose list changed, needs the hint again,
  #  and one who moves around inside of it does not.
  __chromapm_hinted_root=''
  if [[ -z $root_phys ]]; then
    return 0
  fi
  if [[ $allowed == 0 ]]; then
    # What: an unallowed list adds nothing and is named once for this checkout.
    # Why: The person needs the one thing to type without a warning before every prompt.
    if [[ $has_list == 1 && $__chromapm_hinted_root != "$root_phys" ]]; then
      printf 'chromapm: %s has a folders list that is not allowed on this computer. Type: chromapm allow\n' "$root_phys" >&2
      __chromapm_hinted_root=$root_phys
    fi
    return 0
  fi
  __chromapm_hinted_root=''
  local is_agent=0
  if __chromapm_is_agent_shell; then
    is_agent=1
  fi
  local rel=''
  local full=''
  if [[ $is_agent -eq 1 ]]; then
    # What: the three shadow folders are put first in the order search, pnpm, cargo.
    # Why: `.cache/path.bash` put them ahead of the real tools in an agent shell,
    #  and the loop prepends in reverse so the first named folder ends first on PATH.
    for rel in .cache/cargo-shadow-bin .cache/pnpm-shadow-bin .cache/search-shadow-bin; do
      full="$root_phys/$rel"
      if [[ -d $full ]]; then
        __chromapm_move_to_front "$full"
      fi
    done
  fi
  local line=''
  # What: every list line is one folder, a line starting with `#` is a comment, and a relative path inside the checkout is added.
  # Why: The hook adds no folder outside the checkout and no folder a PATH cannot carry.
  __chromapm_split_lines "$list_text"
  # What: `${array[@]+"${array[@]}"}` stands for nothing when the array is empty.
  # Why: older versions of bash call an empty array unset, and stop under `set -u`.
  for line in ${__chromapm_lines[@]+"${__chromapm_lines[@]}"}; do
    case $line in
      ''|'#'*) continue ;;
    esac
    case $line in
      /*|..|../*|*/..|*/../*|.|./*|*/.|*/./*|*:*) continue ;;
    esac
    if [[ $is_agent -eq 1 ]]; then
      case $line in
        .cache/search-shadow-bin|.cache/pnpm-shadow-bin|.cache/cargo-shadow-bin) continue ;;
      esac
    fi
    full="$root_phys/$line"
    if [[ ":$PATH:" != *":$full:"* ]]; then
      PATH="${PATH:+$PATH:}$full"
      __chromapm_added+=("$full")
    fi
  done
  export PATH
  __chromapm_export_record
  return 0
}

# What:
#   Runs before each prompt.
# Why:
#   bash has no pre-command hook, so a change on disk is seen here, before the next typed command runs.
#   It returns 0 so `set -e` does not end the shell after a failed command;
#   bash keeps the last command's status for the next command apart from this return.
#
# In TS you'd write (pseudocode):
# ```ts
# function promptHook(): number {
#   refresh();
#   return 0;
# }
# ```
__chromapm_prompt_hook() {
  __chromapm_refresh
  return 0
}

# What:
#   Copies an existing shell function under a name of this hook's own.
# Why:
#   The person or another hook may already wrap `cd`, `pushd` or `popd` with its own options,
#   and bash has no builtin to copy a function, so `eval` runs the renamed `declare -f` definition.
#
# In TS you'd write (pseudocode):
# ```ts
# function keepPreviousFunction(name: string, savedName: string): boolean {
#   const definition = declareFunction(name);
#   if (!definition.startsWith(`${name} ()`)) return false;
#   eval(savedName + definition.slice(name.length));
#   return true;
# }
# ```
__chromapm_keep_previous_function() {
  local name=$1
  local saved_name=$2
  local definition=''
  definition=$(declare -f "$name") || return 1
  case $definition in
    "$name ()"*) ;;
    *) return 1 ;;
  esac
  eval "${saved_name}${definition#"$name"}"
  return 0
}

# What:
#   Calls the previous `cd` function or the builtin, then refreshes after a successful folder change.
# Why:
#   Handing every argument on unchanged keeps the person's options and the builtin's options working,
#   and refresh must run before the following command of `cd dir && command`.
#
# In TS you'd write (pseudocode):
# ```ts
# function callCd(args: string[]): number {
#   const status = hasFunction('__chromapm_previous_cd') ? callPreviousCd(...args) : builtinCd(...args);
#   if (status === 0) refresh();
#   return status;
# }
# ```
__chromapm_cd_wrapper() {
  local status=0
  if declare -F __chromapm_previous_cd >/dev/null 2>&1; then
    __chromapm_previous_cd "$@" || status=$?
  else
    builtin cd "$@" || status=$?
  fi
  if [[ $status -eq 0 ]]; then
    __chromapm_refresh
  fi
  return $status
}

# What:
#   Calls the previous `pushd` function or the builtin, then refreshes after a successful folder change.
# Why:
#   A wrapper that already existed keeps its options and still reaches the folder-list refresh.
#
# In TS you'd write (pseudocode):
# ```ts
# function callPushd(args: string[]): number {
#   const status = hasFunction('__chromapm_previous_pushd') ? callPreviousPushd(...args) : builtinPushd(...args);
#   if (status === 0) refresh();
#   return status;
# }
# ```
__chromapm_pushd_wrapper() {
  local status=0
  if declare -F __chromapm_previous_pushd >/dev/null 2>&1; then
    __chromapm_previous_pushd "$@" || status=$?
  else
    builtin pushd "$@" || status=$?
  fi
  if [[ $status -eq 0 ]]; then
    __chromapm_refresh
  fi
  return $status
}

# What:
#   Calls the previous `popd` function or the builtin, then refreshes after a successful folder change.
# Why:
#   A wrapper that already existed keeps its options and still reaches the folder-list refresh.
#
# In TS you'd write (pseudocode):
# ```ts
# function callPopd(args: string[]): number {
#   const status = hasFunction('__chromapm_previous_popd') ? callPreviousPopd(...args) : builtinPopd(...args);
#   if (status === 0) refresh();
#   return status;
# }
# ```
__chromapm_popd_wrapper() {
  local status=0
  if declare -F __chromapm_previous_popd >/dev/null 2>&1; then
    __chromapm_previous_popd "$@" || status=$?
  else
    builtin popd "$@" || status=$?
  fi
  if [[ $status -eq 0 ]]; then
    __chromapm_refresh
  fi
  return $status
}

# What:
#   Installs the three wrappers once and keeps any function that already had each name.
# Why:
#   Loading the hook twice, or another hook loading around it, must not wrap this hook's own wrappers again.
#
# In TS you'd write (pseudocode):
# ```ts
# if (!hasFunction('__chromapm_directory_wrappers_installed')) {
#   for (const name of ['cd', 'pushd', 'popd']) {
#     if (hasFunction(name)) keepPreviousFunction(name, `__chromapm_previous_${name}`);
#   }
#   cd = function (...args) { return callCd(args); };
#   pushd = function (...args) { return callPushd(args); };
#   popd = function (...args) { return callPopd(args); };
#   installMarkerFunction('__chromapm_directory_wrappers_installed');
# }
# ```
if ! declare -F __chromapm_directory_wrappers_installed >/dev/null 2>&1; then
  if declare -F cd >/dev/null 2>&1; then
    __chromapm_keep_previous_function cd __chromapm_previous_cd || true
  fi
  if declare -F pushd >/dev/null 2>&1; then
    __chromapm_keep_previous_function pushd __chromapm_previous_pushd || true
  fi
  if declare -F popd >/dev/null 2>&1; then
    __chromapm_keep_previous_function popd __chromapm_previous_popd || true
  fi
  cd() {
    __chromapm_cd_wrapper "$@"
  }
  pushd() {
    __chromapm_pushd_wrapper "$@"
  }
  popd() {
    __chromapm_popd_wrapper "$@"
  }
  __chromapm_directory_wrappers_installed() {
    return 0
  }
fi

# What: adds the prompt hook to a string or an array PROMPT_COMMAND on a line of its own without replacing the person's own command.
# Why: A value ending in `;`, a space or a line break must still parse, and a second load must not add the hook twice.
#
# In TS you'd write (pseudocode):
# ```ts
# if (!String(promptCommand).includes('__chromapm_prompt_hook')) {
#   promptCommand = Array.isArray(promptCommand)
#     ? [...promptCommand, '__chromapm_prompt_hook']
#     : promptCommand ? `${promptCommand}\n__chromapm_prompt_hook` : '__chromapm_prompt_hook';
# }
# ```
if [[ ${PROMPT_COMMAND[*]-} != *__chromapm_prompt_hook* ]]; then
  if [[ $(declare -p PROMPT_COMMAND 2>/dev/null) == 'declare -a'* ]]; then
    PROMPT_COMMAND+=(__chromapm_prompt_hook)
  else
    if [[ -n ${PROMPT_COMMAND-} ]]; then
      PROMPT_COMMAND="${PROMPT_COMMAND}"$'\n'__chromapm_prompt_hook
    else
      PROMPT_COMMAND=__chromapm_prompt_hook
    fi
  fi
fi

# What: applies the list of the folder the shell starts in.
# Why: A shell opened inside a checkout has the folders before its first command, with no prompt needed.
__chromapm_refresh
