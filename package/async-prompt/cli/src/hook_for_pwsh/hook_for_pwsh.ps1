# What `async-prompt init pwsh` prints.
# It keeps one worker alive while a prompt is being typed on Linux,
# ends that worker when a command starts, an empty Enter is pressed,
# Ctrl+C cancels the line, or the next prompt appears,
# and starts a fresh one for each new prompt.
# `prompt` returns what `async-prompt render` printed and declares its extra
# rows through `Set-PSReadLineOption -ExtraPromptLineCount`.
# The Enter key handler ends the worker before the line is accepted and notes
# the time the command starts for the duration.
# The Ctrl+C key handler ends the worker when the line is cancelled.
# `start`'s standard error is printed through the console's error stream so its
# notices show plainly without entering `$Error`.
# The shell's open end of the liveness pipe is kept in
# `$global:__async_prompt_liveness_stream`; writing one byte and closing it ends
# the worker and its process group.
# `$global:__async_prompt_drawn_marker` is the file that tells the worker the
# prompt is on the terminal and waits for typing; ending the worker removes it.
# On Windows the worker is one .NET Process whose standard input is kept open
# for the prompt; closing that stream ends the worker and its job object.
# The worker's output is read with BeginOutputReadLine, and its `result` lines
# repaint the prompt through PSReadLine's InvokePrompt.
# A start file can be loaded again in the same shell,
# so the key handlers and state are installed only once.

# Windows PowerShell, which Windows ships, has no ProcessStartInfo.ArgumentList,
# so no worker can be started there. Leaving the hook before anything is defined
# keeps the shell's own prompt; `return` leaves the hook, not the profile that loads it.
if ($PSVersionTable.PSVersion.Major -lt 7) {
  Write-Warning "async-prompt needs PowerShell 7 or newer, and this shell is PowerShell $($PSVersionTable.PSVersion), so its prompt is left as it was. Add the async-prompt line to the file `$PROFILE names in PowerShell 7, and remove it from this shell's profile."
  return
}

# Returns the plain prompt the shell draws itself: the folder and `>`.
# This is used when `async-prompt` is missing or `render` or `start` fails.
function __async_prompt_plain_prompt {
  return "PS $($executionContext.SessionState.Path.CurrentLocation)> "
}

# Ends the current worker through its liveness pipe.
# A byte wakes the worker even if another descriptor still holds the pipe,
# and closing the shell's end also gives it end-of-file.
function __async_prompt_end_worker {
  # The marker goes first: the worker looks at it right before it paints, and
  # nothing may be painted for this prompt from here on.
  $marker = $global:__async_prompt_drawn_marker
  $global:__async_prompt_drawn_marker = $null
  if (-not [string]::IsNullOrEmpty($marker)) {
    try {
      [System.IO.File]::Delete($marker)
    } catch {
    }
  }
  $stream = $global:__async_prompt_liveness_stream
  if ($null -eq $stream) {
    return
  }
  $global:__async_prompt_liveness_stream = $null
  try {
    $stream.WriteByte([byte][char]'.')
    $stream.Flush()
  } catch {
  }
  try {
    $stream.Dispose()
  } catch {
  }
}

# Tells PSReadLine how many rows above the prompt row the redraw must clear.
function __async_prompt_set_extra_rows([int]$rows) {
  try {
    if (Get-Command -Name Set-PSReadLineOption -ErrorAction SilentlyContinue) {
      Set-PSReadLineOption -ExtraPromptLineCount $rows
    }
  } catch {
  }
}

# Reads the terminal width, or 80 when the console does not report one.
function __async_prompt_width {
  try {
    $width = [Console]::WindowWidth
    if ($width -gt 0) {
      return [int]$width
    }
  } catch {
  }
  return 80
}

# Counts the PowerShell background jobs without changing the job list.
function __async_prompt_jobs {
  try {
    return @(Get-Job -ErrorAction SilentlyContinue).Count
  } catch {
    return 0
  }
}

# Formats the current moment as Unix epoch seconds with milliseconds.
# `async-prompt render` and `start` accept that text as `--command-started-at`
# and as `--prompt-appeared-at`.
function __async_prompt_now_seconds {
  $milliseconds = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
  $seconds = [long][math]::Floor($milliseconds / 1000)
  $fraction = [int]($milliseconds - ($seconds * 1000))
  return [string]::Format(
    [System.Globalization.CultureInfo]::InvariantCulture,
    '{0}.{1:000}',
    $seconds,
    $fraction
  )
}

