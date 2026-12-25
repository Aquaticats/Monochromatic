// Builds the value of the desktop entry's Exec key for the installed client.
// What: the shell form receives the client path and the incoming target as individual arguments.
// Why: the install task writes the same escaping for the client so a path with any character runs.

/**
 Quotes one argument for the Exec key's shell form.
 The desktop file first unescapes the value and the shell then parses the quoted word,
 so a backslash needs four of itself and `$`, `"`, and `` ` `` need two before the shell's escape.
 `%` is doubled because field codes are expanded after quoting is undone.
 */
function desktopArgument(value: string): string {
  const escaped = value
    .replaceAll('\\', '\\\\\\\\')
    .replaceAll(String.fromCharCode(96), '\\\\' + String.fromCharCode(96))
    .replaceAll('$', '\\\\$')
    .replaceAll('"', '\\\\"')
    .replaceAll('%', '%%')
    .replaceAll('\n', '\\n')
    .replaceAll('\r', '\\r')
    .replaceAll('\t', '\\t');
  return '"' + escaped + '"';
}

/**
 Returns the full value for the desktop entry's `Exec=` line, including the ` %u` field code.
 */
export function execValueForClientAt(clientPath: string): string {
  return '/bin/sh -c ' + desktopArgument('exec "$@"') + ' browser-selector ' + desktopArgument(clientPath) + ' %u';
}
