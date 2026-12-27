# What `before-enter init pwsh` prints.
# Enter calls a handler that asks before-enter about the line, then does what Enter did before.
# A line that a rule holds is asked about on the terminal and stays in the editor when the person
# drops or edits it.
# Only PowerShell 7 or newer is supported; older versions leave the shell as it was.

if ($PSVersionTable.PSVersion.Major -lt 7) {
  return
}

# A shell without a person has no line editor to put the key handler in.
# Returning leaves the shell and anything that sourced this script as it was.
if ([Console]::IsInputRedirected -or [Console]::IsOutputRedirected) {
  return
}

# Set once the person was told that the program is missing.
if ($null -eq $global:__before_enter_missing) {
  $global:__before_enter_missing = $false
}

# Names this shell,
# so each mistake in a rule file is told to it once.
# `$PID` is its process number.
if ([string]::IsNullOrEmpty($global:__before_enter_session)) {
  $global:__before_enter_session = "$PID-$((Get-Random -Minimum 0 -Maximum 2147483647))"
}

# Reads the handler currently bound to one key from PSReadLine's dispatch table.
# The public key handler list hides the script block a previous hook installed.
function __before_enter_current_handler([string]$key_name) {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static_flags).GetValue($null)
    if ($null -eq $singleton) {
      return $null
    }
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $table = $type.GetField('_dispatchTable', $instance_flags).GetValue($singleton)
    foreach ($entry in $table.GetEnumerator()) {
      if ($entry.Key.ToString() -ne $key_name) {
        continue
      }
      $handler = $entry.Value
      $handler_type = $handler.GetType()
      $public_instance = [System.Reflection.BindingFlags]::Public -bor [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
      return [pscustomobject]@{
        ScriptBlock = $handler_type.GetField('ScriptBlock', $public_instance).GetValue($handler)
        Action = $handler_type.GetField('Action', $public_instance).GetValue($handler)
        Brief = [string]$handler_type.GetField('BriefDescription', $public_instance).GetValue($handler)
      }
    }
  } catch {
  }
  return $null
}

# Calls the key handler that was bound before this hook.
function __before_enter_call_handler($handler, $key, $arg) {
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
    return
  }
  [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
}

# Reads the text currently typed on PSReadLine's line.
function __before_enter_buffer_text {
  $text = ''
  $cursor = 0
  try {
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$text, [ref]$cursor)
  } catch {
    return ''
  }
  return [string]$text
}

# Says whether the typed buffer is whole enough for PowerShell to run it.
# A continuation or a syntax error goes to the earlier handler unchanged.
function __before_enter_buffer_is_complete {
  try {
    $ast = $null
    $tokens = $null
    $parse_errors = $null
    $cursor = 0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$ast, [ref]$tokens, [ref]$parse_errors, [ref]$cursor)
    if ($null -eq $parse_errors) {
      return $true
    }
    return $parse_errors.Count -eq 0
  } catch {
    return $false
  }
}

# Says whether PowerShell asks for more lines before it can run the buffer.
function __before_enter_buffer_is_incomplete {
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

# Puts a new text at the prompt, keeping the editor's own undo and drawing.
function __before_enter_replace_buffer([string]$new_text) {
  $current = ''
  $cursor = 0
  [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$current, [ref]$cursor)
  if ($current.Length -gt 0) {
    [Microsoft.PowerShell.PSConsoleReadLine]::Delete(0, $current.Length)
  }
  if ($new_text.Length -gt 0) {
    [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition(0)
    [Microsoft.PowerShell.PSConsoleReadLine]::Insert($new_text)
  }
  [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($new_text.Length)
}

# Takes the keys PSReadLine had queued behind the line, so they cannot answer a question.
# They are put back when the line runs without a question.
function __before_enter_take_queued_keys {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static_flags).GetValue($null)
    if ($null -eq $singleton) {
      return $null
    }
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $queue = $type.GetField('_queuedKeys', $instance_flags).GetValue($singleton)
    if ($null -eq $queue) {
      return $null
    }
    $items = [System.Collections.ArrayList]::new()
    while ($queue.Count -gt 0) {
      $null = $items.Add($queue.Dequeue())
    }
    return $items
  } catch {
    return $null
  }
}

# Puts keys that PSReadLine had queued back in their order.
function __before_enter_restore_queued_keys($items) {
  if ($null -eq $items -or $items.Count -eq 0) {
    return
  }
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static_flags).GetValue($null)
    if ($null -eq $singleton) {
      return
    }
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $queue = $type.GetField('_queuedKeys', $instance_flags).GetValue($singleton)
    foreach ($item in $items) {
      $queue.Enqueue($item)
    }
  } catch {
  }
}

