# What `folder-variables init pwsh` prints, and PowerShell 7 loads from its profile.
# Everything that begins with __folder_variables_ is only for this file.
# The hook compares the project's file and the text of both files with PowerShell and .NET calls alone,
# and starts the program only when one of them changed.
# LocationChangedAction runs before the next command at the new folder,
# so `cd project && command` sees the variables.
# This hook calls a LocationChangedAction and a prompt function that were there before it.
# A start file can be loaded again in the same shell,
# so the handlers and the state are set up only once.
# Any mistake in the hook is caught there and leaves the person's prompt and commands alone.

# Windows PowerShell has no features of PowerShell 7 this hook needs.
# Leaving before anything is defined keeps the shell as it was.
if ($PSVersionTable.PSVersion.Major -lt 7) {
  Write-Warning "folder-variables needs PowerShell 7 or newer, and this shell is PowerShell $($PSVersionTable.PSVersion), so its variables are left as they were. Load the hook in PowerShell 7 instead."
  return
}

# What:
# Finds the nearest project file upwards and leaves it in __folder_variables_found.
# Why:
# Only the nearest file counts, as in the other shells.
#
# In TS you'd write (pseudocode):
# ```ts
# let dir = cwd;
# for (;;) {
#   const candidate = join(dir, '.folder-variables.jsonc');
#   if (fileExists(candidate)) { found = candidate; return; }
#   const parent = dirname(dir);
#   if (!parent) { break; }
#   dir = parent;
# }
# found = '';
# ```
function __folder_variables_find {
  $dir = $PWD.ProviderPath
  $global:__folder_variables_found = ''
  while ($true) {
    $candidate = [System.IO.Path]::Combine($dir, '.folder-variables.jsonc')
    if ([System.IO.File]::Exists($candidate)) {
      $global:__folder_variables_found = $candidate
      return
    }
    $parent = [System.IO.Path]::GetDirectoryName($dir)
    if ([string]::IsNullOrEmpty($parent)) {
      return
    }
    $dir = $parent
  }
}

# What:
# Reads one file's exact text in one piece into __folder_variables_read_result.
# Why:
# ReadAllText asks the system once for the whole file,
# and a text with a NUL byte is refused, as in the other shells.
#
# In TS you'd write (pseudocode):
# ```ts
# try { const text = readFileSync(file, 'utf8'); return text.includes('\0') ? false : (result = text, true); }
# catch { return false; }
# ```
function __folder_variables_read_file($file) {
  $global:__folder_variables_read_result = ''
  if (-not [System.IO.File]::Exists($file)) {
    return $false
  }
  try {
    $text = [System.IO.File]::ReadAllText($file)
  } catch {
    return $false
  }
  if ($text.IndexOf([char]0) -ge 0) {
    return $false
  }
  $global:__folder_variables_read_result = $text
  return $true
}

# What:
# Captures which project file counts and the text of both files into __folder_variables_now_*.
# Why:
# The prompt compares these values and starts nothing when they did not move.
function __folder_variables_capture {
  __folder_variables_find
  $global:__folder_variables_now_project = $global:__folder_variables_found
  $global:__folder_variables_now_project_exists = 0
  $global:__folder_variables_now_project_read = 0
  $global:__folder_variables_now_project_text = ''
  if (-not [string]::IsNullOrEmpty($global:__folder_variables_now_project)) {
    $global:__folder_variables_now_project_exists = 1
    if (__folder_variables_read_file $global:__folder_variables_now_project) {
      $global:__folder_variables_now_project_read = 1
      $global:__folder_variables_now_project_text = $global:__folder_variables_read_result
    }
  }
  if ([string]::IsNullOrEmpty($global:__folder_variables_allowed)) {
    $config_home = $env:XDG_CONFIG_HOME
    if ([string]::IsNullOrEmpty($config_home)) {
      $home_dir = $env:HOME
      if ([string]::IsNullOrEmpty($home_dir)) {
        $home_dir = ''
      }
      $config_home = [System.IO.Path]::Combine($home_dir, '.config')
    }
    $global:__folder_variables_allowed = [System.IO.Path]::Combine($config_home, 'folder-variables', 'allowed.jsonc')
  }
  $global:__folder_variables_now_allowed_exists = 0
  $global:__folder_variables_now_allowed_read = 0
  $global:__folder_variables_now_allowed_text = ''
  if ([System.IO.File]::Exists($global:__folder_variables_allowed) -or [System.IO.Directory]::Exists($global:__folder_variables_allowed)) {
    $global:__folder_variables_now_allowed_exists = 1
    if (__folder_variables_read_file $global:__folder_variables_allowed) {
      $global:__folder_variables_now_allowed_read = 1
      $global:__folder_variables_now_allowed_text = $global:__folder_variables_read_result
    }
  }
}

