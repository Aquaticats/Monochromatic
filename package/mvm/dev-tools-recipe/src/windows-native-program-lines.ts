/**
 The PowerShell helper that runs one native program on a Windows host or guest
 so its standard error becomes plain text and success is judged by its exit
 code alone, while a cmdlet error still ends the script.

 @module
 */

//region Lines

/**
 PowerShell function lines defining `Invoke-MvmNative`.

 @returns PowerShell lines

 @example
 ```ts
 const lines = windowsNativeProgramFunctionLines();
 ```
 */
export function windowsNativeProgramFunctionLines(): readonly string[] {
  return [
    'function Invoke-MvmNative {',
    '  param([string]$Name, [string]$FilePath, [string[]]$Arguments)',
    '  $mvmOldPreference = $ErrorActionPreference',
    '  $ErrorActionPreference = \'Continue\'',
    '  $global:LASTEXITCODE = 0',
    '  & $FilePath @Arguments 2>&1 | ForEach-Object { Write-Output ([string]$_) }',
    '  $mvmCode = $LASTEXITCODE',
    '  $ErrorActionPreference = $mvmOldPreference',
    '  if (($null -eq $mvmCode) -or ($mvmCode -ne 0)) { throw ("mvm dev tools: step " + $Name + " failed with exit code " + $mvmCode) }',
    '}',
  ];
}

//endregion Lines
