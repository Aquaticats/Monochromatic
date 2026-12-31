/**
 Games have local Pants targets only. A sparse checkout still lists their paths in Git's index and history.

 @module
 */

/**
 The repository category reserved for games, including their tools, assets and tests.
 */
const GAME_FOLDER = 'package/game/';

/**
 Negative pathspec for Git commands that write binary listings directly to disk.
 */
export const EXCLUDE_GAMES: string = `:(top,exclude)${GAME_FOLDER}`;

/**
 Glob for a program that walks the checkout by itself. GitHub's checkout holds no games, a person's does.
 */
export const GAME_FILES_GLOB: string = `${GAME_FOLDER}**`;

/**
 Whether a Git path belongs in a CI input set.

 @param path - repository-relative name from Git

 @returns false for the game category, true for siblings such as gamepad

 @example
 ```ts
 isCiPath('package/game/flight/BUILD'); // false
 ```
 */
export function isCiPath(path: string,): boolean {
  return !path.startsWith(GAME_FOLDER,);
}
