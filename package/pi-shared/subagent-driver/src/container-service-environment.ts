/**
 The environment variables one container hand-over service is given and the words that pass them to `systemd-run`.

 Why only these: a service inherits the manager's environment, and handing it more of the run's would widen what a container reads
 beyond what a container started for this session reads. These four say where the run's home, its search path, its temporary folder
 and its runtime folder are, which is what `podman` needs to find the same storage and the same sockets.

 @module
 */

/**
 The names of the run's own variables a service is given.
 */
export const VARIABLES_A_SERVICE_GETS: readonly string[] = [
  'HOME',
  'PATH',
  'TMPDIR',
  'XDG_RUNTIME_DIR',
];

/**
 The `--setenv=` words that give a service the variables the run's own environment holds.

 @param environment - the variables, by name

 @returns one word per variable that is set, in the order they are named

 @example
 ```ts
 const words = setenvWordsOf({ environment: { HOME: '/home/a', }, });
 ```
 */
export function setenvWordsOf({ environment }: { readonly environment: Readonly<NodeJS.ProcessEnv> },): readonly string[] {
  /**
   One word per variable that is set.
   */
  const words: string[] = [];
  for (const name of VARIABLES_A_SERVICE_GETS) {
    /**
     What that variable holds, when it is set.
     */
    const value = environment[name];
    if (value !== undefined) {
      words.push(`--setenv=${name}=${value}`,);
    }
  }
  return words;
}

/**
 Turns the environment this program was given into the string map a child process is started with, leaving out unset variables.

 @param environment - the environment this program was given

 @returns every variable that holds text, by name

 @example
 ```ts
 const environment = stringsOfEnvironment({ environment: process.env });
 ```
 */
export function stringsOfEnvironment({ environment, }: { readonly environment: Readonly<NodeJS.ProcessEnv> },): Record<string, string> {
  /**
   Each variable that is set.
   */
  const strings: Record<string, string> = {};
  for (const [
    name,
    value,
  ] of Object.entries(environment,)) {
    if (value !== undefined) {
      strings[name] = value;
    }
  }
  return strings;
}
