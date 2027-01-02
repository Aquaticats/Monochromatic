//! What:
//!     Handing what the setup exported to the command.
//! Why:
//!     Setup and command are two shells,
//!     so the setup writes its exported values to a file and the command reads it first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // setup-exports-reach-the-command.ts
//! ```

/// What:
///     The names a preparation exports,
///     each once,
///     in the order they first appear.
/// Why:
///     The setup records exactly these values for the command shell,
///     and a name another shell exported inside the preparation is left out there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exportedNamesOf(preparation: readonly string[]): readonly string[] {
///   const names = new Set<string>();
///   for (const line of preparation) {
///     const words = line.trimStart();
///     const equals = words.indexOf('=');
///     if (words.startsWith('export ') && equals !== -1) names.add(words.slice('export '.length, equals));
///   }
///   return [...names];
/// }
/// ```
pub(crate) fn exported_names_of(preparation: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in preparation {
        let words: &str = line.trim_start();
        // Both must hold for the line to name an exported value:
        // it starts with `export ` and the rest holds an `=`.
        if let Some(rest) = words.strip_prefix("export ")
            && let Some(equals) = rest.find('=')
        {
            let name: &str = &rest[..equals];
            let mut already_named = false;
            for seen in &names {
                if seen.as_str() == name {
                    already_named = true;
                }
            }
            if !already_named {
                names.push(String::from(name));
            }
        }
    }
    return names;
}

/// What:
///     Path of the file the values stand in,
///     beside the run's own Git configuration.
/// Why:
///     The setup writes the file there and the command reads it from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exportedValuesPathOf(gitConfigPath: string): string {
///   return `${gitConfigPath}.exported-values.sh`;
/// }
/// ```
pub(crate) fn exported_values_path_of(git_config_path: &str) -> String {
    return format!("{git_config_path}.exported-values.sh");
}

/// What:
///     Shell lines that write the exported values to a file another shell can read.
/// Why:
///     Each value is quoted so it is read back as it was,
///     and a name the setup shell itself never set is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordExportedValuesLinesOf({ names, path }) {
///   return [
///     `: > ${path}`,
///     ...names.map((name) => `if [ -n "\${${name}+set}" ]; then printf "export ${name}='%s'\\n" "$${name}" ... >> ${path}; fi`),
///   ];
/// }
/// ```
pub(crate) fn record_exported_values_lines_of(
    names: &[String],
    path: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!(": > {path}")];
    for name in names {
        lines.push(format!(
            "if [ -n \"${{{name}+set}}\" ]; then printf \"export {}='%s'\\n\" \"$(printf '%s' \"${}\" | sed \"s/'/'\\\\\\\\''/g\")\" >> {}; fi",
            name, name, path
        ));
    }
    return lines;
}

/// What:
///     Shell line that takes the recorded values over,
///     before the command.
/// Why:
///     The command shell starts empty,
///     so it reads the file the setup wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExportedValuesLineOf(path: string): string {
///   return `if [ -r ${path} ]; then . ${path}; fi`;
/// }
/// ```
pub(crate) fn read_exported_values_line_of(path: &str) -> String {
    return format!("if [ -r {path} ]; then . {path}; fi");
}
