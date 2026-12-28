# What `chromapm init pwsh` prints.
# It puts the folders a checkout's list names on PATH while the shell is inside that checkout,
# behind the person's own folders,
# and takes exactly those folders away on leaving.
# It reads the checkout list and the copy this computer allowed with .NET file calls alone,
# so a prompt or a `cd` starts no program and no regular expression engine.
# Every value it reads, a path, a list line, the record and PATH, stays plain text:
# nothing in it is handed to PowerShell to parse or to run.

# What:
#   Joins a base folder and a relative path with one `/`.
# Why:
#   A base of `/` would get two slashes from a plain string join,
#   and the allowed copy's path is built from the checkout's real path.
#
# In TS you'd write (pseudocode):
# ```ts
# function joinPath(base: string, relative: string): string {
#   return base.endsWith('/') ? `${base}${relative}` : `${base}/${relative}`;
# }
# ```
function __chromapm_join {
  param([string]$base, [string]$relative)
  if ($base.EndsWith('/')) {
    return $base + $relative
  }
  return $base + '/' + $relative
}

# What:
#   Reads one file's exact bytes into the global `__chromapm_read_text` and `__chromapm_read_base64`,
#   and answers whether the file could be read whole.
# Why:
#   A checkout's list counts only when the allowed copy equals it byte for byte.
#   .NET reads the file in one piece,
#   the unread bytes are refused when they hold a NUL byte,
#   and base64 compares the two files exactly with no PowerShell wildcard or case folding.
#
# In TS you'd write (pseudocode):
# ```ts
# function readFile(file: string): { ok: boolean; text: string; key: string } {
#   try {
#     const bytes = readFileSync(file);
#     if (bytes.includes(0)) return { ok: false, text: '', key: '' };
#     return { ok: true, text: new TextDecoder().decode(bytes), key: bytes.toString('base64') };
#   } catch { return { ok: false, text: '', key: '' }; }
# }
# ```
function __chromapm_read_file {
  param([string]$file)
  $global:__chromapm_read_text = ''
  $global:__chromapm_read_base64 = ''
  if (-not [System.IO.File]::Exists($file)) {
    return $false
  }
  $bytes = $null
  try {
    $bytes = [System.IO.File]::ReadAllBytes($file)
  } catch {
    return $false
  }
  if ($null -eq $bytes) {
    return $false
  }
  if ([System.Array]::IndexOf($bytes, [byte]0) -ge 0) {
    return $false
  }
  $global:__chromapm_read_base64 = [System.Convert]::ToBase64String($bytes)
  $global:__chromapm_read_text = [System.Text.Encoding]::UTF8.GetString($bytes)
  return $true
}

# What:
#   Removes one trailing line end (a CRLF pair or a lone LF or CR) from a text.
# Why:
#   Git ends the `.git` file and the back pointer with a line break,
#   and the value used as a path is the text before it.
#
# In TS you'd write (pseudocode):
# ```ts
# function withoutOneLineEnd(text: string): string {
#   let value = text;
#   if (value.endsWith('\n')) value = value.slice(0, -1);
#   if (value.endsWith('\r')) value = value.slice(0, -1);
#   return value;
# }
# ```
function __chromapm_without_line_end {
  param([string]$value)
  if ($value.EndsWith("`n", [System.StringComparison]::Ordinal)) {
    $value = $value.Substring(0, $value.Length - 1)
  }
  if ($value.EndsWith("`r", [System.StringComparison]::Ordinal)) {
    $value = $value.Substring(0, $value.Length - 1)
  }
  return $value
}

