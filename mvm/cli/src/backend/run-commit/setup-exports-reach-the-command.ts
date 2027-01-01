/**
 Handing what the setup exported to the command.

 Setup and command are two shells, so that a template can be saved between them.
 What the preparation exports (where the Android SDK stands, which folder Cargo
 builds in, the search path that finds the right programs first) would end with
 the first of them. The setup writes those values to a file as its last step,
 and the command reads it before it does anything else.

 @module
 */

//region Names

/**
 How a line of the preparation begins that exports a value.
 */
const EXPORT_WORD = 'export ';

/**
 The names a preparation exports, each once, in the order they first appear.

 A name another shell exports inside the preparation is found too; it is not set
 in the setup's own shell, and the recording leaves it out there.

 @param preparation - setup shell lines after the checkout

 @returns the names

 @example
 ```ts
 exportedNamesOf(['export JAVA_HOME="$java_home"', 'jar --version']); // ['JAVA_HOME']
 ```
 */
export function exportedNamesOf(preparation: readonly string[],): readonly string[] {
  /**
   Names found, a set so that each is recorded once.
   */
  const names = new Set<string>();
  for (const line of preparation) {
    /**
     The line without the indentation of a condition around it.
     */
    const words = line.trimStart();
    /**
     Where the value begins, or -1 for a line that assigns nothing.
     */
    const equals = words.indexOf('=',);
    if (words.startsWith(EXPORT_WORD,) && (equals !== (-1))) {
      names.add(words.slice(
        EXPORT_WORD.length,
        equals,
      ),);
    }
  }
  return [...names,];
}

//endregion Names

//region Lines

/**
 Path of the file the values stand in, beside the run's own Git configuration.

 @param gitConfigPath - path of this run's global Git configuration file

 @returns the path

 @example
 ```ts
 exportedValuesPathOf('/root/run/gitconfig'); // '/root/run/gitconfig.exported-values.sh'
 ```
 */
export function exportedValuesPathOf(gitConfigPath: string,): string {
  return `${gitConfigPath}.exported-values.sh`;
}

/**
 Shell lines that write the exported values to a file another shell can read,
 each value quoted so that it is read back as it was.

 @param names - names to record

 @param path - quoted path of the file

 @returns the shell lines, in order

 @example
 ```ts
 recordExportedValuesLinesOf({ names: ['JAVA_HOME'], path: "'/root/values.sh'" });
 ```
 */
export function recordExportedValuesLinesOf({
  names,
  path,
}: {
  readonly names: readonly string[];
  readonly path: string;
},): readonly string[] {
  return [
    `: > ${path}`,
    ...names.map(function recordOf(name,) {
      return `if [ -n "\${${name}+set}" ]; then printf "export ${name}='%s'\\n" "$(printf '%s' "$${name}" | sed "s/'/'\\\\\\\\''/g")" >> ${path}; fi`;
    },),
  ];
}

/**
 Shell line that takes the recorded values over, before the command.

 @param path - quoted absolute path of the file

 @returns the shell line

 @example
 ```ts
 readExportedValuesLineOf("'/root/values.sh'");
 ```
 */
export function readExportedValuesLineOf(path: string,): string {
  return `if [ -r ${path} ]; then . ${path}; fi`;
}

//endregion Lines
