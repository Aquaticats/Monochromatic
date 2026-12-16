// Reading the installed configuration, the machine's account entry and the hook's target paths.

import {
  BUILD_DIR_NAME,
  HEADERS_MAKEFILE,
  MODULES_DIR,
  RECIPE_PKGBUILD,
} from './limit.ts';

/**
 A problem this program can state to a person in plain words, carrying the technical detail for its log.
 */
export class RebuildError extends Error {
  /**
   The sentence a person reads in pacman's output, without implementation terms.
   */
  readonly plain: string;

  /**
   Builds one failure with its plain sentence and its technical message.

   @param message - technical detail for the log

   @param plain - the sentence shown to a person
   */
  constructor({
    message,
    plain,
  }: Readonly<{
    message: string;
    plain: string;
  }>,) {
    super(message,);
    this.name = 'RebuildError';
    this.plain = plain;
  }
}

/**
 What the installed configuration file names.
 */
export type InstalledConfig = Readonly<{
  recipeDir: string;
  buildUser: string;
}>;

/**
 What the machine's account file says about one ordinary user.
 */
export type Account = Readonly<{
  uid: number;
  gid: number;
  home: string;
}>;

/**
 Reads the key=value configuration file the install step fills in.

 @param text - the file's contents

 @returns the recipe folder and the user that owns it

 @throws when either key is absent or empty

 @example
 ```ts
 parseConfig({ text: 'recipe_dir=/a\nbuild_user=b\n', },);
 ```
 */
export function parseConfig({
  text,
}: Readonly<{
  text: string;
}>): InstalledConfig {
  /**
   The values named by the file's uncommented key=value lines.
   */
  const values = new Map<string, string>();
  for (const rawLine of text.split('\n',)) {
    /**
     The line with surrounding whitespace removed.
     */
    const line = rawLine.trim();
    if ((line === '') || line.startsWith('#',)) continue;
    /**
     Where the key ends and its value begins.
     */
    const equals = line.indexOf('=',);
    if (equals === (-1)) continue;
    /**
     The key the line names.
     */
    const key = line.slice(
      0,
      equals,
    )
      .trim();
    /**
     The value the line gives its key.
     */
    const value = line.slice(equals + 1,)
      .trim();
    values.set(
      key,
      value,
    );
  }
  /**
   The recipe folder named by the file.
   */
  const recipeDir = values.get('recipe_dir',) ?? '';
  /**
   The build user named by the file.
   */
  const buildUser = values.get('build_user',) ?? '';
  if ((recipeDir === '') || (buildUser === '')) {
    throw new RebuildError({
      message: 'the configuration file does not hold both recipe_dir and build_user',
      plain: 'The configuration file does not name both the recipe folder and the user that owns it, so nothing was built.',
    },);
  }
  return {
    recipeDir,
    buildUser,
  };
}

/**
 Reads one account from the machine's passwd file.

 @param text - the passwd file's contents

 @param userName - the account to find

 @returns its uid, gid and home folder

 @throws when no line names the account or its fields are not numbers

 @example
 ```ts
 parseAccount({ text: 'root:x:0:0::/root:/bin/sh\n', userName: 'root', },);
 ```
 */
export function parseAccount({
  text,
  userName,
}: Readonly<{
  text: string;
  userName: string;
}>): Account {
  for (const line of text.split('\n',)) {
    /**
     The passwd line's colon-separated fields.
     */
    const fields = line.split(':',);
    /**
     The fields this account line names, with the ones this program does not read marked.
     */
    const [name, _password, uidText, gidText, _gecos, home,] = fields;
    if (name !== userName) continue;
    if ((uidText === undefined) || (gidText === undefined)
      || (home === undefined)) continue;
    /**
     The account's numeric user id.
     */
    const uid = Number(uidText,);
    /**
     The account's numeric group id.
     */
    const gid = Number(gidText,);
    if ((!Number.isInteger(uid,)) || (!Number.isInteger(gid,))) continue;
    return {
      uid,
      gid,
      home,
    };
  }
  throw new RebuildError({
    message: `the passwd file names no account ${userName}`,
    plain: `The configuration names the user ${userName}, and this machine has no such account, so nothing was built.`,
  },);
}