# Runs the checker once, with the typed text on its standard input and the exact answer read back.
# A failure to start returns $null, so the line runs as typed.
function __before_enter_run_checker([string]$line, [int]$cursor, [bool]$early_keys) {
  $information = Get-Command -Name before-enter -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($null -eq $information) {
    return $null
  }
  $arguments = @('check', '--shell=pwsh', '--hook=HOOK_MARK', "--session=$($global:__before_enter_session)", '--ask')
  if ($cursor -lt $line.Length) {
    $arguments += "--cursor=$cursor"
  }
  if ($early_keys) {
    $arguments += '--early-keys'
  }
  $start = [System.Diagnostics.ProcessStartInfo]::new()
  $start.FileName = $information.Source
  $start.UseShellExecute = $false
  $start.RedirectStandardInput = $true
  $start.RedirectStandardOutput = $true
  $start.RedirectStandardError = $true
  foreach ($argument in $arguments) {
    $start.ArgumentList.Add([string]$argument)
  }
  $process = [System.Diagnostics.Process]::new()
  $process.StartInfo = $start
  try {
    $null = $process.Start()
  } catch {
    return $null
  }
  $out_task = $process.StandardOutput.ReadToEndAsync()
  $err_task = $process.StandardError.ReadToEndAsync()
  $encoding = [System.Text.UTF8Encoding]::new($false)
  $bytes = $encoding.GetBytes($line + "`n")
  try {
    $stream = $process.StandardInput.BaseStream
    $stream.Write($bytes, 0, $bytes.Length)
    $stream.Flush()
    $stream.Close()
  } catch {
  }
  $process.WaitForExit()
  $out_text = $out_task.Result
  $err_text = $err_task.Result
  $code = $process.ExitCode
  $process.Dispose()
  return [pscustomobject]@{ Code = $code; Out = [string]$out_text; Err = [string]$err_text }
}

# Reads PSReadLine's row where the typed text starts.
# The reflection sees the private field because PSReadLine hides where its prompt stands.
function __before_enter_typed_start_row {
  try {
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static_flags).GetValue($null)
    if ($null -eq $singleton) {
      return $null
    }
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    return [int]$type.GetField('_initialY', $instance_flags).GetValue($singleton)
  } catch {
    return $null
  }
}

# Tells PSReadLine the row its typed text stood on after a question may have scrolled the screen.
# The question draws below the cursor on the terminal and restores it, but PSReadLine still remembers the old row.
function __before_enter_remember_prompt_after_question([int]$rows_above_cursor) {
  try {
    $actual_start = [Console]::CursorTop - $rows_above_cursor
    if ($actual_start -lt 0) {
      return
    }
    $type = [Microsoft.PowerShell.PSConsoleReadLine]
    $static_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
    $singleton = $type.GetField('_singleton', $static_flags).GetValue($null)
    if ($null -eq $singleton) {
      return
    }
    $instance_flags = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $initial_y_field = $type.GetField('_initialY', $instance_flags)
    $old_initial_y = [int]$initial_y_field.GetValue($singleton)
    $shift = $old_initial_y - $actual_start
    if ($shift -eq 0) {
      return
    }
    $initial_y_field.SetValue($singleton, $actual_start)
    $previous = $type.GetField('_previousRender', $instance_flags).GetValue($singleton)
    if ($null -ne $previous) {
      $previous.initialY = [int]$previous.initialY - $shift
      $previous.cursorTop = [int]$previous.cursorTop - $shift
      $previous.bufferWidth = [Console]::BufferWidth
      $previous.bufferHeight = [Console]::BufferHeight
    }
  } catch {
  }
}