# Returns PSReadLine's singleton object through reflection.
# Reflection is used because the public key-handler list hides the script
# block a previous hook installed.
function __async_prompt_readline_singleton {
  $type = [Microsoft.PowerShell.PSConsoleReadLine]
  $flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
  return $type.GetField('_singleton', $flags).GetValue($null)
}

# Reads the action currently bound to one key from PSReadLine's dispatch table.
function __async_prompt_key_handler([string]$key_name) {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $singleton = __async_prompt_readline_singleton
    $table = $type.GetField('_dispatchTable', $instance_flags).GetValue($singleton)
    foreach ($entry in $table.GetEnumerator()) {
      if ($entry.Key.ToString() -eq $key_name) {
        $handler = $entry.Value
        $handler_type = $handler.GetType()
        $public_instance = [System.Reflection.BindingFlags]::Public -bor [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
        $script = $handler_type.GetField('ScriptBlock', $public_instance).GetValue($handler)
        $action = $handler_type.GetField('Action', $public_instance).GetValue($handler)
        $brief = [string]$handler_type.GetField('BriefDescription', $public_instance).GetValue($handler)
        return [pscustomobject]@{
          ScriptBlock = $script
          Action = $action
          Brief = $brief
        }
      }
    }
  } catch {
  }
  return $null
}

# Calls the key handler that was bound before this hook.
function __async_prompt_call_handler($handler, $key, $arg) {
  if ($null -eq $handler) {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
    return
  }
  if ($null -ne $handler.ScriptBlock) {
    $null = & $handler.ScriptBlock $key $arg
    return
  }
  if ($handler.Brief -eq 'AcceptLine') {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
    return
  }
  if ($handler.Brief -eq 'CopyOrCancelLine') {
    [Microsoft.PowerShell.PSConsoleReadLine]::CopyOrCancelLine($key, $arg)
    return
  }
  if ($null -ne $handler.Action) {
    $null = $handler.Action.Invoke($key, $arg)
  }
}

# Says whether PSReadLine took the current line as accepted.
# CancelLine sets the same flag as AcceptLine, so a cancelled line counts too.
function __async_prompt_input_was_accepted {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $singleton = __async_prompt_readline_singleton
    return [bool]$type.GetField('_inputAccepted', $instance_flags).GetValue($singleton)
  } catch {
    return $false
  }
}

# Says whether the buffer PSReadLine holds parses as an incomplete command.
# It asks through the public GetBufferState overload so the answer comes from
# the current typed line before the Enter handler accepts it.
function __async_prompt_buffer_is_incomplete {
  try {
    $ast = $null
    $tokens = $null
    $parse_errors = $null
    $cursor = 0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$ast, [ref]$tokens, [ref]$parse_errors, [ref]$cursor)
    if ($null -eq $parse_errors) {
      return $false
    }
    foreach ($parse_error in $parse_errors) {
      if ($parse_error.IncompleteInput) {
        return $true
      }
    }
  } catch {
  }
  return $false
}

# Says whether PSReadLine is showing a continuation prompt because the command
# is not complete yet.
function __async_prompt_input_is_incomplete {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $singleton = __async_prompt_readline_singleton
    $errors = $type.GetField('_parseErrors', $instance_flags).GetValue($singleton)
    if ($null -eq $errors) {
      return $false
    }
    foreach ($parse_error in $errors) {
      if ($parse_error.IncompleteInput) {
        return $true
      }
    }
  } catch {
  }
  return $false
}

# Reads the text currently typed on PSReadLine's line.
function __async_prompt_buffer_text {
  $text = ''
  $cursor = 0
  try {
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$text, [ref]$cursor)
  } catch {
    return ''
  }
  return [string]$text
}

# Notes the start time for the duration when an accepted line is not blank.
function __async_prompt_note_command_start {
  $text = __async_prompt_buffer_text
  if ($text.Trim().Length -gt 0) {
    $global:__async_prompt_started_at = __async_prompt_now_seconds
  }
}

