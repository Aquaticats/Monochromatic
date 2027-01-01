# "secret init pwsh" prints this, and PowerShell reads it when a terminal opens.
# Everything that begins with __secret_ is only for this file.
# The lines here start the installed command by its full path.
# Which one starts when you type "secret" is up to your PATH.
# A mistake in this file never stops a command or the prompt that follows it.

# Takes a variable away.
# PowerShell hands $null to .NET as an empty text,
# and the variable would then stay there with nothing in it.
# A program that finds an empty key often tries to use it.
# [NullString]::Value is the way to hand over nothing at all.
function __secret_remove {
  param([string]$Name)
  [System.Environment]::SetEnvironmentVariable($Name, [NullString]::Value, 'Process')
}

# Sets a variable in this terminal and keeps what it was before.
function __secret_put {
  param([string]$Name, [string]$Value)
  $before = "__secret_before_$Name"
  $have = [System.Environment]::GetEnvironmentVariable($Name, 'Process')
  if ($null -ne $have) {
    [System.Environment]::SetEnvironmentVariable($before, $have, 'Process')
  }
  [System.Environment]::SetEnvironmentVariable($Name, $Value, 'Process')
  # A terminal that is opened from this one has to know which variables are not its own.
  if ($null -eq $global:__secret_names) {
    $global:__secret_names = @()
  }
  $global:__secret_names = @($global:__secret_names) + $Name
  [System.Environment]::SetEnvironmentVariable(
    '__secret_names',
    [string]::Join(' ', [string[]]$global:__secret_names),
    'Process'
  )
}

# Lets a program that needs "secret run" be typed as usual.
# A function or an alias that somebody made for this program stays as it is.
function __secret_program {
  param([string]$Place)
  $name = [System.IO.Path]::GetFileName($Place)
  if ($name -notmatch '^[A-Za-z0-9_][A-Za-z0-9_.+-]*$') {
    return
  }
  $existing = Get-Command -Name $name -CommandType Function, Alias -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($null -ne $existing) {
    return
  }
  try {
    $block = { & /usr/local/bin/secret run $Place @args }.GetNewClosure()
    Set-Item -Path "Function:global:$name" -Value $block -ErrorAction Stop
  } catch {
    return
  }
  if ($null -eq $global:__secret_programs) {
    $global:__secret_programs = @()
  }
  $global:__secret_programs = @($global:__secret_programs) + $name
}

# Puts everything back as it was.
function __secret_take_back {
  $names = @()
  if ($null -ne $global:__secret_names) {
    $names = @($global:__secret_names)
  } else {
    $inherited = [System.Environment]::GetEnvironmentVariable('__secret_names', 'Process')
    if (-not [string]::IsNullOrEmpty($inherited)) {
      $names = @($inherited -split ' ')
    }
  }
  foreach ($name in $names) {
    __secret_remove $name
    $before = "__secret_before_$name"
    $saved = [System.Environment]::GetEnvironmentVariable($before, 'Process')
    if ($null -ne $saved) {
      [System.Environment]::SetEnvironmentVariable($name, $saved, 'Process')
      __secret_remove $before
    }
  }
  foreach ($name in @($global:__secret_programs)) {
    Remove-Item -Path "Function:$name" -ErrorAction SilentlyContinue
  }
  $global:__secret_names = @()
  $global:__secret_programs = @()
  $global:__secret_by_folder = $null
  __secret_remove '__secret_names'
  __secret_remove '__secret_by_folder'
}

# The moment of the files the service looks at changed, or the folder did.
# One call per file reads its time in one piece,
# and no other program is started while nothing has changed.
function __secret_now {
  $parts = @()
  foreach ($path in @('/usr/local/bin/secret', "$env:HOME/.config/secret/rules.jsonc")) {
    try {
      $parts += [string][System.IO.File]::GetLastWriteTimeUtc($path).Ticks
    } catch {
      $parts += 'missing'
    }
  }
  $now = [string]::Join(' ', $parts)
  $by_folder = [System.Environment]::GetEnvironmentVariable('__secret_by_folder', 'Process')
  if (-not [string]::IsNullOrEmpty($by_folder) -or -not [string]::IsNullOrEmpty([string]$global:__secret_by_folder)) {
    $now += " $((Get-Location).Path)"
  }
  return $now
}

# This runs before each command, because PowerShell has no place to do something before a command.
# While nothing has changed it starts no program.
function __secret_renew {
  $saved_code = $global:LASTEXITCODE
  try {
    $now = __secret_now
    # -ceq and not -eq: two folders can have names that differ only in upper and lower case.
    if ($now -ceq [string]$global:__secret_known) {
      return
    }
    __secret_take_back
    # After an uninstallation nothing is left to ask, and the terminal is an ordinary one again.
    if ([System.IO.File]::Exists('/usr/local/bin/secret')) {
      $lines = @(& /usr/local/bin/secret init pwsh --for $PID 2>$null)
      if ($lines.Count -gt 0) {
        Invoke-Expression ([string]::Join("`n", [string[]]$lines))
      }
    }
    $now = __secret_now
    $global:__secret_known = $now
  } catch {
  } finally {
    if ($null -eq $saved_code) {
      $global:LASTEXITCODE = $null
    } else {
      $global:LASTEXITCODE = $saved_code
    }
  }
}

