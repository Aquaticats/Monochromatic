# What `chromapm init fish` prints.
# It puts the folders a checkout's list names on PATH while the shell is inside that checkout,
# behind the person's own folders,
# and takes exactly those folders away on leaving.
# It reads the checkout list and the copy this computer allowed with builtins alone,
# so a prompt or a `cd` starts no program and no regular expression engine.

# What:
#   Reads one file's exact bytes into the global `__chromapm_read_result`.
# Why:
#   A checkout's list counts only when the allowed copy equals it byte for byte,
#   and fish can compare two variables without starting a program.
#   `read -z` keeps line ends, and a second read after it sees the rest of a file that holds a NUL byte.
#
# In TS you'd write (pseudocode):
# ```ts
# function readFile(file: string): { ok: boolean; text: string } {
#   try { const text = readFileSync(file, 'utf8'); if (text.includes('\0')) return { ok: false, text: '' }; return { ok: true, text }; }
#   catch { return { ok: false, text: '' }; }
# }
# ```
function __chromapm_read_file --argument-names file
    set --global __chromapm_read_result ''
    if not test -f "$file"
        return 1
    end
    set --local value ''
    set --local rest ''
    begin
        read -z value
        read -z rest
    end < "$file"
    if test -n "$rest"
        return 1
    end
    set --global __chromapm_read_result "$value"
    return 0
end

# What:
#   Removes one occurrence of one folder from PATH.
# Why:
#   Leaving a checkout takes away exactly the folders this hook added,
#   while a folder the person had or added stays where they left it.
#
# In TS you'd write (pseudocode):
# ```ts
# function removeFromPath(target: string): void {
#   const index = PATH.indexOf(target);
#   if (index >= 0) PATH.splice(index, 1);
# }
# ```
function __chromapm_remove_from_path --argument-names target
    set --local place (contains --index -- $target $PATH)
    if set --query place[1]
        set --erase --global PATH[$place]
        set --global --export PATH $PATH
    end
end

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
function __chromapm_export_record
    if test (count $__chromapm_added) -eq 0
        set --erase --global CHROMAPM_FOLDERS_ON_PATH
        return 0
    end
    # What: fish treats a variable whose name ends in PATH as a colon-separated list and exports it joined with colons.
    # Why: One list keeps the record usable inside fish and one colon-joined variable in child processes.
    set --global --export CHROMAPM_FOLDERS_ON_PATH $__chromapm_added
end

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
function __chromapm_move_to_front --argument-names target
    set --local was_present 0
    if contains -- $target $PATH
        set was_present 1
        __chromapm_remove_from_path $target
    end
    set --global --export PATH $target $PATH
    if test $was_present -eq 0
        set --global __chromapm_added $target $__chromapm_added
    end
end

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
function __chromapm_restore
    if set --query __chromapm_added[1]
        # What: the folders are taken out of a copy, and PATH is set once.
        # Why: fish looks at the whole PATH again each time it is set,
        #  which adds up with the hundred folders of a large checkout.
        set --local kept $PATH
        for folder in $__chromapm_added
            set --local place (contains --index -- $folder $kept)
            if set --query place[1]
                set --erase kept[$place]
            end
        end
        set --global --export PATH $kept
    end
    set --global __chromapm_added
    __chromapm_export_record
end

# What:
#   Removes one trailing line end (a CRLF pair or a lone LF or CR) from a text.
#   The answer is in the global `__chromapm_without_line_end`.
# Why:
#   Git ends the `.git` file and the back pointer with a line break,
#   and the value used as a path is the text before it.
#
# In TS you'd write (pseudocode):
# ```ts
# function withoutOneLineEnd(text: string, result: string[]): void {
#   let value = text;
#   if (value.endsWith('\n')) value = value.slice(0, -1);
#   if (value.endsWith('\r')) value = value.slice(0, -1);
#   result[0] = value;
# }
# ```
function __chromapm_without_line_end --argument-names value
    set --local newline \n
    set --local carriage \r
    set --local length (string length -- "$value")
    if test $length -gt 0
        if string match --quiet -- "*$newline" -- "$value"
            set value (string sub --start 1 --length (math $length - 1) -- "$value" | string collect)
            set length (math $length - 1)
        end
    end
    if test $length -gt 0
        if string match --quiet -- "*$carriage" -- "$value"
            set value (string sub --start 1 --length (math $length - 1) -- "$value" | string collect)
        end
    end
    set --global __chromapm_without_line_end "$value"