# Creates a FIFO in XDG_RUNTIME_DIR, opens the shell's end, and starts the
# worker through `async-prompt start` with the read end as descriptor 3.
function __async_prompt_start_worker(
  [string]$binary,
  [int]$width,
  [int]$reserved,
  [int]$status,
  $started_at,
  $appeared_at,
  [int]$jobs
) {
  $runtime = $env:XDG_RUNTIME_DIR
  if ([string]::IsNullOrEmpty($runtime)) {
    return $false
  }
  if (-not [System.IO.Path]::IsPathRooted($runtime)) {
    return $false
  }
  if (-not (Test-Path -LiteralPath $runtime -PathType Container)) {
    return $false
  }
  $mkfifo = Get-Command -Name mkfifo -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($null -eq $mkfifo) {
    return $false
  }
  $sh = Get-Command -Name sh -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($null -eq $sh) {
    return $false
  }
  $global:__async_prompt_counter = [int]$global:__async_prompt_counter + 1
  $random = [System.Random]::Shared.Next(0, 1000000)
  $liveness_path = [System.IO.Path]::Combine(
    $runtime,
    "async-prompt-liveness-$PID-$($global:__async_prompt_counter)-$random"
  )
  & $mkfifo.Source -- $liveness_path 2>$null
  if ($LASTEXITCODE -ne 0) {
    return $false
  }
  $stream = $null
  try {
    $stream = [System.IO.File]::Open(
      $liveness_path,
      [System.IO.FileMode]::Open,
      [System.IO.FileAccess]::ReadWrite,
      [System.IO.FileShare]::ReadWrite
    )
  } catch {
    try {
      [System.IO.File]::Delete($liveness_path)
    } catch {
    }
    return $false
  }
  $start_arguments = @(
    'start',
    '--liveness-fd=3',
    '--shell',
    'powershell',
    '--window-width',
    [string]$width,
    '--reserved-rows',
    [string]$reserved,
    '--exit-status',
    [string]$status,
    '--background-jobs',
    [string]$jobs
  )
  if ($null -ne $started_at -and "$started_at" -ne '') {
    $start_arguments += @('--command-started-at', [string]$started_at)
  }
  if ($null -ne $appeared_at -and "$appeared_at" -ne '') {
    $start_arguments += @('--prompt-appeared-at', [string]$appeared_at)
  }
  $stderr_path = [System.IO.Path]::Combine(
    $runtime,
    "async-prompt-stderr-$PID-$($global:__async_prompt_counter)-$random"
  )
  # `sh` sends standard error to a file so PowerShell does not turn it into
  # error records, opens the FIFO read-only as descriptor 3, then becomes
  # `async-prompt start`.  The shell keeps its read-write descriptor open in
  # `$stream` as the writer end.
  $sh_script = 'exec 2>"$2"; liveness=$1; shift 2; exec 3<"$liveness"; exec "$@"'
  $start_output = @(& $sh.Source -c $sh_script sh $liveness_path $stderr_path $binary @start_arguments)
  $start_code = $LASTEXITCODE
  # Printing the file through the console's own error stream leaves `$Error`
  # alone and shows it plainly, whereas PowerShell drops a native command's
  # standard error written from inside the prompt function.
  $stderr_text = ''
  try {
    if ([System.IO.File]::Exists($stderr_path)) {
      $stderr_text = [System.IO.File]::ReadAllText($stderr_path)
    }
  } catch {
  }
  try {
    [System.IO.File]::Delete($stderr_path)
  } catch {
  }
  if ($stderr_text.Length -gt 0) {
    try {
      [Console]::Error.Write($stderr_text)
    } catch {
    }
  }
  if ($start_code -ne 0) {
    try {
      $stream.Dispose()
    } catch {
    }
    try {
      [System.IO.File]::Delete($liveness_path)
    } catch {
    }
    return $false
  }
  $results_folder = ''
  if ($start_output.Count -gt 0) {
    $results_folder = ([string]$start_output[0]).Trim()
  }
  $global:__async_prompt_liveness_stream = $stream
  $global:__async_prompt_results_folder = $results_folder
  return $true
}