# What:
#   Answers the main checkout of a linked Git worktree from this checkout's `.git` file and back pointer,
#   or `$null` when this folder is not a linked worktree.
# Why:
#   Rules 3 and 4 let a linked worktree borrow an allowed main checkout's folder allowance,
#   and the back pointer under `.git/worktrees/<name>/gitdir` proves the `.git` file belongs to this folder.
#   It reads plain text with .NET file calls, so no program and no regular expression engine is started.
#
# In TS you'd write (pseudocode):
# ```ts
# function linkedWorktreeMain(root: string, rootPhys: string): string | null {
#   const file = join(rootPhys, '.git');
#   if (!isFile(file)) return null;
#   const line = withoutOneLineEnd(readFile(file));
#   if (!line.startsWith('gitdir: ')) return null;
#   const gitdir = line.slice('gitdir: '.length);
#   if (!gitdir.startsWith('/')) return null;
#   for (const segment of gitdir.slice(1).split('/')) if (!segment || segment === '.' || segment === '..') return null;
#   const marker = '/.git/worktrees/';
#   const at = gitdir.lastIndexOf(marker);
#   if (at <= 0) return null;
#   const main = gitdir.slice(0, at);
#   const name = gitdir.slice(at + marker.length);
#   if (!name || name.includes('/') || name === '.' || name === '..') return null;
#   const back = withoutOneLineEnd(readFile(join(gitdir, 'gitdir')));
#   if (back !== join(rootPhys, '.git') && back !== join(root, '.git')) return null;
#   return main;
# }
# ```
function __chromapm_linked_worktree_main {
  param([string]$root, [string]$root_phys)
  $git_file = __chromapm_join $root_phys '.git'
  if (-not [System.IO.File]::Exists($git_file)) {
    return $null
  }
  if (-not (__chromapm_read_file $git_file)) {
    return $null
  }
  $git_line = __chromapm_without_line_end $global:__chromapm_read_text
  if (-not $git_line.StartsWith('gitdir: ', [System.StringComparison]::Ordinal)) {
    return $null
  }
  $gitdir = $git_line.Substring(8)
  if (-not $gitdir.StartsWith('/', [System.StringComparison]::Ordinal)) {
    return $null
  }
  foreach ($segment in $gitdir.Substring(1).Split([char]'/')) {
    if ($segment.Length -eq 0 -or $segment -ceq '.' -or $segment -ceq '..') {
      return $null
    }
  }
  $marker = '/.git/worktrees/'
  $at = $gitdir.LastIndexOf($marker, [System.StringComparison]::Ordinal)
  if ($at -le 0) {
    return $null
  }
  $main = $gitdir.Substring(0, $at)
  $name = $gitdir.Substring($at + $marker.Length)
  if ($name.Length -eq 0 -or $name.IndexOf('/') -ge 0 -or $name -ceq '.' -or $name -ceq '..') {
    return $null
  }
  $back_file = __chromapm_join $gitdir 'gitdir'
  if (-not [System.IO.File]::Exists($back_file)) {
    return $null
  }
  if (-not (__chromapm_read_file $back_file)) {
    return $null
  }
  $back = __chromapm_without_line_end $global:__chromapm_read_text
  if ($back -cne (__chromapm_join $root_phys '.git') -and $back -cne (__chromapm_join $root '.git')) {
    return $null
  }
  return $main
}