end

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
#   const line = withoutOneLineEnd(readFile(file));
#   if (!line.startsWith('gitdir: ')) return undefined;
#   const gitdir = line.slice('gitdir: '.length);
#   if (!gitdir.startsWith('/')) return undefined;
#   for (const segment of gitdir.slice(1).split('/')) if (!segment || segment === '.' || segment === '..') return undefined;
#   const m = /^(.*)\/\.git\/worktrees\/([^/]+)$/.exec(gitdir);
#   if (!m || !m[1] || m[2] === '.' || m[2] === '..') return undefined;
#   const back = withoutOneLineEnd(readFile(join(gitdir, 'gitdir')));
#   if (back !== join(rootPhys, '.git') && back !== join(root, '.git')) return undefined;
#   return m[1];
# }
# ```
function __chromapm_linked_worktree_main --argument-names root root_phys
    set --global __chromapm_worktree_main ''
    set --local git_file "$root_phys/.git"
    if not test -f "$git_file"
        return 1
    end
    if not __chromapm_read_file "$git_file"
        return 1
    end
    __chromapm_without_line_end "$__chromapm_read_result"
    set --local git_line "$__chromapm_without_line_end"
    if not string match --quiet -- 'gitdir: *' -- "$git_line"
        return 1
    end
    set --local gitdir (string sub --start 9 -- "$git_line" | string collect)
    if not string match --quiet -- '/*' -- "$gitdir"
        return 1
    end
    set --local tail (string sub --start 2 -- "$gitdir" | string collect)
    for segment in (string split -- / -- "$tail")
        if test -z "$segment"; or test "$segment" = .; or test "$segment" = ..
            return 1
        end
    end
    if not string match --regex --quiet '^(?s)(?<wt_main>.+)/\.git/worktrees/(?<wt_name>[^/]+)$' -- "$gitdir"
        return 1
    end
    if test -z "$wt_main"; or test "$wt_name" = .; or test "$wt_name" = ..
        return 1
    end
    set --local back_file "$gitdir/gitdir"
    if not test -f "$back_file"
        return 1
    end
    if not __chromapm_read_file "$back_file"
        return 1
    end
    __chromapm_without_line_end "$__chromapm_read_result"
    set --local back "$__chromapm_without_line_end"
    if test "$back" != "$root_phys/.git"; and test "$back" != "$root/.git"
        return 1
    end
    set --global __chromapm_worktree_main "$wt_main"
    return 0
end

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
function __chromapm_is_agent_shell
    if set --query CLAUDECODE; or set --query CLAUDE_CODE_ENTRYPOINT; or set --query MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING; or set --query PI_CODING_AGENT; or set --query CODEX_THREAD_ID
        return 0
    end
    return 1
