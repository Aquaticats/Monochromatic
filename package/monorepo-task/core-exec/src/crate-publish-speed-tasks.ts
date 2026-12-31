/**
 The speed tasks of one crate, read from its `BUILD` file.

 @module
 */

/**
 One speed task of a crate and how its output is judged.
 */
export type SpeedTask = {
  /**
   The Pants task reference, as `//package/a/cli:test.speed`.
   */
  readonly task: string;
  /**
   Whether the task runs nextest and must print a nextest summary that ran a test.
   */
  readonly nextest: boolean;
};

/**
 Reads a crate's speed tasks from its `BUILD` file.

 @param folder - the crate's package folder

 @param buildText - the text of its `BUILD` file

 @returns each speed task, in the order the file declares it

 @example
 ```ts
 speedTasksIn({ folder: 'package/a/cli', buildText: '' }); // []
 ```
 */
export function speedTasksIn(_input: {
  readonly folder: string;
  readonly buildText: string;
}): readonly SpeedTask[] {
  return [];
}

/**
 Reads a crate's speed tasks from its `BUILD` file in the checkout.

 @param folder - the crate's package folder

 @param cwd - the checkout root

 @returns each speed task, in the order the file declares it, none when the crate has no `BUILD` file

 @example
 ```ts
 await speedTasksOf({ folder: 'package/a/cli', cwd: process.cwd() }); // []
 ```
 */
export function speedTasksOf(_input: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<readonly SpeedTask[]> {
  return Promise.resolve([],);
}