# What:
# Answers whether the remembered project or the text of either file changed.
# Why:
# The caller starts the program only on a change.
function __folder_variables_changed {
  __folder_variables_capture
  if ($global:__folder_variables_applied_ready -ne 1) {
    return $true
  }
  if ($global:__folder_variables_now_project -cne $global:__folder_variables_applied_project) {
    return $true
  }
  if ($global:__folder_variables_now_project_exists -ne $global:__folder_variables_applied_project_exists) {
    return $true
  }
  if ($global:__folder_variables_now_project_read -ne $global:__folder_variables_applied_project_read) {
    return $true
  }
  if ($global:__folder_variables_now_project_text -cne $global:__folder_variables_applied_project_text) {
    return $true
  }
  if ($global:__folder_variables_now_allowed_exists -ne $global:__folder_variables_applied_allowed_exists) {
    return $true
  }
  if ($global:__folder_variables_now_allowed_read -ne $global:__folder_variables_applied_allowed_read) {
    return $true
  }
  if ($global:__folder_variables_now_allowed_text -cne $global:__folder_variables_applied_allowed_text) {
    return $true
  }
  return $false
}

# Remembers what the last apply saw.
function __folder_variables_remember {
  $global:__folder_variables_applied_ready = 1
  $global:__folder_variables_applied_project = $global:__folder_variables_now_project
  $global:__folder_variables_applied_project_exists = $global:__folder_variables_now_project_exists
  $global:__folder_variables_applied_project_read = $global:__folder_variables_now_project_read
  $global:__folder_variables_applied_project_text = $global:__folder_variables_now_project_text
  $global:__folder_variables_applied_allowed_exists = $global:__folder_variables_now_allowed_exists
  $global:__folder_variables_applied_allowed_read = $global:__folder_variables_now_allowed_read
  $global:__folder_variables_applied_allowed_text = $global:__folder_variables_now_allowed_text
}

# What:
# Runs the program when something changed and evaluates the plain lines it prints.
# Why:
# Process reads standard output as one text, so line ends and carriage returns inside a value stay exact.
# Nothing from this function may fail the person's command or prompt.
function __folder_variables_ask {
  if (-not (__folder_variables_changed)) {
    return
  }
  $commands = @(Get-Command -Name 'folder-variables' -CommandType Application -ErrorAction SilentlyContinue)
  if ($commands.Count -eq 0) {
    return
  }
  $start_info = [System.Diagnostics.ProcessStartInfo]::new()
  $start_info.FileName = $commands[0].Source
  $start_info.ArgumentList.Add('apply')
  $start_info.ArgumentList.Add('--shell')
  $start_info.ArgumentList.Add('pwsh')
  $start_info.ArgumentList.Add('--folder')
  $start_info.ArgumentList.Add($PWD.ProviderPath)
  $start_info.RedirectStandardOutput = $true
  $start_info.UseShellExecute = $false
  $start_info.StandardOutputEncoding = [System.Text.UTF8Encoding]::new($false)
  $output = ''
  $code = 1
  try {
    $process = [System.Diagnostics.Process]::Start($start_info)
    $output = $process.StandardOutput.ReadToEnd()
    $process.WaitForExit()
    $code = $process.ExitCode
    $process.Dispose()
  } catch {
    $output = ''
    $code = 1
  }
  if ($code -eq 0 -and $output.Length -gt 0) {
    try {
      $null = Invoke-Expression $output
    } catch {
    }
  }
  __folder_variables_remember
}

# Sets everything up once when the hook is loaded.
if ($null -eq (Get-Variable -Name '__folder_variables_loaded' -Scope Global -ErrorAction SilentlyContinue)) {
  $global:__folder_variables_loaded = 1
  $global:__folder_variables_allowed = ''
  $global:__folder_variables_applied_ready = 0
  $global:__folder_variables_applied_project = ''
  $global:__folder_variables_applied_project_exists = 0
  $global:__folder_variables_applied_project_read = 0
  $global:__folder_variables_applied_project_text = ''
  $global:__folder_variables_applied_allowed_exists = 0
  $global:__folder_variables_applied_allowed_read = 0
  $global:__folder_variables_applied_allowed_text = ''
  $global:__folder_variables_now_project = ''
  $global:__folder_variables_now_project_exists = 0
  $global:__folder_variables_now_project_read = 0
  $global:__folder_variables_now_project_text = ''
  $global:__folder_variables_now_allowed_exists = 0
  $global:__folder_variables_now_allowed_read = 0
  $global:__folder_variables_now_allowed_text = ''
  $env:FOLDER_VARIABLES_HOOK = [string]$PID

  $global:__folder_variables_previous_action = $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction
  $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = [System.EventHandler[System.Management.Automation.LocationChangedEventArgs]]{
    param($sender, $eventArgs)
    $previous = $global:__folder_variables_previous_action
    if ($null -ne $previous) {
      try {
        $previous.Invoke($sender, $eventArgs)
      } catch {
      }
    }
    try {
      $null = __folder_variables_ask
    } catch {
    }
  }

  $existing_prompt = Get-Command -Name 'prompt' -CommandType Function -ErrorAction SilentlyContinue
  if ($null -ne $existing_prompt) {
    $global:__folder_variables_previous_prompt = $existing_prompt.ScriptBlock
  } else {
    $global:__folder_variables_previous_prompt = $null
  }
  function prompt {
    try {
      $null = __folder_variables_ask
    } catch {
    }
    if ($null -ne $global:__folder_variables_previous_prompt) {
      $text = & $global:__folder_variables_previous_prompt
      return $text
    }
    return "PS $($ExecutionContext.SessionState.Path.CurrentLocation)> "
  }

  try {
    $null = __folder_variables_ask
  } catch {
  }
}