end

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
function __chromapm_refresh
    set --local dir $PWD
    set --local root ''
    # What: the loop walks from the current folder up until it meets a list or a checkout edge.
    # Why: The nearest list is the worktree's own list, and `.git` names the worktree as the place the shell stands in.
    while true
        if test -f "$dir/.chromapm/environment.list"
            set root "$dir"
            break
        end
        if test -e "$dir/.git"
            set root "$dir"
            break
        end
        if test "$dir" = /
            break
        end
        set dir (path dirname -- "$dir")
    end
    set --local root_phys ''
    if test -n "$root"
        # What: the physical path is reused while the logical root stays the same.
        # Why: Resolving a path touches the file system, and an ordinary prompt in one folder should not pay for it.
        if test "$root" = "$__chromapm_cached_root"; and test -n "$__chromapm_cached_phys"
            set root_phys "$__chromapm_cached_phys"
        else
            set root_phys (path resolve -- "$root")
            set root_phys "$root_phys[1]"
            set --global __chromapm_cached_root "$root"
            set --global __chromapm_cached_phys "$root_phys"
        end
    else
        set --global __chromapm_cached_root ''
        set --global __chromapm_cached_phys ''
    end
    set --local state_home "$HOME/.local/state"
    if set --query XDG_STATE_HOME; and test -n "$XDG_STATE_HOME"
        set state_home "$XDG_STATE_HOME"
    end
    set --local list_text ''
    set --local own_allowed 0
    set --local list_file ''
    set --local has_list 0
    if test -n "$root_phys"
        set list_file "$root_phys/.chromapm/environment.list"
        if test -f "$list_file"
            set has_list 1
            if __chromapm_read_file "$list_file"
                set list_text "$__chromapm_read_result"
                set --local relative (string sub --start 2 -- "$root_phys")
                set --local allowed_file "$state_home/monochromatic-dev/allowed-lists/$relative/list"
                # What: the allowed copy is the copy of this checkout's list under the state folder, named by the checkout's real path.
                # Why: A list counts only when the two files hold the same bytes, so a changed list asks again.
                if test -f "$allowed_file"; and __chromapm_read_file "$allowed_file"
                    set --local allowed_text "$__chromapm_read_result"
                    if test "x$list_text" = "x$allowed_text"
                        set own_allowed 1
                    end
                end
            end
        end
    end
    set --local is_agent 0
    if __chromapm_is_agent_shell
        set is_agent 1
    end
    set --local base_phys ''
    set --local apply_text ''
    set --local apply_allowed 0
    set --local hintable 0
    if test -n "$root_phys"
        if test $own_allowed -eq 1
            # What: a checkout's own allowed list applies on its own path.
            # Why: this is the original allowance of every checkout and of a worktree allowed on its own.
            set base_phys "$root_phys"
            set apply_text "$list_text"
            set apply_allowed 1
        else
            set --local worktree_ok 0
            if __chromapm_linked_worktree_main "$root" "$root_phys"
                set worktree_ok 1
            end
            set --local forbidden 0
            if test $worktree_ok -eq 1
                set --local relative (string sub --start 2 -- "$root_phys")
                if test -f "$state_home/monochromatic-dev/allowed-lists/$relative/forbidden"
                    set forbidden 1
                end
            end
            if test $worktree_ok -eq 1; and test $forbidden -eq 0
                set --local main_raw "$__chromapm_worktree_main"
                set --local main_text ''
                set --local main_allowed 0
                set --local main_phys ''
                if test -n "$main_raw"; and test -d "$main_raw"
                    set main_phys (path resolve -- "$main_raw")
                    set main_phys "$main_phys[1]"
                    set --local main_list "$main_phys/.chromapm/environment.list"
                    if test -f "$main_list"; and __chromapm_read_file "$main_list"
                        set main_text "$__chromapm_read_result"
                        set --local main_relative (string sub --start 2 -- "$main_phys")
                        set --local main_allowed_file "$state_home/monochromatic-dev/allowed-lists/$main_relative/list"
                        if test -f "$main_allowed_file"; and __chromapm_read_file "$main_allowed_file"
                            set --local main_allowed_text "$__chromapm_read_result"
                            if test "x$main_text" = "x$main_allowed_text"
                                set main_allowed 1
                            end
                        end
                    end
                end
                if test $main_allowed -eq 1
                    if test $has_list -eq 1; and test "x$list_text" = "x$main_text"
                        # What: rule 3: the worktree's own list has the bytes the main checkout's allowed copy holds.
                        # Why: the person allowed exactly these relative folders for this repository.
                        set base_phys "$root_phys"
                        set apply_text "$list_text"
                        set apply_allowed 1
                    else
                        # What: rule 4: the worktree uses the main checkout's allowed list.
                        # Why: nobody can allow each worktree made each day, and the main checkout's allowance covers its worktrees.
                        set base_phys "$main_phys"
                        set apply_text "$main_text"
                        set apply_allowed 1
                        if test $has_list -eq 1; and test $is_agent -eq 0
                            set hintable 1
                        end
                    end
                end
            end
            if test $apply_allowed -eq 0; and test $has_list -eq 1
                # What: rule 5, or a worktree whose own list is not allowed and whose main checkout is not allowed either.
                # Why: a person needs the one thing to type, and an agent shell gets the hint as before.
                set hintable 1
            end
        end
    end
    if test "$root_phys" = "$__chromapm_applied_root"; and test "$base_phys" = "$__chromapm_applied_base"; and test "$apply_allowed" = "$__chromapm_applied_allowed"; and test "x$apply_text" = "x$__chromapm_applied_text"; and test "x$list_text" = "x$__chromapm_applied_own"; and test "$hintable" = "$__chromapm_applied_hintable"
        if test $hintable -eq 1
            if test "$__chromapm_hinted_root" != "$root_phys"
                echo "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow" >&2
                set --global __chromapm_hinted_root "$root_phys"
            end
        else
            set --global __chromapm_hinted_root ''
        end
        return 0
    end
    __chromapm_restore
    set --global __chromapm_applied_root "$root_phys"
    set --global __chromapm_applied_base "$base_phys"
    set --global __chromapm_applied_text "$apply_text"
    set --global __chromapm_applied_own "$list_text"
    set --global __chromapm_applied_allowed "$apply_allowed"
    set --global __chromapm_applied_hintable "$hintable"
    # What: a change of the checkout, of its list or of what is allowed forgets the last hint.
    # Why: a person who enters the project again, or whose list changed, needs the hint again,
    #  and one who moves around inside of it does not.
    set --global __chromapm_hinted_root ''
    if test -z "$root_phys"
        return 0
    end
    if test $hintable -eq 1
        echo "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow" >&2
        set --global __chromapm_hinted_root "$root_phys"
    end
    if test $apply_allowed -eq 0
        return 0
    end
    set --local rel ''
    set --local full ''
    if test $is_agent -eq 1
        # What: the three shadow folders are put first in the order search, pnpm, cargo.
        # Why: `.cache/path.bash` put them ahead of the real tools in an agent shell,
        #  and the loop prepends in reverse so the first named folder ends first on PATH.
        for rel in .cache/cargo-shadow-bin .cache/pnpm-shadow-bin .cache/search-shadow-bin
            set full "$base_phys/$rel"
            if test -d "$full"
                __chromapm_move_to_front $full
            end
        end
    end
    set --local line ''
    set --local joining
    # What: every list line is one folder, a line starting with `#` is a comment, and a relative path inside the checkout is added.
    # Why: The hook adds no folder outside the checkout and no folder a PATH cannot carry.
    for line in (string split \n -- "$apply_text")
        switch "$line"
            case '' '#*'
                continue
        end
        set --local bad 0
        set --local segment ''
        for segment in (string split -- / -- "$line")
            if test -z "$segment"; or test "$segment" = .; or test "$segment" = ..
                set bad 1
                break
            end
        end
        if test $bad -eq 1
            continue
        end
        if string match --quiet -- '*:*' "$line"
            continue
        end
        if test $is_agent -eq 1
            switch "$line"
                case '.cache/search-shadow-bin' '.cache/pnpm-shadow-bin' '.cache/cargo-shadow-bin'
                    continue
            end
        end
        set full "$base_phys/$line"
        if not contains -- $full $PATH $joining
            set --append joining $full
        end
    end
    # What: `joining[1]` is there when at least one folder joins.
    # Why: PATH is set once for all of them, because fish looks at the whole PATH each time.
    if set --query joining[1]
        set --global --export PATH $PATH $joining
        set --append --global __chromapm_added $joining
    end
    __chromapm_export_record
    return 0