# Reads the Enter handler PSReadLine has now,
# so the handler that was there before ours goes on working.
function __secret_previous_enter {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static).GetValue($null)
    $instance = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $table = $type.GetField('_dispatchTable', $instance).GetValue($singleton)
    foreach ($entry in $table.GetEnumerator()) {
      if ([string]$entry.Key -eq 'Enter') {
        $handler = $entry.Value
        $flags = [System.Reflection.BindingFlags]::Public -bor [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
        $handler_type = $handler.GetType()
        return [pscustomobject]@{
          ScriptBlock = $handler_type.GetField('ScriptBlock', $flags).GetValue($handler)
          Action = $handler_type.GetField('Action', $flags).GetValue($handler)
          Brief = [string]$handler_type.GetField('BriefDescription', $flags).GetValue($handler)
        }
      }
    }
  } catch {
  }
  return $null
}

# Calls the Enter handler that was there before ours.
function __secret_call_previous_enter {
  param($Key, $Arg)
  $previous = $global:__secret_previous_enter
  if ($null -eq $previous) {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($Key, $Arg)
    return
  }
  if ($null -ne $previous.ScriptBlock) {
    $null = & $previous.ScriptBlock $Key $Arg
    return
  }
  if ($previous.Brief -eq 'AcceptLine') {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($Key, $Arg)
    return
  }
  if ($previous.Brief -eq 'CopyOrCancelLine') {
    [Microsoft.PowerShell.PSConsoleReadLine]::CopyOrCancelLine($Key, $Arg)
    return
  }
  if ($null -ne $previous.Action) {
    $null = $previous.Action.Invoke($Key, $Arg)
  }
}

# What can be typed after "secret". The command adds a line with the words below.
$global:__secret_commands = ''

# The Tab key completes the commands and the names of the secrets.
try {
  Register-ArgumentCompleter -CommandName secret -Native -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    # The words that end before the cursor. The one that is being typed ends at it.
    $words = @($commandAst.CommandElements |
      Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
      ForEach-Object { [string]$_ })
    $command = ''
    if ($words.Count -gt 1) {
      $command = $words[1]
    }
    if ($command -cin @('set', 'show', 'remove', 'get')) {
      $names = @(& /usr/local/bin/secret list 2>$null |
        ForEach-Object {
          if ([string]$_ -match '^([A-Za-z0-9_]+)  ') {
            $Matches[1]
          }
        } |
        Where-Object { $_ -like "$wordToComplete*" })
      foreach ($name in $names) {
        [System.Management.Automation.CompletionResult]::new($name, $name, 'ParameterValue', $name)
      }
    } elseif ($command -ceq 'run') {
      $names = @(Get-Command -Name "$wordToComplete*" -CommandType Application, Cmdlet, Function -ErrorAction SilentlyContinue |
        ForEach-Object { $_.Name } |
        Where-Object { $_ -like "$wordToComplete*" })
      foreach ($name in $names) {
        [System.Management.Automation.CompletionResult]::new($name, $name, 'ParameterValue', $name)
      }
    } elseif ($words.Count -eq 1) {
      foreach ($name in ([string]$global:__secret_commands -split ' ')) {
        if ($name -like "$wordToComplete*") {
          [System.Management.Automation.CompletionResult]::new($name, $name, 'ParameterValue', $name)
        }
      }
    }
  } -ErrorAction Stop
} catch {
}

# These belong to the terminal that this one was opened from.
$global:__secret_programs = @()
__secret_take_back

# Only a terminal a person types into has keys to wrap and a service to start in the background.
$__secret_interactive = (
  $Host.Name -eq 'ConsoleHost' -and
  -not [Console]::IsInputRedirected -and
  -not [Console]::IsOutputRedirected
)
if ($__secret_interactive) {
  if (-not $global:__secret_enter_installed) {
    try {
      if (-not (Get-Module -Name PSReadLine)) {
        Import-Module PSReadLine -ErrorAction Stop
      }
      $global:__secret_previous_enter = __secret_previous_enter
      $wrapper = {
        param($key, $arg)
        try {
          __secret_renew
        } catch {
        }
        __secret_call_previous_enter $key $arg
      }
      Set-PSReadLineKeyHandler -Key Enter -ScriptBlock $wrapper -ErrorAction Stop
      $global:__secret_enter_installed = $true
    } catch {
    }
  }
  # The service may have to start. It does so while the first command is being typed.
  try {
    $__secret_start = [System.Diagnostics.ProcessStartInfo]::new()
    $__secret_start.FileName = '/bin/sh'
    $__secret_start.ArgumentList.Add('-c')
    $__secret_start.ArgumentList.Add('/usr/local/bin/secret status </dev/null >/dev/null 2>&1 &')
    $__secret_start.UseShellExecute = $false
    $__secret_start.CreateNoWindow = $true
    [System.Diagnostics.Process]::Start($__secret_start) | Out-Null
  } catch {
  }
}
