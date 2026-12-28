# What `chromapm init zsh` prints.
# It puts the folders a checkout's list names on PATH while the shell is inside that checkout,
# behind the person's own folders,
# and takes exactly those folders away on leaving.
# It reads the checkout list and the copy this computer allowed with builtins alone,
# so a prompt or a `cd` starts no program and no regular expression engine.

# What: loads the module that brings `sysread`.
# Why: a zsh built without it says nothing here, and the function below goes on with `read`.
zmodload zsh/system 2>/dev/null

# What:
#   Reads one file's exact bytes into `__chromapm_read_result`.
# Why:
#   A checkout's list counts only when the allowed copy equals it byte for byte,
#   and zsh can compare two variables without starting a program.
#   `sysread` takes a large piece at once,
#   while `read` asks the system for every single character, at every prompt.
#   It ends with status 5 at the end of the file, so any other status is a refusal,
#   and so is a text with a NUL byte.
#   A zsh without its module `zsh/system` goes on with `read`, which ends with status 1 there.
#
# In TS you'd write (pseudocode):
# ```ts
# function readFile(file: string): { ok: boolean; text: string } {
#   try { const text = readFileSync(file, 'utf8'); if (text.includes('\0')) return { ok: false, text: '' }; return { ok: true, text }; }
#   catch { return { ok: false, text: '' }; }
# }
# ```
__chromapm_read_file() {
  emulate -L zsh
  local file=$1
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
    __chromapm_read_result=''
    return 1
  fi
  __chromapm_read_result=$value
  return 0
}

