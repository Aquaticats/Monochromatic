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
#   Reads the current folder, its list, the allowed copy, and applies what holds.
# Why:
#   It runs at shell start, after each folder change and before each command,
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
function __chromapm_refresh
    set --local dir $PWD
    set --local root ''
    # What: the loop walks from the current folder up until it meets a list or a checkout edge.
    # Why: The nearest list is the worktree's own list, and `.git` stops a worktree from using an outer checkout's list.
    while true
        if test -f "$dir/.chromapm/environment.list"
            set root "$dir"
            break
        end
        if test -e "$dir/.git"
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
    set --local list_text ''
    set --local allowed 0
    set --local list_file ''
    set --local has_list 0
    if test -n "$root_phys"
        set list_file "$root_phys/.chromapm/environment.list"
        if test -f "$list_file"
            set has_list 1
            if __chromapm_read_file "$list_file"
                set list_text "$__chromapm_read_result"
                set --local state_home "$HOME/.local/state"
                if set --query XDG_STATE_HOME; and test -n "$XDG_STATE_HOME"
                    set state_home "$XDG_STATE_HOME"
                end
                set --local relative (string sub --start 2 -- "$root_phys")
                set --local allowed_file "$state_home/monochromatic-dev/allowed-lists/$relative/list"
                # What: the allowed copy is the copy of this checkout's list under the state folder, named by the checkout's real path.
                # Why: A list counts only when the two files hold the same bytes, so a changed list asks again.
                if test -f "$allowed_file"; and __chromapm_read_file "$allowed_file"
                    set --local allowed_text "$__chromapm_read_result"
                    if test "x$list_text" = "x$allowed_text"
                        set allowed 1
                    end
                end
            end
        end
    end
    if test "$root_phys" = "$__chromapm_applied_root"; and test "$allowed" = "$__chromapm_applied_allowed"; and test "x$list_text" = "x$__chromapm_applied_text"
        if test -n "$root_phys"; and test $allowed -eq 1
            set --global __chromapm_hinted_root ''
        else if test -n "$root_phys"; and test $has_list -eq 1; and test "$__chromapm_hinted_root" != "$root_phys"
            echo "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow" >&2
            set --global __chromapm_hinted_root "$root_phys"
        end
        return 0
    end
    __chromapm_restore
    set --global __chromapm_applied_root "$root_phys"
    set --global __chromapm_applied_text "$list_text"
    set --global __chromapm_applied_allowed "$allowed"
    # What: a change of the checkout, of its list or of what is allowed forgets the last hint.
    # Why: a person who enters the project again, or whose list changed, needs the hint again,
    #  and one who moves around inside of it does not.
    set --global __chromapm_hinted_root ''
    if test -z "$root_phys"
        return 0
    end
    if test $allowed -eq 0
        # What: an unallowed list adds nothing and is named once for this checkout.
        # Why: The person needs the one thing to type without a warning before every prompt.
        if test $has_list -eq 1; and test "$__chromapm_hinted_root" != "$root_phys"
            echo "chromapm: $root_phys has a folders list that is not allowed on this computer. Type: chromapm allow" >&2
            set --global __chromapm_hinted_root "$root_phys"
        end
        return 0
    end
    set --global __chromapm_hinted_root ''
    set --local is_agent 0
    if __chromapm_is_agent_shell
        set is_agent 1
    end
    set --local rel ''
    set --local full ''
    if test $is_agent -eq 1
        # What: the three shadow folders are put first in the order search, pnpm, cargo.
        # Why: `.cache/path.bash` put them ahead of the real tools in an agent shell,
        #  and the loop prepends in reverse so the first named folder ends first on PATH.
        for rel in .cache/cargo-shadow-bin .cache/pnpm-shadow-bin .cache/search-shadow-bin
            set full "$root_phys/$rel"
            if test -d "$full"
                __chromapm_move_to_front $full
            end
        end
    end
    set --local line ''
    set --local joining
    # What: every list line is one folder, a line starting with `#` is a comment, and a relative path inside the checkout is added.
    # Why: The hook adds no folder outside the checkout and no folder a PATH cannot carry.
    for line in (string split \n -- "$list_text")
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
        set full "$root_phys/$line"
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
set --global __chromapm_applied_text ''
set --global __chromapm_applied_allowed 0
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
