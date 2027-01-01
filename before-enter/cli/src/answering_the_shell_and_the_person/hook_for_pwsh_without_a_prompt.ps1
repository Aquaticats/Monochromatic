# What `before-enter init pwsh --without-a-prompt` prints.
# PowerShell reads its profile before the command it was started for (`pwsh -Command`), and a line there names this file.
# A script file and a terminal have no such command, and nothing happens there.
# The command can read the profile itself, so a shell that was checked keeps its own process number.
if ($global:__before_enter_checked -ne $PID -and $env:__before_enter_checked -ne "$PID") {
  & {
    try {
      # PowerShell keeps the command in no variable, so it is taken from the words that it was started with.
      $words = [Environment]::GetCommandLineArgs()
      $place = 0
      $isEncoded = $false
      for ($index = 1; $index -lt $words.Count; $index++) {
        $word = $words[$index]
        if ($word -match '^--?(c|co|com|comm|comma|comman|command|cwa|commandwithargs)$') {
          $place = $index + 1
          break
        }
        if ($word -match '^--?(e|ec|en|enc|enco|encod|encode|encoded|encodedc\w*)$') {
          $place = $index + 1
          $isEncoded = $true
          break
        }
        # The next word belongs to these options.
        if ($word -match '^--?(config|cus|ex|ep|in|if|o|set|w|encodeda|ea)') {
          $index++
          continue
        }
        # A script file, or `-File` in front of it.
        if ($word -notmatch '^--?' -or $word -match '^--?f') { return }
      }
      # A single dash means that the commands come in on standard input.
      if ($place -eq 0 -or $place -ge $words.Count -or $words[$place] -eq '-') { return }
      $takesOnlyOne = $isEncoded -or $words[$place - 1] -match '(cwa|commandwithargs)$'
      $last = if ($takesOnlyOne) { $place } else { $words.Count - 1 }
      $line = $words[$place..$last] -join ' '
      if ($isEncoded) { $line = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String($line)) }
      # A login can lose the folders a person added to PATH, so the usual places are tried as well.
      $program = @(
        (Get-Command before-enter -CommandType Application -TotalCount 1 -ErrorAction Ignore).Source
        "$HOME/.local/bin/before-enter"
        "$HOME/.cargo/bin/before-enter"
      ) | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } | Select-Object -First 1
      if (-not $program) { return }
      # The answer is a word and a count, that many lines of messages, and the line to use.
      # A failure gives no answer, and the command runs as it was given.
      $OutputEncoding = [Text.UTF8Encoding]::new($false)
      $answer = @($line | & $program check --shell=pwsh --nobody-to-ask --shell-process=$PID 2> $null)
      if ($LASTEXITCODE -ne 0 -or $answer[0] -notmatch '^(run|stop) (\d+)$') { return }
      $verdict = $Matches[1]
      $count = [int] $Matches[2]
      for ($index = 1; $index -le $count; $index++) { [Console]::Error.WriteLine($answer[$index]) }
      # `exit` in the profile does not end PowerShell.
      # 126 is what a shell gives for a command that was found and could not be run.
      if ($verdict -eq 'stop') { [Environment]::Exit(126) }
      $new = $answer[($count + 1)..($answer.Count - 1)] -join "`n"
      if ($new -eq ($line -replace "`r`n", "`n") -or -not (Get-Command Switch-Process -ErrorAction Ignore)) { return }
      # This same shell starts again with the changed line in place of the old one,
      # so its options count as before.
      if ($isEncoded) { $new = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($new)) }
      $behind = if ($takesOnlyOne -and $place + 1 -lt $words.Count) { $words[($place + 1)..($words.Count - 1)] } else { @() }
      $env:__before_enter_checked = "$PID"
      $again = @([Environment]::ProcessPath) + $words[1..($place - 1)] + @($new) + $behind
      Switch-Process -WithCommand $again
    } catch {
      # A mistake in here must not keep the command from running.
      $Error.Clear()
    }
  }
}
$global:__before_enter_checked = $PID
# Programs that this shell starts are other shells and get no such number.
if ($env:__before_enter_checked) { Remove-Item Env:__before_enter_checked }
