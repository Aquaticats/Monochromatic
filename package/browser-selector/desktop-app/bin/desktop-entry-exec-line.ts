/**
 Builds the value of the desktop entry's Exec key for the installed client.

 An ordinary install path names the client directly as `Exec=<path> %u`; any path that the
 desktop entry rules could misread stays behind `/bin/sh -c 'exec "$@"'`.

 @module
 */

/**
 Characters an ordinary absolute client path may contain.

 Sources for this allow-list:
 - Desktop Entry Specification, "The Exec key": the executable path may not contain `=`; arguments
   holding space, tab, newline, `"`, `'`, `\`, `>`, `<`, `~`, `|`, `&`, `;`, `$`, `*`, `?`, `#`,
   `(`, `)`, or a backtick must be quoted; `%` starts a field code, literal ones are written `%%`,
   and field codes must not be inside a quoted argument.
 - GIO gdesktopappinfo.c (2.90.2): `g_desktop_app_info_load_from_keyfile` parses the Exec line with
   `g_shell_parse_argv` and looks the first token up before expanding field codes;
   `expand_application_parameters` and `append_quoted_value` expand field codes and quote each
   replacement with `g_shell_quote` at the quoting state of the line.
 - KIO desktopexecparser.cpp (master): `DesktopExecParser::executablePath` and
   `DesktopExecParser::resultingArguments` call
   `KShell::splitArgs(exec, KShell::AbortOnMeta | TildeExpand)`, return `FoundMeta` or
   `BadQuoting` for a path holding a shell metacharacter, and start that line through `/bin/sh -c`;
   otherwise the split words start directly.
 - KCoreAddons kshell_unix.cpp (master), `isMeta` and `splitArgs`: meta characters are `"`, `#`,
   `$`, `&`, `'`, `(`, `)`, `*`, `;`, `<`, `>`, `?`, `[`, `\`, `]`, a backtick, `{`, `|`, and `}`;
   an unquoted first word that looks like a variable assignment also aborts.
 */
const ORDINARY_PATH_CHARACTERS = new Set(
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/._-+@,:',
);

/**
 Whether the desktop entry can name this client path directly without quoting or escaping.

 @param clientPath - the installed client program's full path

 @returns whether the path may stand as the first Exec word unquoted
 */
function isOrdinaryClientPath(clientPath: string,): boolean {
  if (!clientPath.startsWith('/',) || (clientPath === '/'))
    return false;
  for (const character of clientPath) {
    if (!ORDINARY_PATH_CHARACTERS.has(character,))
      return false;
  }
  return true;
}

/**
 Quotes one argument for the Exec key's shell form.

 The desktop file first unescapes the value, then parses the quoted word, and only then expands
 field codes. A backslash therefore needs four of itself and `$`, `"`, and a backtick need two
 before the shell's own escape; `%` is doubled.

 @param value - one argument to quote

 @returns the argument as a quoted desktop entry word
 */
function desktopArgument(value: string,): string {
  const escaped = value
    .replaceAll(
      '\\',
      '\\\\\\\\',
    )
    .replaceAll(
      String.fromCharCode(96,),
      `\\\\${String.fromCharCode(96,)}`,
    )
    .replaceAll(
      '$',
      '\\\\$',
    )
    .replaceAll(
      '"',
      '\\\\"',
    )
    .replaceAll(
      '%',
      '%%',
    )
    .replaceAll(
      '\n',
      '\\n',
    )
    .replaceAll(
      '\r',
      '\\r',
    )
    .replaceAll(
      '\t',
      '\\t',
    );
  return `"${escaped}"`;
}

/**
 Returns the full value for the desktop entry's `Exec=` line, including the ` %u` field code.

 @param clientPath - the installed client program's full path

 @returns the Exec value, either direct for an ordinary path or through the shell form
 */
export function execValueForClientAt(clientPath: string,): string {
  if (isOrdinaryClientPath(clientPath,)) {
    return `${clientPath} %u`;
  }
  const quotedScript = desktopArgument('exec "$@"',);
  const quotedClient = desktopArgument(clientPath,);
  return `/bin/sh -c ${quotedScript} browser-selector ${quotedClient} %u`;
}