# Moves behind the typed text, writes the lines below it, and draws the prompt and typed text anew under them.
# PSReadLine still believes its line starts where it did, so without the redraw it draws over what was written.
function __before_enter_write_below_line([string]$text, [string[]]$lines, [string]$error_text) {
  try {
    [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($text.Length)
  } catch {
  }
  $output = [Console]::Error
  $output.Write("`n")
  if ($error_text.Length -gt 0) {
    $output.Write($error_text)
    if (-not $error_text.EndsWith("`n")) {
      $output.Write("`n")
    }
  }
  foreach ($line in $lines) {
    $output.WriteLine([string]$line)
  }
  $output.Flush()
  # A prompt function can read this, to tell the same line drawn once more from a new line to type.
  $global:__before_enter_redrawing_prompt = $true
  try {
    [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt($null, [Console]::CursorTop)
  } catch {
  } finally {
    $global:__before_enter_redrawing_prompt = $false
  }
}

# Handles Enter: checks the whole typed line before PowerShell runs it.
function __before_enter_on_enter {
  param($key, $arg)
  $previous = $global:__before_enter_previous_enter
  try {
    if (-not (__before_enter_buffer_is_complete)) {
      if (__before_enter_buffer_is_incomplete) {
        [Microsoft.PowerShell.PSConsoleReadLine]::AddLine($key, $arg)
        return
      }
      __before_enter_call_handler $previous $key $arg
      return
    }
    $text = __before_enter_buffer_text
    if ([string]::IsNullOrWhiteSpace($text)) {
      __before_enter_call_handler $previous $key $arg
      return
    }
    $information = Get-Command -Name before-enter -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($null -eq $information) {
      if (-not $global:__before_enter_missing) {
        __before_enter_write_below_line $text @('before-enter: command not found; commands run without checks') ''
        $global:__before_enter_missing = $true
      }
      __before_enter_call_handler $previous $key $arg
      return
    }
    $cursor = 0
    $ignored = ''
    try {
      [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$ignored, [ref]$cursor)
    } catch {
      $cursor = 0
    }
    $typed_start_row = __before_enter_typed_start_row
    $rows_above_cursor = $null
    if ($null -ne $typed_start_row) {
      $rows_above_cursor = [Console]::CursorTop - [int]$typed_start_row
      if ($rows_above_cursor -lt 0) {
        $rows_above_cursor = 0
      }
    }
    $queued_keys = __before_enter_take_queued_keys
    $early_keys = ($null -ne $queued_keys -and $queued_keys.Count -gt 0)
    $saved_control_c = $true
    try {
      $saved_control_c = [Console]::TreatControlCAsInput
      [Console]::TreatControlCAsInput = $false
      $reply = __before_enter_run_checker $text $cursor $early_keys
    } finally {
      try {
        [Console]::TreatControlCAsInput = $saved_control_c
      } catch {
      }
    }
    if ($null -eq $reply) {
      __before_enter_restore_queued_keys $queued_keys
      __before_enter_call_handler $previous $key $arg
      return
    }
    $error_text = [string]$reply.Err
    # Ctrl+C while the check runs drops the line, as Ctrl+C at the prompt does.
    if ($reply.Code -eq 130 -and $reply.Out.Length -eq 0) {
      if ($error_text.Length -gt 0) {
        __before_enter_write_below_line $text @() $error_text
      }
      __before_enter_replace_buffer ''
      return
    }
    if ($reply.Out.Length -eq 0) {
      if ($error_text.Length -gt 0) {
        __before_enter_write_below_line $text @() $error_text
      }
      __before_enter_restore_queued_keys $queued_keys
      __before_enter_call_handler $previous $key $arg
      return
    }
    $raw = $reply.Out
    if ($raw.EndsWith("`n")) {
      $raw = $raw.Substring(0, $raw.Length - 1)
    }
    $lines = @($raw.Split([char]10))
    $asked = $false
    if ($lines.Count -gt 0 -and $lines[0] -eq 'ask') {
      $asked = $true
      if ($lines.Count -gt 1) {
        $lines = @($lines[1..($lines.Count - 1)])
      } else {
        $lines = @()
      }
      if ($null -ne $rows_above_cursor) {
        __before_enter_remember_prompt_after_question ([int]$rows_above_cursor)
      }
    }
    $whole = $false
    $word = ''
    $message_count = 0
    if ($lines.Count -ge 2 -and $lines[0] -match '^(run|edit|drop) ([0-9]{1,4})$') {
      $word = $Matches[1]
      $message_count = [int]$Matches[2]
      if ($lines.Count -ge (1 + $message_count + 1)) {
        $whole = $true
      }
    }
    if (-not $asked) {
      __before_enter_restore_queued_keys $queued_keys
    }
    if (-not $whole) {
      if ($error_text.Length -gt 0) {
        __before_enter_write_below_line $text @() $error_text
      }
      # Without a whole answer the line runs as typed,
      # except that nobody has agreed when the program had already asked or Ctrl+C ended it.
      if ($asked -or $reply.Code -eq 130) {
        return
      }
      __before_enter_call_handler $previous $key $arg
      return
    }
    $messages_to_show = @()
    $message_index = 1
    while ($message_index -le $message_count) {
      $messages_to_show += [string]$lines[$message_index]
      $message_index += 1
    }
    if ($error_text.Length -gt 0 -or $messages_to_show.Count -gt 0) {
      __before_enter_write_below_line $text $messages_to_show $error_text
    }
    $first_text_line = 1 + $message_count
    $new_text = ''
    if ($lines.Count -gt $first_text_line) {
      $new_text = (@($lines[$first_text_line..($lines.Count - 1)]) -join [string][char]10)
    }
    # -cne and not -ne: a rule may change nothing but upper and lower case.
    if ($new_text -cne $text) {
      __before_enter_replace_buffer $new_text
    }
    if ($word -eq 'run') {
      __before_enter_call_handler $previous $key $arg
      return
    }
    if ($word -eq 'edit') {
      [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($new_text.Length)
      return
    }
    __before_enter_replace_buffer ''
  } catch {
    try {
      __before_enter_call_handler $previous $key $arg
    } catch {
    }
  }
}

# Puts the check in front of Enter when PSReadLine is there.
try {
  if (-not (Get-Module -Name PSReadLine)) {
    Import-Module PSReadLine -ErrorAction SilentlyContinue
  }
  if ($null -ne (Get-Command -Name Set-PSReadLineKeyHandler -ErrorAction SilentlyContinue) -and -not $global:__before_enter_keys_installed) {
    $global:__before_enter_previous_enter = __before_enter_current_handler 'Enter'
    Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
      param($key, $arg)
      __before_enter_on_enter $key $arg
    }
    $global:__before_enter_keys_installed = $true
  }
} catch {
}