end

# What: runs after a folder change so the next command of `cd dir && command` sees the new folders.
# Why: fish reports the folder change through its own variable event with no extra Enter.
#
# In TS you'd write (pseudocode):
# ```ts
# function onPwd(): void { refresh(); }
# ```
function __chromapm_on_pwd --on-variable PWD
    __chromapm_refresh
end

# What: runs before every command so an allowed or forbidden list counts at the next command.
# Why: fish has a pre-command event and the status of the last command stays available to the command.
#
# In TS you'd write (pseudocode):
# ```ts
# function onPreexec(): void { refresh(); }
# ```
function __chromapm_on_preexec --on-event fish_preexec
    __chromapm_refresh
end

set --global __chromapm_added
set --global __chromapm_applied_root 'chromapm-not-applied-yet'
set --global __chromapm_applied_base 'chromapm-not-applied-yet'
set --global __chromapm_applied_text ''
set --global __chromapm_applied_own ''
set --global __chromapm_applied_allowed 0
set --global __chromapm_applied_hintable 0
set --global __chromapm_hinted_root ''
set --global __chromapm_cached_root ''
set --global __chromapm_cached_phys ''
# What: takes the inherited record as this shell's own additions for folders still on PATH.
# Why: A shell started from inside a checkout must take those folders away before adding what its own folder needs.
if set --query CHROMAPM_FOLDERS_ON_PATH; and test (count $CHROMAPM_FOLDERS_ON_PATH) -gt 0
    for folder in $CHROMAPM_FOLDERS_ON_PATH
        if test -n "$folder"; and contains -- $folder $PATH
            set --append --global __chromapm_added "$folder"
        end
    end
end

# What: applies the list of the folder the shell starts in.
# Why: A shell opened inside a checkout has the folders before its first command, with no prompt needed.
__chromapm_refresh