# Draws the prompt for one new prompt, or a repaint when no new prompt started.
function prompt {
  $last_ok = $?
  $saved_exit_code = $LASTEXITCODE
  $status = 0
  if (-not $last_ok) {
    if (($saved_exit_code -is [int]) -and ($saved_exit_code -ne 0)) {
      $status = [int]$saved_exit_code
    } else {
      $status = 1
    }
  }
  $is_new_prompt = [bool]$global:__async_prompt_new_prompt
  $global:__async_prompt_new_prompt = $false
  $started_at = $global:__async_prompt_started_at
  $global:__async_prompt_started_at = $null
  try {
    if ($is_new_prompt) {
      __async_prompt_end_worker
      $global:__async_prompt_used_plain = $false
      $global:__async_prompt_results_folder = $null
      $binary_info = Get-Command -Name 'async-prompt' -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
      if ($null -eq $binary_info) {
        $global:__async_prompt_used_plain = $true
        __async_prompt_set_extra_rows 0
        return (__async_prompt_plain_prompt)
      }
      $binary = $binary_info.Source
      $width = __async_prompt_width
      $jobs = __async_prompt_jobs
      $appeared_at = __async_prompt_now_seconds
      $render_arguments = @(
        'render',
        '--shell',
        'powershell',
        '--window-width',
        [string]$width,
        '--exit-status',
        [string]$status,
        '--background-jobs',
        [string]$jobs
      )
      if ($null -ne $started_at -and "$started_at" -ne '') {
        $render_arguments += @('--command-started-at', [string]$started_at)
      }
      if ($null -ne $appeared_at -and "$appeared_at" -ne '') {
        $render_arguments += @('--prompt-appeared-at', [string]$appeared_at)
      }
      $rendered_lines = @(& $binary @render_arguments 2>$null)
      $render_code = $LASTEXITCODE
      if ($render_code -ne 0) {
        $global:__async_prompt_used_plain = $true
        __async_prompt_set_extra_rows 0
        return (__async_prompt_plain_prompt)
      }
      $rendered = ($rendered_lines | ForEach-Object { [string]$_ }) -join "`n"
      # The worker paints the rows the prompt reserved above the row where
      # PSReadLine waits for typing, which is one row for every newline
      # `render` printed.
      $reserved = 0
      if ($rendered.Length -gt 0) {
        $reserved = [Math]::Max(0, $rendered.Split([char]"`n").Length - 1)
      }
      $global:__async_prompt_render_width = $width
      $global:__async_prompt_render_status = $status
      $global:__async_prompt_render_started_at = $started_at
      $global:__async_prompt_render_appeared_at = $appeared_at
      $global:__async_prompt_render_jobs = $jobs
      if (-not (__async_prompt_start_worker $binary $width $reserved $status $started_at $appeared_at $jobs)) {
        $global:__async_prompt_used_plain = $true
        __async_prompt_set_extra_rows 0
        return (__async_prompt_plain_prompt)
      }
      __async_prompt_set_extra_rows $reserved
      return $rendered
    }
    if ($global:__async_prompt_used_plain) {
      return (__async_prompt_plain_prompt)
    }
    $binary_info = Get-Command -Name 'async-prompt' -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($null -eq $binary_info) {
      $global:__async_prompt_used_plain = $true
      __async_prompt_set_extra_rows 0
      return (__async_prompt_plain_prompt)
    }
    $binary = $binary_info.Source
    $render_arguments = @(
      'render',
      '--shell',
      'powershell',
      '--window-width',
      [string]$global:__async_prompt_render_width,
      '--exit-status',
      [string]$global:__async_prompt_render_status,
      '--background-jobs',
      [string]$global:__async_prompt_render_jobs
    )
    if ($null -ne $global:__async_prompt_render_started_at -and "$($global:__async_prompt_render_started_at)" -ne '') {
      $render_arguments += @('--command-started-at', [string]$global:__async_prompt_render_started_at)
    }
    if ($null -ne $global:__async_prompt_render_appeared_at -and "$($global:__async_prompt_render_appeared_at)" -ne '') {
      $render_arguments += @('--prompt-appeared-at', [string]$global:__async_prompt_render_appeared_at)
    }
    if ($null -ne $global:__async_prompt_results_folder -and "$($global:__async_prompt_results_folder)" -ne '') {
      $render_arguments += @('--results-folder', [string]$global:__async_prompt_results_folder)
    }
    $rendered_lines = @(& $binary @render_arguments 2>$null)
    $render_code = $LASTEXITCODE
    if ($render_code -ne 0) {
      $global:__async_prompt_used_plain = $true
      __async_prompt_set_extra_rows 0
      return (__async_prompt_plain_prompt)
    }
    $rendered = ($rendered_lines | ForEach-Object { [string]$_ }) -join "`n"
    $reserved = 0
    if ($rendered.Length -gt 0) {
      $reserved = [Math]::Max(0, $rendered.Split([char]"`n").Length - 1)
    }
    __async_prompt_set_extra_rows $reserved
    return $rendered
  } finally {
    if ($null -eq $saved_exit_code) {
      $global:LASTEXITCODE = $null
    } else {
      $global:LASTEXITCODE = $saved_exit_code
    }
  }
}

