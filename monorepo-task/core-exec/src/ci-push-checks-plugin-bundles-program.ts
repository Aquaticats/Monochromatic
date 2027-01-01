/**
 What the plugin-bundle check runs: one program's answer, one request, and the runner that answers it.

 Injection is how the tests reach the check without Git or a task runner: a stand-in answers instead.

 @module
 */

//region What one program run is

/**
 What one program the check runs answered.
 */
export type PluginBundleProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
};

/**
 One program run the check asks for.
 */
export type PluginBundleProgramRequest = {
  /**
   The program's name, found on `PATH`.
   */
  readonly file: string;
  /**
   The arguments, with no shell between.
   */
  readonly args: readonly string[];
  /**
   The checkout root the program runs in.
   */
  readonly cwd: string;
};

/**
 Runs one program for the check.

 Injection is how the tests reach the check without Git or a task runner: a stand-in answers instead.
 */
export type PluginBundleProgramRunner = (request: PluginBundleProgramRequest,) => Promise<PluginBundleProgramAnswer>;

//endregion What one program run is
