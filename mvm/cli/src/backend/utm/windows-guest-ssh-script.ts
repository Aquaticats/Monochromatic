/**
 Quoting and encoding of PowerShell scripts for a Windows for Arm guest over SSH:
 one word is the whole line, several words are a command with literal arguments,
 and every script crosses cmd.exe as UTF-16LE base64.

 @module
 */

//region Constants

/**
 Prefix of the remote command that starts a PowerShell script encoded as
 UTF-16LE base64, safe through cmd.exe and sshd on the Windows guest.
 */
const POWERSHELL_REMOTE_PREFIX = 'powershell.exe -NoProfile -NonInteractive -EncodedCommand ';

//endregion Constants

//region Scripts

/**
 Quotes text as one PowerShell single-quoted literal.

 @param text - text to quote

 @returns the quoted literal

 @example
 ```ts
 windowsPowerShellQuoted("it's"); // "'it''s'"
 ```
 */
export function windowsPowerShellQuoted(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 Encodes one PowerShell script for `powershell -EncodedCommand`.

 @param script - script text

 @returns base64 of its UTF-16LE bytes

 @example
 ```ts
 windowsPowerShellEncoded('exit 7');
 ```
 */
export function windowsPowerShellEncoded(script: string,): string {
  return Buffer.from(
    script,
    'utf16le',
  )
    .toString('base64',);
}

/**
 Builds the PowerShell script from the caller's words. One word is the whole
 line the guest's PowerShell reads; several words are quoted as single-quoted
 literals and called by the call operator, so each reaches the command as the
 one word the caller gave, with quotes, spaces, dollar signs and umlauts kept.

 The script turns off PowerShell's output encoding mismatch, exits with the
 last native command's status when there was one, and turns an uncaught error
 into status 1 with its message on standard error.

 @param words - words the caller gave after `--`

 @returns PowerShell script text

 @throws Error when the caller gave no word

 @example
 ```ts
 windowsPowerShellScriptFromWords({ words: ['Write-Output', 'a b'] });
 ```
 */
export function windowsPowerShellScriptFromWords({
  words,
}: {
  readonly words: readonly string[];
},): string {
  /**
   First word, which is the whole line when the caller gave only one.
   */
  const [only, ...rest] = words;
  if (only === undefined) {
    throw new Error('mvm exec needs a command: give one word, the whole PowerShell line, as in `mvm exec <name> -- \'Write-Output hi\'`',);
  }
  /**
   Body PowerShell runs: the whole line when one word was given, otherwise the
   words as a command with literal arguments.
   */
  const body = (rest.length === 0)
    ? only
    : `& ${
      [
        only,
        ...rest,
      ].map(function quoted(word,) {
        return windowsPowerShellQuoted(word,);
      },)
        .join(' ',)
    }`;
  return `$OutputEncoding = [System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$ProgressPreference = 'SilentlyContinue'
$ErrorActionPreference = 'Stop'
try {
${body}
if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }
} catch {
[Console]::Error.WriteLine($_.Exception.Message)
exit 1
}`;
}

/**
 Builds the remote command line an ssh call gives the Windows guest's SSH
 server for one PowerShell script.

 @param script - PowerShell script text

 @returns remote command line

 @example
 ```ts
 windowsPowerShellRemoteCommand('Write-Output hi');
 ```
 */
export function windowsPowerShellRemoteCommand(script: string,): string {
  return `${POWERSHELL_REMOTE_PREFIX}${windowsPowerShellEncoded(script,)}`;
}

//endregion Scripts