# What:
#   Removes one occurrence of one folder from the tied `path` array.
# Why:
#   Leaving a checkout takes away exactly the folders this hook added,
#   while a folder the person had or added stays where they left it.
#
# In TS you'd write (pseudocode):
# ```ts
# function removeFromPath(target: string): void {
#   const index = path.indexOf(target);
#   if (index >= 0) path.splice(index, 1);
#   export PATH;
# }
# ```
__chromapm_remove_from_path() {
  emulate -L zsh
  local target=$1
  local place
  place=${path[(Ie)$target]}
  if (( place )); then
    path[$place]=()
    export PATH
  fi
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
  emulate -L zsh
  if (( ${#__chromapm_added} == 0 )); then
    unset CHROMAPM_FOLDERS_ON_PATH
    return 0
  fi
  typeset -gx CHROMAPM_FOLDERS_ON_PATH="${(j.:.)__chromapm_added}"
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
#   const place = path.indexOf(target);
#   const wasPresent = place >= 0;
#   if (wasPresent) path.splice(place, 1);
#   path.unshift(target);
#   export PATH;
#   if (!wasPresent) added.push(target);
# }
# ```
__chromapm_move_to_front() {
  emulate -L zsh
  local target=$1
  local was_present=0
  local place
  place=${path[(Ie)$target]}
  if (( place )); then
    was_present=1
    path[$place]=()
  fi
  path=("$target" $path)
  export PATH
  if (( was_present == 0 )); then
    __chromapm_added=("$target" $__chromapm_added)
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
  emulate -L zsh
  local folder
  for folder in $__chromapm_added; do
    __chromapm_remove_from_path "$folder"
  done
  __chromapm_added=()
  __chromapm_export_record
}

# What:
#   Answers the main checkout of a linked Git worktree from this checkout's `.git` file and back pointer.
#   `__chromapm_worktree_main` carries the main checkout's path and the return status says whether this is a linked worktree.
# Why:
#   Rules 3 and 4 let a linked worktree borrow an allowed main checkout's folder allowance,
#   and the back pointer under `.git/worktrees/<name>/gitdir` proves the `.git` file belongs to this folder.
#   It reads plain text with builtins, so no program is started.
#
# In TS you'd write (pseudocode):
# ```ts
# function linkedWorktreeMain(): string | undefined {
#   const file = join(rootPhys, '.git');
#   if (!isFile(file)) return undefined;
#   const line = readFile(file).replace(/\r?\n$/, '');
#   if (!line.startsWith('gitdir: ')) return undefined;
#   const gitdir = line.slice('gitdir: '.length);
#   if (!/^\/[^\0]*$/.test(gitdir) || /(^|\/)(\.\.|\.)(\/|$)|\/\//.test(gitdir)) return undefined;
#   const marker = '/.git/worktrees/';
#   const at = gitdir.lastIndexOf(marker);
#   if (at <= 0) return undefined;
#   const main = gitdir.slice(0, at);
#   const name = gitdir.slice(at + marker.length);
#   if (!name || name.includes('/') || name === '.' || name === '..') return undefined;
#   const back = readFile(join(gitdir, 'gitdir')).replace(/\r?\n$/, '');
#   if (back !== join(rootPhys, '.git') && back !== join(root, '.git')) return undefined;
#   return main;
# }
# ```
__chromapm_linked_worktree_main() {
  emulate -L zsh
  typeset -g __chromapm_worktree_main=''
  local git_file="$root_phys/.git"
  if [[ ! -f $git_file ]]; then
    return 1
  fi
  if ! __chromapm_read_file "$git_file"; then
    return 1
  fi
  local git_line="$__chromapm_read_result"
  git_line=${git_line%$'\n'}
  git_line=${git_line%$'\r'}
  case $git_line in
    'gitdir: '*) ;;
    *) return 1 ;;
  esac
  local gitdir=${git_line#'gitdir: '}
  case $gitdir in
    /*) ;;
    *) return 1 ;;
  esac
  case $gitdir in
    *//*) return 1 ;;
  esac
  case "/$gitdir/" in
    */../*|*/./*) return 1 ;;
  esac
  case $gitdir in
    */.git/worktrees/*) ;;
    *) return 1 ;;
  esac
  local name=${gitdir##*/.git/worktrees/}
  if [[ -z $name || $name == */* || $name == . || $name == .. ]]; then
    return 1
  fi
  local main=${gitdir%/.git/worktrees/$name}
  if [[ -z $main || $main != /* ]]; then
    return 1
  fi
  local back_file="$gitdir/gitdir"
  if [[ ! -f $back_file ]]; then
    return 1
  fi
  if ! __chromapm_read_file "$back_file"; then
    return 1
  fi
  local back="$__chromapm_read_result"
  back=${back%$'\n'}
  back=${back%$'\r'}
  if [[ $back != "$root_phys/.git" && $back != "$root/.git" ]]; then
    return 1
  fi
  __chromapm_worktree_main=$main
  return 0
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
  emulate -L zsh
  if (( ${+CLAUDECODE} || ${+CLAUDE_CODE_ENTRYPOINT} || ${+MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING} || ${+PI_CODING_AGENT} || ${+CODEX_THREAD_ID} )); then
    return 0
  fi
  return 1
}

# What:
#   Reads the current folder, its list, the allowed copies and any linked worktree's main checkout,
#   then applies the folders that hold there.
# Why:
#   It runs at shell start, after each folder change and before each command,
#   so a change made in this terminal by `chromapm allow`, `forbid` or `install` counts at the next command.
#
# In TS you'd write (pseudocode):
# ```ts
# function refresh(): void {
#   const root = findCheckoutRoot(process.cwd());
#   const physical = root ? canonical(root) : '';
#   const own = physical ? readOwnList(physical) : none;
#   const ownAllowed = own && allowedCopyMatches(physical, own.text);
#   let base = ''; let applyText = ''; let applyAllowed = 0; let hintable = 0;
#   if (physical && ownAllowed) { base = physical; applyText = own.text; applyAllowed = 1; }
#   else if (physical && linkedWorktreeMain() && !forbidMarker(physical)) {
#     const main = canonical(mainRaw); const mainList = readAllowedCopy(main);
#     if (mainList) { if (hasList && own.text === mainList.text) { base = physical; applyText = own.text; applyAllowed = 1; }
#       else { base = main; applyText = mainList.text; applyAllowed = 1; if (hasList && !agent) hintable = 1; } }
#   }
#   if (physical && !applyAllowed && !ownAllowed && hasList) hintable = 1;
#   if (stateUnchanged(physical, base, applyText, applyAllowed, hintable)) { warnOnce(hintable); return; }
#   restore(); state = { physical, base, applyText, applyAllowed, hintable }; warnedRoot = '';
#   if (!physical) return; if (!applyAllowed) { warnOnce(hintable); return; }
#   apply(base, applyText);
# }
# ```
__chromapm_refresh() {
  emulate -L zsh
  local dir=$PWD
  local root=''
  # What: the loop walks from the current folder up until it meets a list or a checkout edge.
  # Why: The nearest list is the worktree's own list, and `.git` stops a worktree from using an outer checkout's list
  #  while still naming the worktree as the place the shell stands in.
  while true; do
    if [[ -f $dir/.chromapm/environment.list ]]; then
      root=$dir
      break
    fi
    if [[ -e $dir/.git ]]; then
      root=$dir
      break
    fi
    if [[ $dir == / ]]; then
      break
    fi
    dir=${dir:h}
  done
  local root_phys=''
  if [[ -n $root ]]; then
    # What: the physical path is reused while the logical root stays the same.
    # Why: Resolving a path touches the file system, and an ordinary prompt in one folder should not pay for it.
    if [[ $root == "$__chromapm_cached_root" && -n $__chromapm_cached_phys ]]; then
      root_phys=$__chromapm_cached_phys
    else
      root_phys=${root:A}
      __chromapm_cached_root=$root
      __chromapm_cached_phys=$root_phys
    fi
  else
    __chromapm_cached_root=''
    __chromapm_cached_phys=''
  fi
  local state_home=${XDG_STATE_HOME:-$HOME/.local/state}
  local list_text=''
  local own_allowed=0
  local list_file=''
  local has_list=0
  if [[ -n $root_phys ]]; then
    list_file="$root_phys/.chromapm/environment.list"
    if [[ -f $list_file ]]; then
      has_list=1
      if __chromapm_read_file "$list_file"; then
        list_text=$__chromapm_read_result
        local relative=${root_phys#/}
        local allowed_file="$state_home/monochromatic-dev/allowed-lists/$relative/list"
        # What: the allowed copy is the copy of this checkout's list under the state folder, named by the checkout's real path.
        # Why: A list counts only when the two files hold the same bytes, so a changed list asks again.
        if [[ -f $allowed_file ]] && __chromapm_read_file "$allowed_file" && [[ $list_text == "$__chromapm_read_result" ]]; then
          own_allowed=1
        fi
      fi
    fi
  fi
  local is_agent=0
  if __chromapm_is_agent_shell; then
    is_agent=1
  fi
  local base_phys=''
  local apply_text=''
  local apply_allowed=0
  local hintable=0
  if [[ -n $root_phys ]]; then
    if [[ $own_allowed == 1 ]]; then
      # What: a checkout's own allowed list applies on its own path.
      # Why: this is the original allowance of every checkout and of a worktree allowed on its own.
      base_phys=$root_phys
      apply_text=$list_text
      apply_allowed=1
    else
      local worktree_ok=0
      if __chromapm_linked_worktree_main; then
        worktree_ok=1
      fi
      local forbidden=0
      if [[ $worktree_ok == 1 ]]; then
        local relative=${root_phys#/}
        if [[ -f "$state_home/monochromatic-dev/allowed-lists/$relative/forbidden" ]]; then
          forbidden=1
        fi
      fi
      if [[ $worktree_ok == 1 && $forbidden == 0 ]]; then
        local main_raw=$__chromapm_worktree_main
        local main_phys=${main_raw:A}
        local main_text=''
        local main_allowed=0
        if [[ -n $main_phys && -d $main_phys ]]; then
          local main_list="$main_phys/.chromapm/environment.list"
          if [[ -f $main_list ]] && __chromapm_read_file "$main_list"; then
            main_text=$__chromapm_read_result
            local main_relative=${main_phys#/}
            local main_allowed_file="$state_home/monochromatic-dev/allowed-lists/$main_relative/list"
            if [[ -f $main_allowed_file ]] && __chromapm_read_file "$main_allowed_file" && [[ $main_text == "$__chromapm_read_result" ]]; then
              main_allowed=1
            fi
          fi
        fi
        if [[ $main_allowed == 1 ]]; then
          if [[ $has_list == 1 && $list_text == "$main_text" ]]; then
            # What: rule 3: the worktree's own list has the bytes the main checkout's allowed copy holds.
            # Why: the person allowed exactly these relative folders for this repository.
            base_phys=$root_phys
            apply_text=$list_text
            apply_allowed=1
          else
            # What: rule 4: the worktree uses the main checkout's allowed list.
            # Why: nobody can allow each worktree made each day, and the main checkout's allowance covers its worktrees.
            base_phys=$main_phys
            apply_text=$main_text
            apply_allowed=1
            if [[ $has_list == 1 && $is_agent == 0 ]]; then
              hintable=1
            fi
          fi
        fi
      fi
      if [[ $apply_allowed == 0 && $has_list == 1 ]]; then
        # What: rule 5, or a worktree whose own list is not allowed and whose main checkout is not allowed either.
        # Why: a person needs the one thing to type, and an agent shell gets the hint as before.
        hintable=1
      fi
    fi
  fi
  if [[ $root_phys == "$__chromapm_applied_root" && $base_phys == "$__chromapm_applied_base" && $apply_allowed == "$__chromapm_applied_allowed" && $apply_text == "$__chromapm_applied_text" && $list_text == "$__chromapm_applied_own" && $hintable == "$__chromapm_applied_hintable" ]]; then
    if [[ $hintable == 1 ]]; then
      if [[ $__chromapm_hinted_root != "$root_phys" ]]; then
        print -r -u 2 -- "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow"
        __chromapm_hinted_root=$root_phys
      fi
    else
      __chromapm_hinted_root=''
    fi
    return 0
  fi
  __chromapm_restore
  __chromapm_applied_root=$root_phys
  __chromapm_applied_base=$base_phys
  __chromapm_applied_text=$apply_text
  __chromapm_applied_own=$list_text
  __chromapm_applied_allowed=$apply_allowed
  __chromapm_applied_hintable=$hintable
  # What: a change of the checkout, of its list or of what is allowed forgets the last hint.
  # Why: a person who enters the project again, or whose list changed, needs the hint again,
  #  and one who moves around inside of it does not.
  __chromapm_hinted_root=''
  if [[ -z $root_phys ]]; then
    return 0
  fi
  if [[ $hintable == 1 ]]; then
    print -r -u 2 -- "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow"
    __chromapm_hinted_root=$root_phys
  fi
  if [[ $apply_allowed == 0 ]]; then
    return 0
  fi
  local rel=''
  local full=''
  if [[ $is_agent -eq 1 ]]; then
    # What: the three shadow folders are put first in the order search, pnpm, cargo.
    # Why: `.cache/path.bash` put them ahead of the real tools in an agent shell,
    #  and the loop prepends in reverse so the first named folder ends first on PATH.
    for rel in .cache/cargo-shadow-bin .cache/pnpm-shadow-bin .cache/search-shadow-bin; do
      full="$base_phys/$rel"
      if [[ -d $full ]]; then
        __chromapm_move_to_front "$full"
      fi
    done
  fi
  local line=''
  # What: every list line is one folder, a line starting with `#` is a comment, and a relative path inside the checkout is added.
  # Why: The hook adds no folder outside the checkout and no folder a PATH cannot carry.
  # What: `${(f)text}` splits a text at its line breaks.
  # Why: a loop with `read` would ask the system for every single character.
  for line in ${(f)apply_text}; do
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
    full="$base_phys/$line"
    if (( ! ${path[(Ie)$full]} )); then
      path+=("$full")
      __chromapm_added+=("$full")
    fi
  done
  export PATH
  __chromapm_export_record
  return 0
}

# What: runs after a folder change so the next command of `cd dir && command` sees the new folders.
# Why: zsh reports the folder change through its own hook interface with no extra Enter.
#
# In TS you'd write (pseudocode):
# ```ts
# function onChpwd(): void { refresh(); }
# ```
__chromapm_on_chpwd() {
  emulate -L zsh
  __chromapm_refresh
  return 0
}

# What: runs before every command so an allowed or forbidden list counts at the next command.
# Why: zsh has a pre-command hook and the status of the last command stays available to the command.
#
# In TS you'd write (pseudocode):
# ```ts
# function onPreexec(): number { const code = lastExitCode; refresh(); return code; }
# ```
__chromapm_on_preexec() {
  emulate -L zsh
  local code=$?
  __chromapm_refresh
  return $code
}

typeset -ga __chromapm_added
typeset -g __chromapm_applied_root='chromapm-not-applied-yet'
typeset -g __chromapm_applied_base='chromapm-not-applied-yet'
typeset -g __chromapm_applied_text=''
typeset -g __chromapm_applied_own=''
typeset -g __chromapm_applied_allowed=0
typeset -g __chromapm_applied_hintable=0
typeset -g __chromapm_hinted_root=''
typeset -g __chromapm_cached_root=''
typeset -g __chromapm_cached_phys=''
__chromapm_added=()
# What: takes the inherited record as this shell's own additions for folders still on PATH.
# Why: A shell started from inside a checkout must take those folders away before adding what its own folder needs.
if [[ -n ${CHROMAPM_FOLDERS_ON_PATH-} ]]; then
  for folder in ${(s.:.)CHROMAPM_FOLDERS_ON_PATH}; do
    if [[ -n $folder ]] && (( ${path[(Ie)$folder]} )); then
      __chromapm_added+=("$folder")
    fi
  done
fi

autoload -Uz add-zsh-hook
add-zsh-hook chpwd __chromapm_on_chpwd
add-zsh-hook preexec __chromapm_on_preexec

# What: applies the list of the folder the shell starts in.
# Why: A shell opened inside a checkout has the folders before its first command, with no prompt needed.
__chromapm_refresh