# What:
#   Answers whether this shell carries one of the variables that mark an agent shell.
# Why:
#   The hook must put the three shadow folders first for the same five variables the other shells use.
#
# In TS you'd write (pseudocode):
# ```ts
# function isAgentShell(): boolean {
#   return ['CLAUDECODE', 'CLAUDE_CODE_ENTRYPOINT', 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING', 'PI_CODING_AGENT', 'CODEX_THREAD_ID']
#     .some((name) => process.env[name] !== undefined);
# }
# ```
function __chromapm_is_agent_shell {
  foreach ($name in @('CLAUDECODE', 'CLAUDE_CODE_ENTRYPOINT', 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING', 'PI_CODING_AGENT', 'CODEX_THREAD_ID')) {
    if ($null -ne [System.Environment]::GetEnvironmentVariable($name)) {
      return $true
    }
  }
  return $false
}

# What:
#   Answers whether one folder stands on PATH as an exact entry.
# Why:
#   PATH lookup here is ordinal, so two names differing only in case are different folders,
#   and `.Contains` on the whole PATH text would match a part of a longer folder name.
#
# In TS you'd write (pseudocode):
# ```ts
# function pathContains(folder: string): boolean {
#   return (process.env.PATH ?? '').split(':').some((entry) => entry === folder);
# }
# ```
function __chromapm_path_contains {
  param([string]$folder)
  $separator = [char][System.IO.Path]::PathSeparator
  $path_text = [System.Environment]::GetEnvironmentVariable('PATH')
  if ($null -eq $path_text) {
    return $false
  }
  foreach ($entry in $path_text.Split($separator)) {
    if ([string]::Equals($entry, $folder, [System.StringComparison]::Ordinal)) {
      return $true
    }
  }
  return $false
}

# What:
#   Removes one occurrence of one folder from PATH.
# Why:
#   Leaving a checkout takes away exactly the folders this hook added,
#   while a folder the person had or added stays where they left it.
#
# In TS you'd write (pseudocode):
# ```ts
# function removeFromPath(target: string): void {
#   const parts = (process.env.PATH ?? '').split(':');
#   const place = parts.indexOf(target);
#   if (place < 0) return;
#   parts.splice(place, 1);
#   process.env.PATH = parts.join(':');
# }
# ```
function __chromapm_remove_from_path {
  param([string]$target)
  $separator = [char][System.IO.Path]::PathSeparator
  $path_text = [System.Environment]::GetEnvironmentVariable('PATH')
  if ($null -eq $path_text) {
    return
  }
  $parts = $path_text.Split($separator)
  $place = -1
  for ($index = 0; $index -lt $parts.Length; $index++) {
    if ([string]::Equals($parts[$index], $target, [System.StringComparison]::Ordinal)) {
      $place = $index
      break
    }
  }
  if ($place -lt 0) {
    return
  }
  $kept = [System.Collections.Generic.List[string]]::new()
  for ($index = 0; $index -lt $parts.Length; $index++) {
    if ($index -ne $place) {
      $kept.Add($parts[$index])
    }
  }
  $env:PATH = [string]::Join([string]$separator, $kept.ToArray())
}

# What:
#   Writes the folders this hook added into the single exported record.
# Why:
#   A shell started from this one inherits PATH but not this hook's own state,
#   so the record lets it take those folders away before adding what its folder needs.
#   The record is colon-joined in PATH order by every shell of this repository.
#
# In TS you'd write (pseudocode):
# ```ts
# function exportRecord(): void {
#   if (added.length === 0) { delete process.env.CHROMAPM_FOLDERS_ON_PATH; return; }
#   process.env.CHROMAPM_FOLDERS_ON_PATH = added.join(':');
# }
# ```
function __chromapm_export_record {
  if ($global:__chromapm_added.Count -eq 0) {
    $env:CHROMAPM_FOLDERS_ON_PATH = $null
    return
  }
  $env:CHROMAPM_FOLDERS_ON_PATH = [string]::Join(':', $global:__chromapm_added.ToArray())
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
#   const wasPresent = pathContains(target);
#   if (wasPresent) removeFromPath(target);
#   process.env.PATH = process.env.PATH ? `${target}:${process.env.PATH}` : target;
#   if (!wasPresent) added.unshift(target);
# }
# ```
function __chromapm_move_to_front {
  param([string]$target)
  $was_present = __chromapm_path_contains $target
  if ($was_present) {
    __chromapm_remove_from_path $target
  }
  $separator = [string][System.IO.Path]::PathSeparator
  $path_text = [System.Environment]::GetEnvironmentVariable('PATH')
  if ([string]::IsNullOrEmpty($path_text)) {
    $env:PATH = $target
  } else {
    $env:PATH = $target + $separator + $path_text
  }
  if (-not $was_present) {
    $global:__chromapm_added.Insert(0, $target)
  }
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
#   for (const folder of [...added]) removeFromPath(folder);
#   added = [];
#   exportRecord();
# }
# ```
function __chromapm_restore {
  foreach ($folder in $global:__chromapm_added.ToArray()) {
    __chromapm_remove_from_path $folder
  }
  $global:__chromapm_added.Clear()
  __chromapm_export_record
}

# What:
#   Makes the state variables exist after the shell starts,
#   and takes the inherited record as this shell's own additions for folders still on PATH.
# Why:
#   A shell started inside a checkout inherits PATH and the record,
#   and its first refresh must take those folders away before adding what its own folder needs.
#   A recorded folder no longer on PATH is ignored, so nothing outside the record is taken away.
#
# In TS you'd write (pseudocode):
# ```ts
# function initState(): void {
#   if (initialized) return;
#   added = []; appliedRoot = 'chromapm-not-applied-yet'; appliedText = ''; appliedAllowed = 0;
#   hintedRoot = ''; cachedRoot = ''; cachedPhys = ''; initialized = true;
#   const record = process.env.CHROMAPM_FOLDERS_ON_PATH ?? '';
#   for (const folder of record.split(':').filter(Boolean)) if (pathContains(folder)) added.push(folder);
# }
# ```
function __chromapm_init_state {
  if ($null -ne $global:__chromapm_initialized) {
    return
  }
  $global:__chromapm_added = [System.Collections.Generic.List[string]]::new()
  # What: the initial applied root is a value no checkout's physical path can have.
  # Why: an inherited record must meet a refresh that takes its folders away even outside every checkout.
  $global:__chromapm_applied_root = 'chromapm-not-applied-yet'
  $global:__chromapm_applied_base = 'chromapm-not-applied-yet'
  $global:__chromapm_applied_text = ''
  $global:__chromapm_applied_own = ''
  $global:__chromapm_applied_allowed = 0
  $global:__chromapm_applied_hintable = 0
  $global:__chromapm_hinted_root = ''
  $global:__chromapm_cached_root = ''
  $global:__chromapm_cached_phys = ''
  $global:__chromapm_initialized = 1
  $record = [System.Environment]::GetEnvironmentVariable('CHROMAPM_FOLDERS_ON_PATH')
  if (-not [string]::IsNullOrEmpty($record)) {
    foreach ($folder in $record.Split([char]':')) {
      if ($folder.Length -gt 0 -and (__chromapm_path_contains $folder)) {
        $global:__chromapm_added.Add($folder)
      }
    }
  }
}

# What:
#   Answers the physical path of a folder, resolving every link on the way.
# Why:
#   The allowed copy is named by the checkout's real path,
#   and a checkout reached through a link must add its real folders.
#   .NET resolves each component itself, so no program is started.
#
# In TS you'd write (pseudocode):
# ```ts
# function physicalPath(logical: string): string {
#   let pending = path.resolve(logical);
#   for (let guard = 0; guard < 40; guard++) {
#     const segments = pending.split('/').filter(Boolean);
#     let current = '';
#     let changed = false;
#     for (let i = 0; i < segments.length; i++) {
#       const candidate = `${current}/${segments[i]}`;
#       const link = lstatSync(candidate).linkTarget();
#       if (link !== null) {
#         const target = link.startsWith('/') ? link : `${path.dirname(candidate)}/${link}`;
#         pending = path.resolve(target + '/' + segments.slice(i + 1).join('/'));
#         changed = true;
#         break;
#       }
#       current = candidate;
#     }
#     if (!changed) return current === '' ? '/' : current;
#   }
#   return path.resolve(logical);
# }
# ```
function __chromapm_physical_path {
  param([string]$logical)
  if ([string]::IsNullOrEmpty($logical)) {
    return ''
  }
  $pending = [System.IO.Path]::GetFullPath($logical)
  for ($guard = 0; $guard -lt 40; $guard++) {
    $segments = $pending.Split([char]'/')
    $current = ''
    $changed = $false
    for ($index = 0; $index -lt $segments.Length; $index++) {
      $segment = $segments[$index]
      if ($segment.Length -eq 0) {
        continue
      }
      $candidate = $current + '/' + $segment
      $link = ''
      if ([System.IO.Directory]::Exists($candidate) -or [System.IO.File]::Exists($candidate)) {
        try {
          $link = [System.IO.DirectoryInfo]::new($candidate).LinkTarget
        } catch {
          $link = ''
        }
      }
      if (-not [string]::IsNullOrEmpty($link)) {
        $target = ''
        if ($link.StartsWith('/')) {
          $target = $link
        } else {
          $parent = [System.IO.Path]::GetDirectoryName($candidate)
          if ([string]::IsNullOrEmpty($parent)) {
            $target = '/' + $link
          } else {
            $target = $parent + '/' + $link
          }
        }
        $rest = ''
        for ($later = $index + 1; $later -lt $segments.Length; $later++) {
          if ($segments[$later].Length -gt 0) {
            $rest = $rest + '/' + $segments[$later]
          }
        }
        $pending = [System.IO.Path]::GetFullPath($target + $rest)
        $changed = $true
        break
      }
      $current = $candidate
    }
    if (-not $changed) {
      if ($current.Length -eq 0) {
        return '/'
      }
      return $current
    }
  }
  return [System.IO.Path]::GetFullPath($logical)
}

# What:
#   Writes the hint about a list that is not allowed on standard error.
# Why:
#   The hint names the one thing to type,
#   and writing through the console keeps it off PowerShell's warning stream and out of `$Error`.
#
# In TS you'd write (pseudocode):
# ```ts
# function warnNotAllowed(root: string): void {
#   process.stderr.write(`chromapm: ${root} has a folders list that is not allowed on this computer. Type: chromapm allow\n`);
# }
# ```
function __chromapm_warn_not_allowed {
  param([string]$root)
  [System.Console]::Error.WriteLine('chromapm: ' + $root + ' has a folders list that is not allowed on this computer. Type: chromapm allow')
}

# What:
#   Reads the current folder, its list, the allowed copies and any linked worktree's main checkout,
#   then applies the folders that hold there.
# Why:
#   It runs at shell start, after each folder change and before each prompt,
#   so a change made in this terminal by `chromapm allow`, `forbid` or `install` counts at the next command.
#
# In TS you'd write (pseudocode):
# ```ts
# function refresh(): void {
#   initState();
#   const root = findCheckoutRoot(process.cwd());
#   const physical = root ? physicalPath(root) : '';
#   const own = physical ? readOwnList(physical) : none;
#   const ownAllowed = own && allowedCopyMatches(physical, own.key);
#   let base = ''; let applyText = ''; let applyKey = ''; let applyAllowed = 0; let hintable = 0;
#   if (physical && ownAllowed) { base = physical; applyText = own.text; applyKey = own.key; applyAllowed = 1; }
#   else if (physical && linkedWorktreeMain(root, physical) && !forbidMarker(physical)) {
#     const main = physicalPath(mainRaw); const mainList = readAllowedCopy(main);
#     if (mainList) { if (hasList && own.key === mainList.key) { base = physical; applyText = own.text; applyKey = own.key; applyAllowed = 1; }
#       else { base = main; applyText = mainList.text; applyKey = mainList.key; applyAllowed = 1; if (hasList && !agent) hintable = 1; } }
#   }
#   if (physical && !applyAllowed && !ownAllowed && hasList) hintable = 1;
#   if (stateUnchanged(physical, base, applyKey, applyAllowed, hintable)) { warnOnce(hintable); return; }
#   restore(); state = { physical, base, applyKey, applyAllowed, hintable }; warnedRoot = '';
#   if (!physical) return; if (!applyAllowed) { warnOnce(hintable); return; }
#   apply(base, applyText);
# }
# ```
function __chromapm_refresh {
  __chromapm_init_state
  $dir = $PWD.Path
  $root = ''
  # What: the loop walks from the current folder up until it meets a list or a checkout edge.
  # Why: The nearest list is the worktree's own list, and `.git` names the worktree as the place the shell stands in.
  while ($true) {
    if ([System.IO.File]::Exists((__chromapm_join $dir '.chromapm/environment.list'))) {
      $root = $dir
      break
    }
    $git_path = __chromapm_join $dir '.git'
    if ([System.IO.Directory]::Exists($git_path) -or [System.IO.File]::Exists($git_path)) {
      $root = $dir
      break
    }
    if ($dir -eq '/') {
      break
    }
    $parent = [System.IO.Path]::GetDirectoryName($dir)
    if ([string]::IsNullOrEmpty($parent)) {
      break
    }
    $dir = $parent
  }
  $root_phys = ''
  if ($root.Length -gt 0) {
    # What: the physical path is reused while the logical root stays the same.
    # Why: Resolving a path touches the file system, and an ordinary prompt in one folder should not pay for it.
    if ($root -ceq $global:__chromapm_cached_root -and $global:__chromapm_cached_phys.Length -gt 0) {
      $root_phys = $global:__chromapm_cached_phys
    } else {
      $root_phys = __chromapm_physical_path $root
      if ([string]::IsNullOrEmpty($root_phys)) {
        $root_phys = $root
      }
      $global:__chromapm_cached_root = $root
      $global:__chromapm_cached_phys = $root_phys
    }
  } else {
    $global:__chromapm_cached_root = ''
    $global:__chromapm_cached_phys = ''
  }
  $state_home = [System.Environment]::GetEnvironmentVariable('XDG_STATE_HOME')
  if ([string]::IsNullOrEmpty($state_home)) {
    $home_dir = [System.Environment]::GetEnvironmentVariable('HOME')
    if ([string]::IsNullOrEmpty($home_dir)) {
      $home_dir = $HOME
    }
    $state_home = $home_dir + '/.local/state'
  }
  $list_text = ''
  $list_key = ''
  $own_allowed = 0
  $list_file = ''
  $has_list = 0
  if ($root_phys.Length -gt 0) {
    $list_file = __chromapm_join $root_phys '.chromapm/environment.list'
    if ([System.IO.File]::Exists($list_file)) {
      $has_list = 1
      if (__chromapm_read_file $list_file) {
        $list_text = $global:__chromapm_read_text
        $list_key = $global:__chromapm_read_base64
        $relative = $root_phys
        if ($relative.StartsWith('/')) {
          $relative = $relative.Substring(1)
        }
        $allowed_file = $state_home + '/monochromatic-dev/allowed-lists/' + $relative + '/list'
        # What: the allowed copy is the copy of this checkout's list under the state folder, named by the checkout's real path.
        # Why: A list counts only when the two files hold the same bytes, so a changed list asks again.
        if ([System.IO.File]::Exists($allowed_file)) {
          if (__chromapm_read_file $allowed_file) {
            if ($list_key -ceq $global:__chromapm_read_base64) {
              $own_allowed = 1
            }
          }
        }
      }
    }
  }
  $is_agent = 0
  if (__chromapm_is_agent_shell) {
    $is_agent = 1
  }
  $base_phys = ''
  $apply_text = ''
  $apply_key = ''
  $apply_allowed = 0
  $hintable = 0
  if ($root_phys.Length -gt 0) {
    if ($own_allowed -eq 1) {
      # What: a checkout's own allowed list applies on its own path.
      # Why: this is the original allowance of every checkout and of a worktree allowed on its own.
      $base_phys = $root_phys
      $apply_text = $list_text
      $apply_key = $list_key
      $apply_allowed = 1
    } else {
      $main_raw = __chromapm_linked_worktree_main $root $root_phys
      $forbidden = 0
      if ($null -ne $main_raw) {
        $relative = $root_phys
        if ($relative.StartsWith('/')) {
          $relative = $relative.Substring(1)
        }
        if ([System.IO.File]::Exists($state_home + '/monochromatic-dev/allowed-lists/' + $relative + '/forbidden')) {
          $forbidden = 1
        }
      }
      if ($null -ne $main_raw -and $forbidden -eq 0) {
        $main_phys = ''
        $main_text = ''
        $main_key = ''
        $main_allowed = 0
        if ([System.IO.Directory]::Exists($main_raw)) {
          $main_phys = __chromapm_physical_path $main_raw
          if ($main_phys.Length -gt 0) {
            $main_list = __chromapm_join $main_phys '.chromapm/environment.list'
            if ([System.IO.File]::Exists($main_list)) {
              if (__chromapm_read_file $main_list) {
                $main_text = $global:__chromapm_read_text
                $main_key = $global:__chromapm_read_base64
                $main_relative = $main_phys
                if ($main_relative.StartsWith('/')) {
                  $main_relative = $main_relative.Substring(1)
                }
                $main_allowed_file = $state_home + '/monochromatic-dev/allowed-lists/' + $main_relative + '/list'
                if ([System.IO.File]::Exists($main_allowed_file)) {
                  if (__chromapm_read_file $main_allowed_file) {
                    if ($main_key -ceq $global:__chromapm_read_base64) {
                      $main_allowed = 1
                    }
                  }
                }
              }
            }
          }
        }
        if ($main_allowed -eq 1) {
          if ($has_list -eq 1 -and $list_key -ceq $main_key) {
            # What: rule 3: the worktree's own list has the bytes the main checkout's allowed copy holds.
            # Why: the person allowed exactly these relative folders for this repository.
            $base_phys = $root_phys
            $apply_text = $list_text
            $apply_key = $list_key
            $apply_allowed = 1
          } else {
            # What: rule 4: the worktree uses the main checkout's allowed list.
            # Why: nobody can allow each worktree made each day, and the main checkout's allowance covers its worktrees.
            $base_phys = $main_phys
            $apply_text = $main_text
            $apply_key = $main_key
            $apply_allowed = 1
            if ($has_list -eq 1 -and $is_agent -eq 0) {
              $hintable = 1
            }
          }
        }
      }
      if ($apply_allowed -eq 0 -and $has_list -eq 1) {
        # What: rule 5, or a worktree whose own list is not allowed and whose main checkout is not allowed either.
        # Why: a person needs the one thing to type, and an agent shell gets the hint as before.
        $hintable = 1
      }
    }
  }
  if ($root_phys -ceq $global:__chromapm_applied_root -and $base_phys -ceq $global:__chromapm_applied_base -and $apply_allowed -eq $global:__chromapm_applied_allowed -and $apply_key -ceq $global:__chromapm_applied_text -and $list_key -ceq $global:__chromapm_applied_own -and $hintable -eq $global:__chromapm_applied_hintable) {
    if ($hintable -eq 1) {
      if ($global:__chromapm_hinted_root -cne $root_phys) {
        __chromapm_warn_not_allowed $root_phys
        $global:__chromapm_hinted_root = $root_phys
      }
    } else {
      $global:__chromapm_hinted_root = ''
    }
    return
  }
  __chromapm_restore
  $global:__chromapm_applied_root = $root_phys
  $global:__chromapm_applied_base = $base_phys
  $global:__chromapm_applied_text = $apply_key
  $global:__chromapm_applied_own = $list_key
  $global:__chromapm_applied_allowed = $apply_allowed
  $global:__chromapm_applied_hintable = $hintable
  # What: a change of the checkout, of its list or of what is allowed forgets the last hint.
  # Why: a person who enters the project again, or whose list changed, needs the hint again,
  #  and one who moves around inside of it does not.
  $global:__chromapm_hinted_root = ''
  if ($root_phys.Length -eq 0) {
    return
  }
  if ($hintable -eq 1) {
    __chromapm_warn_not_allowed $root_phys
    $global:__chromapm_hinted_root = $root_phys
  }
  if ($apply_allowed -eq 0) {
    return
  }
  if ($is_agent -eq 1) {
    # What: the three shadow folders are put first in the order search, pnpm, cargo.
    # Why: `.cache/path.bash` put them ahead of the real tools in an agent shell,
    #  and the loop prepends in reverse so the first named folder ends first on PATH.
    foreach ($relative_folder in @('.cache/cargo-shadow-bin', '.cache/pnpm-shadow-bin', '.cache/search-shadow-bin')) {
      $full = __chromapm_join $base_phys $relative_folder
      if ([System.IO.Directory]::Exists($full)) {
        __chromapm_move_to_front $full
      }
    }
  }
  # What: every list line is one folder, a line starting with `#` is a comment, and a relative path inside the checkout is added.
  # Why: The hook adds no folder outside the checkout and no folder a PATH cannot carry,
  #  and a line is read as plain text, never as a pattern or something to run.
  foreach ($line in $apply_text.Split([char]"`n")) {
    if ($line.Length -eq 0 -or $line.StartsWith('#')) {
      continue
    }
    if ($line.StartsWith('/') -or $line.IndexOf(':') -ge 0) {
      continue
    }
    $bad = $false
    foreach ($segment in $line.Split([char]'/')) {
      if ($segment.Length -eq 0 -or $segment -ceq '.' -or $segment -ceq '..') {
        $bad = $true
        break
      }
    }
    if ($bad) {
      continue
    }
    if ($is_agent -eq 1) {
      if ($line -ceq '.cache/search-shadow-bin' -or $line -ceq '.cache/pnpm-shadow-bin' -or $line -ceq '.cache/cargo-shadow-bin') {
        continue
      }
    }
    $full = __chromapm_join $base_phys $line
    if (-not (__chromapm_path_contains $full)) {
      $separator = [string][System.IO.Path]::PathSeparator
      $path_text = [System.Environment]::GetEnvironmentVariable('PATH')
      if ([string]::IsNullOrEmpty($path_text)) {
        $env:PATH = $full
      } else {
        $env:PATH = $path_text + $separator + $full
      }
      $global:__chromapm_added.Add($full)
    }
  }
  __chromapm_export_record
  return
}

# What:
#   Runs the refresh without letting a mistake in it reach the person's prompt or command.
# Why:
#   A hook that throws on every prompt would stop the person from using the shell.
#
# In TS you'd write (pseudocode):
# ```ts
# function guard(): void { try { refresh(); } catch { } }
# ```
function __chromapm_refresh_guarded {
  try {
    __chromapm_refresh
  } catch {
  }
}

# What:
#   Restores the last command's status and calls the person's own prompt function.
# Why:
#   Any command between restoring `$?` and calling their prompt resets `$?`,
#   so the restore and the call stand in one function with nothing between them.
#
# In TS you'd write (pseudocode):
# ```ts
# function callPreviousPrompt(previous: ScriptBlock, ok: boolean, code: number | null): string {
#   restoreLastExitCode(code); restoreQuestionMark(ok);
#   return previous();
# }
# ```
function __chromapm_call_previous_prompt {
  param($previous, [bool]$last_ok, $saved_exit_code)
  if ($null -eq $saved_exit_code) {
    $global:LASTEXITCODE = $null
  } else {
    $global:LASTEXITCODE = $saved_exit_code
  }
  if (-not $last_ok) {
    Write-Error 'The last command failed.' -ErrorAction Ignore
  } else {
    $null = $true
  }
  return (& $previous)
}

# What:
#   Steps this hook's folder change handler in front of any handler already installed,
#   and calls the earlier handler with the same arguments.
# Why:
#   PowerShell keeps one LocationChangedAction and somebody else may already have taken it,
#   so the earlier handler keeps working together with this hook,
#   and a handler that throws does not stop this hook's refresh.
#
# In TS you'd write (pseudocode):
# ```ts
# function installLocationHandler(): void {
#   if (installed) return;
#   const previous = command.LocationChangedAction;
#   command.LocationChangedAction = (sender, args) => {
#     if (previous) { try { previous(sender, args); } catch { } }
#     guard();
#   };
#   installed = true;
# }
# ```
function __chromapm_install_location_handler {
  if ($null -ne $global:__chromapm_location_installed) {
    return
  }
  $global:__chromapm_previous_location_action = $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction
  $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = {
    param($sender, $location_event_args)
    try {
      $previous = $global:__chromapm_previous_location_action
      if ($null -ne $previous) {
        foreach ($handler in $previous.GetInvocationList()) {
          try {
            $null = $handler.DynamicInvoke($sender, $location_event_args)
          } catch {
          }
        }
      }
    } catch {
    }
    __chromapm_refresh_guarded
  }
  $global:__chromapm_location_installed = 1
}

# What:
#   Installs the prompt function that refreshes before the person's own prompt,
#   keeping the prompt function that was there.
# Why:
#   PowerShell has no pre-command hook,
#   so a change on disk is seen here, before the next typed command runs,
#   and the person's own prompt function, colors and text stay.
#   The status of the last command stays visible to that prompt function.
#
# In TS you'd write (pseudocode):
# ```ts
# const current = getCommand('prompt');
# if (!installed || !current?.text.includes('__chromapm_refresh')) {
#   previousPrompt = current?.scriptBlock ?? null;
#   function prompt() {
#     const ok = $?; const code = $LASTEXITCODE;
#     guard();
#     restoreLastExitCode(code); restoreQuestionMark(ok);
#     return previousPrompt ? previousPrompt() : defaultPrompt();
#   }
# }
# ```
$current_prompt = Get-Command prompt -CommandType Function -ErrorAction SilentlyContinue
$prompt_is_ours = $false
if ($null -ne $current_prompt) {
  try {
    if ($current_prompt.ScriptBlock.ToString().Contains('__chromapm_refresh_guarded')) {
      $prompt_is_ours = $true
    }
  } catch {
    $prompt_is_ours = $false
  }
}
if (-not $prompt_is_ours) {
  if ($null -ne $current_prompt) {
    $global:__chromapm_previous_prompt = $current_prompt.ScriptBlock
  } else {
    $global:__chromapm_previous_prompt = $null
  }
  function global:prompt {
    $last_ok = $?
    $saved_exit_code = $LASTEXITCODE
    __chromapm_refresh_guarded
    $previous = $global:__chromapm_previous_prompt
    if ($null -ne $previous) {
      try {
        return (__chromapm_call_previous_prompt $previous $last_ok $saved_exit_code)
      } catch {
      }
    }
    return "PS $($executionContext.SessionState.Path.CurrentLocation)> "
  }
}

__chromapm_install_location_handler
__chromapm_refresh_guarded