# Installs the hook's state, prompt function and key handlers for an interactive
# PowerShell on Linux or Windows session.
if ($IsLinux) {
  if ($null -eq $global:__async_prompt_new_prompt) {
    $global:__async_prompt_new_prompt = $true
  }
  if ($null -eq $global:__async_prompt_counter) {
    $global:__async_prompt_counter = 0
  }
  try {
    if (-not (Get-Module -Name PSReadLine)) {
      Import-Module PSReadLine -ErrorAction SilentlyContinue
    }
  } catch {
  }
  if (-not $global:__async_prompt_keys_installed) {
    $enter_wrapper = {
      param($key, $arg)
      $previous = $global:__async_prompt_previous_enter
      $previous_is_accept = ($null -eq $previous) -or (
        ($null -eq $previous.ScriptBlock) -and ($previous.Brief -eq 'AcceptLine')
      )
      if ($previous_is_accept) {
        # End the worker before AcceptLine runs so no late result can paint over
        # the command's output.
        __async_prompt_end_worker
        __async_prompt_call_handler $previous $key $arg
        if (__async_prompt_input_was_accepted) {
          __async_prompt_note_command_start
          $global:__async_prompt_new_prompt = $true
        }
        return
      }
      __async_prompt_call_handler $previous $key $arg
      if (__async_prompt_input_was_accepted) {
        __async_prompt_note_command_start
        $global:__async_prompt_new_prompt = $true
        __async_prompt_end_worker
        return
      }
      if (__async_prompt_input_is_incomplete) {
        # The owner chose Stop on continuation: the worker ends at the first
        # Enter of a command of several lines too.
        __async_prompt_end_worker
      }
    }
    $ctrl_c_wrapper = {
      param($key, $arg)
      $previous = $global:__async_prompt_previous_ctrl_c
      __async_prompt_call_handler $previous $key $arg
      if (__async_prompt_input_was_accepted) {
        __async_prompt_end_worker
        $global:__async_prompt_new_prompt = $true
        $global:__async_prompt_started_at = $null
      }
    }
    $global:__async_prompt_previous_enter = __async_prompt_key_handler 'Enter'
    $global:__async_prompt_previous_ctrl_c = __async_prompt_key_handler 'Ctrl+c'
    try {
      Set-PSReadLineKeyHandler -Key Enter -ScriptBlock $enter_wrapper
      Set-PSReadLineKeyHandler -Key Ctrl+c -ScriptBlock $ctrl_c_wrapper
      $global:__async_prompt_keys_installed = $true
    } catch {
    }
  }
  # PowerShell prints the prompt returned by `prompt` before calling
  # `PSConsoleHostReadLine`, and PSReadLine sets the terminal to typing mode
  # earlier than that.  Writing a marker here tells this prompt's worker that
  # the prompt row is on the terminal, so an early result cannot paint over
  # the previous command's output before the new prompt appears.
  # The marker sits inside the results folder and has no `.result` suffix,
  # so reading results skips it and the results folder's removal cleans it up.
  if (-not $global:__async_prompt_console_host_readline_installed) {
    try {
      $existing_readline = Get-Command -Name PSConsoleHostReadLine -ErrorAction SilentlyContinue
      if ($null -ne $existing_readline) {
        # PSReadLine's own function, or one the profile put in its place, still
        # reads the line; this one only writes the marker before calling it.
        $global:__async_prompt_earlier_readline = $existing_readline.ScriptBlock
        function global:PSConsoleHostReadLine {
          # Save the status before writing the marker, because any successful
          # command would otherwise replace `$?` for the earlier function.
          $lastRunStatus = $?
          $marker_folder = $null
          try {
            $marker_folder = [string]$global:__async_prompt_results_folder
          } catch {
          }
          if (-not [string]::IsNullOrEmpty($marker_folder) -and [System.IO.Directory]::Exists($marker_folder)) {
            try {
              $global:__async_prompt_drawn_marker = [System.IO.Path]::Combine($marker_folder, 'prompt-drawn')
              [System.IO.File]::WriteAllText($global:__async_prompt_drawn_marker, '')
            } catch {
            }
          }
          # `$?` cannot be assigned, so an ignored error makes it false again;
          # it adds nothing to `$Error`.
          if (-not $lastRunStatus) {
            Write-Error 'The last command failed.' -ErrorAction Ignore
          } else {
            $null = $true
          }
          & $global:__async_prompt_earlier_readline
        }
        $global:__async_prompt_console_host_readline_installed = $true
      }
    } catch {
    }
  }
} else {
  # PowerShell on Windows keeps one worker Process for each prompt.  The
  # shell's end of its standard-input pipe stays open in the Process object;
  # closing that stream ends the worker and every process in its job object.

  # Ends the current Windows worker by closing its standard input and removing
  # its output event subscription, so a queued result cannot repaint later.
  function __async_prompt_end_worker_on_windows {
    $worker = $global:__async_prompt_worker
    $global:__async_prompt_worker = $null
    $global:__async_prompt_worker_instance = $null
    $global:__async_prompt_results_folder = $null
    $source_id = $global:__async_prompt_output_source_id
    $global:__async_prompt_output_source_id = $null
    $subscription = $global:__async_prompt_output_subscription
    $global:__async_prompt_output_subscription = $null
    if ($null -ne $source_id) {
      try {
        Unregister-Event -SourceIdentifier $source_id -ErrorAction SilentlyContinue
      } catch {
      }
      try {
        Get-Job -Name $source_id -ErrorAction SilentlyContinue | Remove-Job -Force -ErrorAction SilentlyContinue
      } catch {
      }
    }
    if ($null -ne $subscription) {
      try {
        Unregister-Event -SubscriptionId $subscription.Id -ErrorAction SilentlyContinue
      } catch {
      }
      try {
        Remove-Job -Id $subscription.Id -Force -ErrorAction SilentlyContinue
      } catch {
      }
    }
    if ($null -ne $worker) {
      # Closing the writing end of the worker's standard input is the end of
      # the worker and its whole job object.
      try {
        $worker.StandardInput.Close()
      } catch {
      }
      try {
        $worker.Dispose()
      } catch {
      }
    }
  }

  # Starts one prompt's Windows worker with its standard input and output
  # redirected, subscribes to its output lines and begins asynchronous reading.
  function __async_prompt_start_worker_on_windows(
    [string]$binary,
    [int]$width,
    [int]$reserved,
    [int]$status,
    $started_at,
    $appeared_at,
    [int]$jobs
  ) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $binary
    $psi.UseShellExecute = $false
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    $psi.CreateNoWindow = $true
    try {
      $location = Get-Location
      if ($null -ne $location -and $null -ne $location.ProviderPath -and $location.ProviderPath -ne '') {
        $psi.WorkingDirectory = [string]$location.ProviderPath
      }
    } catch {
    }
    $psi.ArgumentList.Add('start')
    $psi.ArgumentList.Add('--shell')
    $psi.ArgumentList.Add('powershell')
    $psi.ArgumentList.Add('--window-width')
    $psi.ArgumentList.Add([string]$width)
    $psi.ArgumentList.Add('--reserved-rows')
    $psi.ArgumentList.Add([string]$reserved)
    $psi.ArgumentList.Add('--exit-status')
    $psi.ArgumentList.Add([string]$status)
    $psi.ArgumentList.Add('--background-jobs')
    $psi.ArgumentList.Add([string]$jobs)
    if ($null -ne $started_at -and "$started_at" -ne '') {
      $psi.ArgumentList.Add('--command-started-at')
      $psi.ArgumentList.Add([string]$started_at)
    }
    if ($null -ne $appeared_at -and "$appeared_at" -ne '') {
      $psi.ArgumentList.Add('--prompt-appeared-at')
      $psi.ArgumentList.Add([string]$appeared_at)
    }
    $process = New-Object System.Diagnostics.Process
    $process.StartInfo = $psi
    try {
      if (-not $process.Start()) {
        return $false
      }
    } catch {
      return $false
    }
    $global:__async_prompt_counter = [int]$global:__async_prompt_counter + 1
    $instance = [int]$global:__async_prompt_counter
    $source_id = "async-prompt-worker-$PID-$instance"
    $global:__async_prompt_worker = $process
    $global:__async_prompt_worker_instance = $instance
    $global:__async_prompt_output_source_id = $source_id
    $global:__async_prompt_results_folder = $null
    $output_action = {
      $line = $Event.SourceEventArgs.Data
      $message_instance = $Event.MessageData
      if (
        $null -eq $global:__async_prompt_worker_instance -or
        $null -eq $message_instance -or
        [int]$message_instance -ne [int]$global:__async_prompt_worker_instance
      ) {
        return
      }
      if ($null -eq $line) {
        # A stream that ends before any results folder arrived means start
        # failed, so the next prompt falls back to the plain prompt.
        if ([string]::IsNullOrEmpty($global:__async_prompt_results_folder)) {
          $global:__async_prompt_used_plain = $true
        }
        return
      }
      if ($line -eq 'result') {
        try {
          [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
        } catch {
        }
        return
      }
      # The first line the worker prints is the prompt's results folder.
      $global:__async_prompt_results_folder = [string]$line
    }
    try {
      $global:__async_prompt_output_subscription = Register-ObjectEvent -InputObject $process -EventName OutputDataReceived -Action $output_action -MessageData $instance -SourceIdentifier $source_id
    } catch {
      $global:__async_prompt_worker = $null
      $global:__async_prompt_worker_instance = $null
      $global:__async_prompt_output_source_id = $null
      try {
        $process.StandardInput.Close()
      } catch {
      }
      try {
        $process.Dispose()
      } catch {
      }
      return $false
    }
    try {
      $process.BeginOutputReadLine()
    } catch {
      __async_prompt_end_worker_on_windows
      return $false
    }
    return $true
  }

  # Draws the prompt for one new prompt, or a repaint when no new prompt
  # started.  Only a new prompt starts a worker; every repaint runs render.
  function prompt {
    $last_ok = $?
    $saved_exit_code = $LASTEXITCODE
    $status = 0
    if (-not $last_ok) {
      if (($saved_exit_code -is [int]) -and ($saved_exit_code -ne 0)) {
        $status = [int]$saved_exit_code
      } else {
        $status = 1
      }
    }
    $is_new_prompt = [bool]$global:__async_prompt_new_prompt
    $global:__async_prompt_new_prompt = $false
    $started_at = $global:__async_prompt_started_at
    $global:__async_prompt_started_at = $null
    try {
      if ($is_new_prompt) {
        __async_prompt_end_worker_on_windows
        $global:__async_prompt_used_plain = $false
        $binary_info = Get-Command -Name 'async-prompt' -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($null -eq $binary_info) {
          $global:__async_prompt_used_plain = $true
          __async_prompt_set_extra_rows 0
          return (__async_prompt_plain_prompt)
        }
        $binary = $binary_info.Source
        $width = __async_prompt_width
        $jobs = __async_prompt_jobs
        $appeared_at = __async_prompt_now_seconds
        $render_arguments = @(
          'render',
          '--shell',
          'powershell',
          '--window-width',
          [string]$width,
          '--exit-status',
          [string]$status,
          '--background-jobs',
          [string]$jobs
        )
        if ($null -ne $started_at -and "$started_at" -ne '') {
          $render_arguments += @('--command-started-at', [string]$started_at)
        }
        if ($null -ne $appeared_at -and "$appeared_at" -ne '') {
          $render_arguments += @('--prompt-appeared-at', [string]$appeared_at)
        }
        $rendered_lines = @(& $binary @render_arguments 2>$null)
        $render_code = $LASTEXITCODE
        if ($render_code -ne 0) {
          $global:__async_prompt_used_plain = $true
          __async_prompt_set_extra_rows 0
          return (__async_prompt_plain_prompt)
        }
        $rendered = ($rendered_lines | ForEach-Object { [string]$_ }) -join "`n"
        $reserved = 0
        if ($rendered.Length -gt 0) {
          $reserved = [Math]::Max(0, $rendered.Split([char]"`n").Length - 1)
        }
        $global:__async_prompt_render_width = $width
        $global:__async_prompt_render_status = $status
        $global:__async_prompt_render_started_at = $started_at
        $global:__async_prompt_render_appeared_at = $appeared_at
        $global:__async_prompt_render_jobs = $jobs
        if (-not (__async_prompt_start_worker_on_windows $binary $width $reserved $status $started_at $appeared_at $jobs)) {
          $global:__async_prompt_used_plain = $true
          __async_prompt_set_extra_rows 0
          return (__async_prompt_plain_prompt)
        }
        __async_prompt_set_extra_rows $reserved
        return $rendered
      }
      if ($global:__async_prompt_used_plain) {
        return (__async_prompt_plain_prompt)
      }
      $binary_info = Get-Command -Name 'async-prompt' -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
      if ($null -eq $binary_info) {
        $global:__async_prompt_used_plain = $true
        __async_prompt_set_extra_rows 0
        return (__async_prompt_plain_prompt)
      }
      $binary = $binary_info.Source
      $render_arguments = @(
        'render',
        '--shell',
        'powershell',
        '--window-width',
        [string]$global:__async_prompt_render_width,
        '--exit-status',
        [string]$global:__async_prompt_render_status,
        '--background-jobs',
        [string]$global:__async_prompt_render_jobs
      )
      if ($null -ne $global:__async_prompt_render_started_at -and "$($global:__async_prompt_render_started_at)" -ne '') {
        $render_arguments += @('--command-started-at', [string]$global:__async_prompt_render_started_at)
      }
      if ($null -ne $global:__async_prompt_render_appeared_at -and "$($global:__async_prompt_render_appeared_at)" -ne '') {
        $render_arguments += @('--prompt-appeared-at', [string]$global:__async_prompt_render_appeared_at)
      }
      if ($null -ne $global:__async_prompt_results_folder -and "$($global:__async_prompt_results_folder)" -ne '') {
        $render_arguments += @('--results-folder', [string]$global:__async_prompt_results_folder)
      }
      $rendered_lines = @(& $binary @render_arguments 2>$null)
      $render_code = $LASTEXITCODE
      if ($render_code -ne 0) {
        $global:__async_prompt_used_plain = $true
        __async_prompt_set_extra_rows 0
        return (__async_prompt_plain_prompt)
      }
      $rendered = ($rendered_lines | ForEach-Object { [string]$_ }) -join "`n"
      $reserved = 0
      if ($rendered.Length -gt 0) {
        $reserved = [Math]::Max(0, $rendered.Split([char]"`n").Length - 1)
      }
      __async_prompt_set_extra_rows $reserved
      return $rendered
    } finally {
      if ($null -eq $saved_exit_code) {
        $global:LASTEXITCODE = $null
      } else {
        $global:LASTEXITCODE = $saved_exit_code
      }
    }
  }

  if ($null -eq $global:__async_prompt_new_prompt) {
    $global:__async_prompt_new_prompt = $true
  }
  if ($null -eq $global:__async_prompt_counter) {
    $global:__async_prompt_counter = 0
  }
  try {
    if (-not (Get-Module -Name PSReadLine)) {
      Import-Module PSReadLine -ErrorAction SilentlyContinue
    }
  } catch {
  }
  if (-not $global:__async_prompt_keys_installed) {
    $enter_wrapper = {
      param($key, $arg)
      $previous = $global:__async_prompt_previous_enter
      $previous_is_accept = ($null -eq $previous) -or (
        ($null -eq $previous.ScriptBlock) -and ($previous.Brief -eq 'AcceptLine')
      )
      if (__async_prompt_buffer_is_incomplete) {
        # A line of several rows keeps its worker until the command is accepted.
        __async_prompt_call_handler $previous $key $arg
        return
      }
      if ($previous_is_accept) {
        # End the worker before AcceptLine runs so no late result can paint over
        # the command's output.
        __async_prompt_end_worker_on_windows
        __async_prompt_call_handler $previous $key $arg
        if (__async_prompt_input_was_accepted) {
          __async_prompt_note_command_start
          $global:__async_prompt_new_prompt = $true
        }
        return
      }
      __async_prompt_call_handler $previous $key $arg
      if (__async_prompt_input_was_accepted) {
        __async_prompt_note_command_start
        $global:__async_prompt_new_prompt = $true
        __async_prompt_end_worker_on_windows
        return
      }
    }
    $global:__async_prompt_previous_enter = __async_prompt_key_handler 'Enter'
    try {
      Set-PSReadLineKeyHandler -Key Enter -ScriptBlock $enter_wrapper
      $global:__async_prompt_keys_installed = $true
    } catch {
    }
  }
}