/**
 Whether a string is a kernel release safe to place in a path.

 @param release - the candidate release

 @returns whether it starts with a letter or digit and holds only release characters

 @example
 ```ts
 isValidRelease({ release: '7.3.9-1-cachyos', },);
 ```
 */
export function isValidRelease({
  release,
}: Readonly<{
  release: string;
}>): boolean {
  if (release.length === 0) return false;
  for (const [index, character,] of release.split('',)
    .entries()) {
    /**
     Whether the character is an ASCII decimal digit.
     */
    const isDigit = (character >= '0') && (character <= '9');
    /**
     Whether the character is an ASCII letter.
     */
    const isLetter = ((character >= 'a') && (character <= 'z')) || ((character >= 'A') && (character <= 'Z'));
    /**
     Whether the character may appear after the first.
     */
    const isMark = (character === '.') || (character === '_')
      || (character === '+')
      || (character === '-');
    if ((index === 0) && (!isDigit)
      && (!isLetter)) return false;
    if ((!isDigit) && (!isLetter)
      && (!isMark)) return false;
  }
  return true;
}

/**
 Reads the release names out of the target paths pacman handed the hook on standard input.

 @param text - the hook's standard input, one path to a line

 @returns every distinct release named, in first-seen order

 @throws when one non-empty line is not a default kernel headers Makefile, or a release is unsafe

 @example
 ```ts
 parseTargetReleases({ text: 'usr/lib/modules/7.3.9-1-cachyos/build/Makefile\n', },);
 ```
 */
export function parseTargetReleases({
  text,
}: Readonly<{
  text: string;
}>): readonly string[] {
  /**
   The releases met so far, in order, each once.
   */
  const releases: string[] = [];
  for (const rawLine of text.split('\n',)) {
    /**
     The path without a leading slash or surrounding whitespace.
     */
    const line = rawLine.trim()
      .startsWith('/',) ? rawLine.trim()
        .slice(1,) : rawLine.trim();
    if (line === '') continue;
    /**
     The folder every target path starts with.
     */
    const prefix = 'usr/lib/modules/';
    /**
     The file name every target path ends with.
     */
    const suffix = `/${BUILD_DIR_NAME}/${HEADERS_MAKEFILE}`;
    if ((!line.startsWith(prefix,)) || (!line.endsWith(suffix,))) {
      throw new RebuildError({
        message: `the hook was handed a path it does not recognise: ${line}`,
        plain: 'The hook was handed a path it does not recognise as a kernel headers tree, so nothing was built.',
      },);
    }
    /**
     The release between the prefix and the suffix.
     */
    const release = line.slice(
      prefix.length,
      line.length - suffix.length,
    );
    if (release.includes('/',) || (!isValidRelease({
      release,
    },))) {
      throw new RebuildError({
        message: `the hook was handed an unsafe kernel release: ${line}`,
        plain: 'The hook was handed a kernel name it cannot use safely, so nothing was built.',
      },);
    }
    if (!releases.includes(release,)) releases.push(release,);
  }
  return releases;
}

/**
 The three paths that make up one kernel's headers tree.

 @param release - the kernel release

 @param modulesDir - the folder holding every kernel's module tree

 @returns the tree folder, its Makefile and its generated release file

 @example
 ```ts
 headersTreePaths({ release: '7.3.9-1-cachyos', },);
 ```
 */
export function headersTreePaths({
  release,
  modulesDir = MODULES_DIR,
}: Readonly<{
  release: string;
  modulesDir?: string;
}>): Readonly<{
  treeDir: string;
  makefilePath: string;
  releaseFilePath: string;
}> {
  /**
   The headers tree folder for this release.
   */
  const treeDir = `${modulesDir}/${release}/build`;
  return {
    treeDir,
    makefilePath: `${treeDir}/${HEADERS_MAKEFILE}`,
    releaseFilePath: `${treeDir}/include/config/kernel.release`,
  };
}

/**
 The recipe folder's PKGBUILD path.

 @param recipeDir - the recipe folder

 @returns the path to its PKGBUILD

 @example
 ```ts
 recipePkgbuildPath({ recipeDir: '/a', },);
 ```
 */
export function recipePkgbuildPath({
  recipeDir,
}: Readonly<{
  recipeDir: string;
}>): string {
  return `${recipeDir}/${RECIPE_PKGBUILD}`;
}
