/**
 Tests for the path dependency reader and for every container task that builds a Rust crate.

 The fixture cases prove the reader follows a direct dependency, a dependency of a dependency, a development dependency
 and a file reached by `#[path]` or `include!`, that a parent-folder mount covers a dependency, and that a task without
 a crate is not judged. The repository case reads every `BUILD` file and the manifests and sources it names, and refuses
 a task that leaves a path dependency unreachable and names the task, the crate and the missing folder.
 */

import { execFileSync, } from 'node:child_process';
import { existsSync, readFileSync, } from 'node:fs';
import {
  join,
  posix,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  diskCrateRepository,
  inMemoryCrateRepository,
  missingPathDependencyMountsForCrate,
  pathDependencyClosureOfCrate,
  pathDependencyFoldersOfCrate,
  type CrateFolderMount,
} from './crate-path-dependency-mounts.ts';

//region Fixture cases

await describe({
  name: 'crate path dependencies',
  children: [
    it({
      name: 'reads a direct path dependency from the manifest',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml': '[dependencies]\nlib = { path = "../lib" }\n',
          'package/lib/Cargo.toml': '[package]\nname = "lib"\n',
        },);
        expect(pathDependencyFoldersOfCrate({
          crate: 'package/app',
          repository,
        },),).toEqual(['package/lib',],);
      },
    },),
    it({
      name: 'follows a dependency of a dependency',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml': '[dependencies]\nlib = { path = "../lib" }\n',
          'package/lib/Cargo.toml': '[dependencies]\ncore = { path = "../core" }\n',
          'package/core/Cargo.toml': '[package]\nname = "core"\n',
        },);
        expect(pathDependencyClosureOfCrate({
          crate: 'package/app',
          repository,
        },),).toEqual(['package/lib', 'package/core',],);
      },
    },),
    it({
      name: 'reads a dev-dependency from the manifest',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml':
            '[dev-dependencies]\ntime-growth = { path = "../time-growth/core-rust" }\n',
          'package/time-growth/core-rust/Cargo.toml': '[package]\nname = "time-growth"\n',
        },);
        expect(pathDependencyFoldersOfCrate({
          crate: 'package/app',
          repository,
        },),).toEqual(['package/time-growth/core-rust',],);
      },
    },),
    it({
      name: 'counts #[path] and include! of files outside the crate',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml': '[package]\nname = "app"\n',
          'package/app/tests/growth.rs':
            '#[path = "../../time-growth/core-rust/src/lib.rs"]\nmod growth;\n',
          'package/app/src/lib.rs':
            'const TEXT: &str = include_str!("../../../assets/word.txt");\n',
          'package/time-growth/core-rust/Cargo.toml': '[package]\nname = "time-growth"\n',
          'assets/word.txt': 'word\n',
        },);
        expect(pathDependencyFoldersOfCrate({
          crate: 'package/app',
          repository,
        },),).toEqual(['package/time-growth/core-rust', 'assets',],);
      },
    },),
    it({
      name: 'accepts a dependency covered by a parent-folder mount',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml': '[dependencies]\nlib = { path = "../lib" }\n',
          'package/lib/Cargo.toml': '[package]\nname = "lib"\n',
        },);
        expect(missingPathDependencyMountsForCrate({
          crate: 'package/app',
          containerCrateFolder: '/package/app',
          mounts: [{ hostFolder: 'package', containerFolder: '/package', },],
          repository,
        },),).toEqual([],);
      },
    },),
    it({
      name: 'reports a dependency mounted at the wrong container path',
      fn: () => {
        const repository = inMemoryCrateRepository({
          'package/app/Cargo.toml': '[dependencies]\nlib = { path = "../lib" }\n',
          'package/lib/Cargo.toml': '[package]\nname = "lib"\n',
        },);
        expect(missingPathDependencyMountsForCrate({
          crate: 'package/app',
          containerCrateFolder: '/work',
          mounts: [{ hostFolder: 'package/lib', containerFolder: '/other/lib', },],
          repository,
        },),).toEqual([{
          crate: 'package/app',
          dependency: 'package/lib',
          expectedContainerFolder: '/lib',
        },],);
      },
    },),
    it({
      name: 'does not judge a task without a crate',
      fn: () => {
        const repository = inMemoryCrateRepository({ 'package/app/README.md': 'text\n', },);
        expect(missingPathDependencyMountsForCrate({
          crate: 'package/app',
          containerCrateFolder: '/work',
          mounts: [],
          repository,
        },),).toEqual([],);
      },
    },),
  ],
},);

//endregion Fixture cases

//region Repository audit

/**
 One `BUILD` target the reader found building a crate in a container.
 */
type AuditedTask = {
  readonly address: string;
  readonly crate: string;
  readonly mounts: readonly CrateFolderMount[];
  readonly containerCrateFolder: string;
  readonly usesDerivedMounts: boolean;
};

/**
 Decode one quoted word of a generated `BUILD` file.

 @param word - the word's text between quotes, with its escapes

 @returns the decoded text
 */
function decodedWord(word: string,): string {
  let decoded = '';
  for (let index = 0; index < word.length; index += 1) {
    const character = word[index] ?? '';
    if (character !== '\\') {
      decoded += character;
      continue;
    }
    const escaped = word[index + 1];
    index += 1;
    if (escaped === 'n') decoded += '\n';
    else if (escaped === 't') decoded += '\t';
    else if (escaped === 'r') decoded += '\r';
    else if (escaped !== undefined) decoded += escaped;
  }
  return decoded;
}

/**
 Every word in a quoted string list, decoded.

 @param block - the target text

 @param argument - the argument name

 @returns decoded words
 */
function argumentWords({
  block,
  argument,
}: {
  readonly block: string;
  readonly argument: string;
},): readonly string[] {
  const opened = block.indexOf(`${argument}=[`,);
  if (opened === (-1)) return [];
  const words: string[] = [];
  for (let index = opened + argument.length + 2; index < block.length;) {
    const character = block[index] ?? '';
    if (character === ']') break;
    if (character !== '"') {
      index += 1;
      continue;
    }
    let end = index + 1;
    while (end < block.length) {
      const current = block[end];
      if (current === '\\') {
        end += 2;
        continue;
      }
      if (current === '"') break;
      end += 1;
    }
    words.push(decodedWord(block.slice(index + 1, end,),),);
    index = end + 1;
  }
  return words;
}

/**
 Every target of one `BUILD` file.

 @param text - the file's text

 @returns target name, target block and args
 */
function targetsOfBuild(text: string,): readonly {
  readonly name: string;
  readonly block: string;
  readonly args: readonly string[];
}[] {
  const targets: { readonly name: string; readonly block: string; readonly args: readonly string[]; }[] = [];
  let lineStart = 0;
  for (let index = 0; index < text.length; index += 1) {
    if (text[index] !== '\n') continue;
    const line = text.slice(lineStart, index,);
    if (line.endsWith('(',) && !line.startsWith(' ',) && !line.startsWith('#',)) {
      const nameMatch = /name="([^"]+)"/u.exec(
        text.slice(index, index + 200,),
      );
      if (nameMatch !== null) {
        const blockEnd = text.indexOf('\n)\n', index,);
        const block = text.slice(
          lineStart,
          blockEnd === (-1)
            ? text.length
            : blockEnd + 3,
        );
        targets.push({
          name: nameMatch[1] ?? '',
          block,
          args: argumentWords({
            block,
            argument: 'args',
          },),
        });
      }
    }
    lineStart = index + 1;
  }
  return targets;
}

/**
 Decode one Rust or JavaScript string at a quoted or template position.

 @param text - the script text

 @param at - index of the quote

 @returns the string and the index after it
 */
function stringAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly value: string; readonly end: number; } | undefined {
  const quote = text[at];
  if ((quote !== '\'') && (quote !== '"') && (quote !== '`'))
    return undefined;
  let value = '';
  for (let index = at + 1; index < text.length; index += 1) {
    const character = text[index] ?? '';
    if (character === quote) return { value, end: index + 1, };
    if (character === '\\') {
      value += text[index + 1] ?? '';
      index += 1;
      continue;
    }
    value += character;
  }
  return { value, end: text.length, };
}

/**
 Every `.ts` path word in a text.

 @param text - the target text or decoded inline script

 @returns the path words, each once
 */
function scriptPathsIn(text: string,): readonly string[] {
  const paths: string[] = [];
  for (let index = 0; index < text.length - 2; index += 1) {
    if ((text[index] !== '.') || (text[index + 1] !== 't') || (text[index + 2] !== 's'))
      continue;
    if ((text[index + 3] !== undefined) && /[A-Za-z0-9_]/u.test(text[index + 3] ?? '',))
      continue;
    let start = index;
    while (start > 0) {
      const character = text[start - 1] ?? '';
      if (!/[A-Za-z0-9_./-]/u.test(character,)) break;
      start -= 1;
    }
    const found = text.slice(start, index + 3,);
    if ((found.includes('/',)) && !found.startsWith('//',) && existsSync(resolve(start === 0 ? '.' : '', found,)) === false) {
      // The path is resolved against the package folder by the caller; existence is checked there.
    }
    if (found.includes('/',) && !paths.includes(found,)) paths.push(found,);
    index += 2;
  }
  return paths;
}

/**
 Whether a script path existing below one package folder reads a given marker.

 @param folder - package folder relative to repository root

 @param path - path as written in the task

 @param root - repository root

 @param visiting - scripts already read

 @returns combined text of that script and local scripts it imports
 */
function localScriptText({
  folder,
  path,
  root,
  visiting = new Set<string>(),
  depth = 0,
}: {
  readonly folder: string;
  readonly path: string;
  readonly root: string;
  readonly visiting?: Set<string>;
  readonly depth?: number;
},): string {
  if ((depth > 2) || visiting.has(path,)) return '';
  visiting.add(path,);
  const candidates = [
    join(root, folder, path,),
    join(root, path,),
  ];
  const absolute = candidates.find((candidate,) => existsSync(candidate,),);
  if (absolute === undefined) return '';
  const text = readFileSync(absolute, 'utf8',);
  const extra = scriptPathsIn(text,)
    .filter((imported,) => imported.startsWith('.') || imported.startsWith('bin/') || imported.includes('/bin/'),)
    .map((imported,) => localScriptText({
      folder,
      path: imported.startsWith('.') || imported.startsWith('bin/')
        ? posix.normalize(posix.join(posix.dirname(path,), imported,),)
        : imported,
      root,
      visiting,
      depth: depth + 1,
    },))
    .join('\n',);
  return `${text}\n${extra}`;
}

/**
 Evaluate the small path expression subset the `BUILD` scripts use.

 @param expression - expression text

 @param folder - absolute package folder

 @param constants - simple top-level constants

 @param depth - recursion guard

 @returns absolute path, or nothing when the expression is not a path
 */
function evaluatedPath({
  expression,
  folder,
  constants,
  depth = 0,
}: {
  readonly expression: string;
  readonly folder: string;
  readonly constants: ReadonlyMap<string, string>;
  readonly depth?: number;
},): string | undefined {
  if (depth > 8) return undefined;
  const trimmed = expression.trim();
  if (trimmed === '') return undefined;
  if (trimmed === 'process.cwd()') return folder;
  const quoted = stringAt({
    text: trimmed,
    at: 0,
  },);
  if ((quoted !== undefined) && (quoted.end === trimmed.length)) return quoted.value;
  const resolveMatch = /^(?:process\.getBuiltinModule\('node:path'\)\.)?resolve\((.+),\s*'([^']+)'\)$/u.exec(trimmed,);
  if (resolveMatch !== null) {
    const baseExpression = resolveMatch[1] ?? '';
    const base = evaluatedPath({
      expression: baseExpression,
      folder,
      constants,
      depth: depth + 1,
    },);
    if (base !== undefined) return resolve(base, resolveMatch[2] ?? '',);
  }
  if (constants.has(trimmed,)) {
    return evaluatedPath({
      expression: constants.get(trimmed,) ?? '',
      folder,
      constants,
      depth: depth + 1,
    },);
  }
  return undefined;
}

/**
 Split a volume specification on colons outside `${...}`.

 @param spec - volume argument text

 @returns host, container and optional mode parts
 */
function volumeParts(spec: string,): readonly string[] {
  const parts: string[] = [];
  let start = 0;
  let depth = 0;
  for (let index = 0; index < spec.length; index += 1) {
    const character = spec[index] ?? '';
    if (character === '{') depth += 1;
    else if (character === '}') depth -= 1;
    else if ((character === ':') && (depth === 0)) {
      parts.push(spec.slice(start, index,),);
      start = index + 1;
    }
  }
  parts.push(spec.slice(start,),);
  return parts;
}

/**
 Evaluate one template segment of a volume argument.

 @param segment - segment text

 @param folder - absolute package folder

 @param constants - simple top-level constants

 @returns path text, or nothing when it does not resolve
 */
function evaluatedVolumeSegment({
  segment,
  folder,
  constants,
}: {
  readonly segment: string;
  readonly folder: string;
  readonly constants: ReadonlyMap<string, string>;
},): string | undefined {
  if (!segment.includes('${',)) return segment;
  const whole = /^\$\{(.+)\}$/.exec(segment,);
  if (whole !== null) {
    return evaluatedPath({
      expression: whole[1] ?? '',
      folder,
      constants,
    },);
  }
  let result = '';
  for (let index = 0; index < segment.length;) {
    if (segment.startsWith('${', index,)) {
      let end = index + 2;
      let depth = 1;
      while ((end < segment.length) && (depth > 0)) {
        if (segment[end] === '{') depth += 1;
        else if (segment[end] === '}') depth -= 1;
        end += 1;
      }
      const expression = segment.slice(index + 2, end - 1,);
      const value = evaluatedPath({
        expression,
        folder,
        constants,
      },);
      if (value === undefined) return undefined;
      result += value;
      index = end;
    }
    else {
      result += segment[index] ?? '';
      index += 1;
    }
  }
  return result;
}

/**
 Mounts and helper use one target script declares.

 @param scriptText - decoded inline script and imported local scripts

 @param targetText - raw target block

 @param folder - repository-relative package folder

 @param root - repository root

 @returns mounts and whether the script derives dependency mounts
 */
function taskMounts({
  scriptText,
  targetText,
  folder,
  root,
}: {
  readonly scriptText: string;
  readonly targetText: string;
  readonly folder: string;
  readonly root: string;
},): {
  readonly mounts: readonly CrateFolderMount[];
  readonly usesDerivedMounts: boolean;
  readonly helperContainerCrateFolder?: string;
} {
  const absoluteFolder = join(root, folder,);
  const constants = new Map<string, string>();
  for (const line of scriptText.split('\n',)) {
    const match = /^\s*(?:const|let)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*([^;]+);?\s*$/u.exec(line,);
    if (match !== null) constants.set(match[1] ?? '', match[2] ?? '',);
  }
  const mounts: CrateFolderMount[] = [];
  function addMount({
    host,
    container,
  }: {
    readonly host: string;
    readonly container: string;
  },): void {
    if (container.startsWith('/',) === false) return;
    const absoluteHost = resolve(absoluteFolder, host,);
    const relativeHost = relative(root, absoluteHost,).split(sep,).join('/',);
    if ((relativeHost === '..') || relativeHost.startsWith('../',))
      return;
    const hostFolder = relativeHost === ''
      ? ''
      : relativeHost;
    if (!mounts.some((mount,) => (mount.hostFolder === hostFolder) && (mount.containerFolder === container)))
      mounts.push({
        hostFolder,
        containerFolder: posix.normalize(container,),
      },);
  }
  const repositoryMounts = /repositoryMounts\s*=\s*\[([\s\S]*?)\n\s*\]/u.exec(scriptText,);
  if (repositoryMounts !== null) {
    const pairPattern = /\[\s*'([^']*)'\s*,\s*'([^']*)'\s*\]/gu;
    for (const pair of (repositoryMounts[1] ?? '').matchAll(pairPattern,)) {
      addMount({
        host: pair[1] ?? '',
        container: pair[2] ?? '',
      },);
    }
  }
  const volumePattern = /(?:'--volume'|"--volume"|'-v'|"-v")\s*,\s*(?:`([^`]*)`|'([^']*)'|"([^"]*)")/gu;
  for (const found of scriptText.matchAll(volumePattern,)) {
    const spec = found[1] ?? found[2] ?? found[3] ?? '';
    if (spec === '') continue;
    const parts = volumeParts(spec,);
    const host = evaluatedVolumeSegment({
      segment: parts[0] ?? '',
      folder: absoluteFolder,
      constants,
    },);
    const container = evaluatedVolumeSegment({
      segment: parts[1] ?? '',
      folder: absoluteFolder,
      constants,
    },);
    if ((host !== undefined) && (container !== undefined) && container.startsWith('/',))
      addMount({
        host,
        container,
      },);
  }
  const helperFolder = /containerCrateFolder:\s*'([^']*)'/u.exec(scriptText,);
  return {
    mounts,
    usesDerivedMounts: (scriptText.includes('pathDependencyVolumeArguments',)
      || scriptText.includes('pathDependencyClosureOfCrate',)
      || scriptText.includes('pathDependencyFoldersOfCrate',)
      || scriptText.includes('cratePathDependencyCopyEntries',)),
    ...(helperFolder === null ? {} : { helperContainerCrateFolder: helperFolder[1] ?? '', }),
  };
}

/**
 Container crate tasks of the checkout and the path dependencies they leave unreachable.

 @param root - repository root

 @returns audited tasks and findings naming task, crate and missing folder
 */
function auditRepository(root: string,): {
  readonly tasks: readonly AuditedTask[];
  readonly findings: readonly string[];
} {
  const tracked = execFileSync('git', ['-C', root, 'ls-files',], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  },)
    .split('\n',)
    .filter((path,) => path !== '');
  const repository = diskCrateRepository({ root, },);
  const tasks: AuditedTask[] = [];
  const findings: string[] = [];
  const missingCache = new Map<string, readonly { readonly crate: string; readonly dependency: string; readonly expectedContainerFolder: string; }[]>();
  for (const buildPath of tracked.filter((path,) => path.endsWith('/BUILD',))) {
    const folder = posix.dirname(buildPath,);
    if (!existsSync(join(root, folder, 'Cargo.toml',))) continue;
    const buildText = readFileSync(join(root, buildPath,), 'utf8',);
    for (const target of targetsOfBuild(buildText,)) {
      if (target.args[0] === '--test') continue;
      const scriptWords = target.args.filter((word,) => !word.startsWith('--',),);
      let scriptText = target.args.map(decodedWord,).join('\n',);
      const paths = new Set<string>();
      for (const word of scriptWords) {
        if (word.endsWith('.ts',)) paths.add(word,);
      }
      for (const found of scriptPathsIn(scriptText,)) paths.add(found,);
      for (const path of paths) {
        scriptText += `\n${localScriptText({
          folder,
          path,
          root,
        },)}`;
      }
      const { mounts, usesDerivedMounts, helperContainerCrateFolder, } = taskMounts({
        scriptText,
        targetText: target.block,
        folder,
        root,
      },);
      const buildsCargo = scriptText.includes("'cargo'",)
        || scriptText.includes('"cargo"',)
        || scriptText.includes('containerCargo',)
        || scriptText.includes('cargo ',);
      const isContainerCrateBuild = usesDerivedMounts
        || scriptText.includes('containerCargo',)
        || scriptText.includes('createRunBounded',)
        || scriptText.includes('runBounded(',)
        || scriptText.includes('snapshot(',)
        || ((mounts.length > 0) && buildsCargo);
      if (!isContainerCrateBuild) continue;
      const covering = mounts.find((mount,) => {
        const host = mount.hostFolder;
        return (host === folder) || folder.startsWith(`${host}/`,);
      },);
      const containerCrateFolder = covering === undefined
        ? '/work'
        : posix.normalize(posix.join(
          covering.containerFolder,
          posix.relative(covering.hostFolder, folder,),
        ),);
      const address = `//${folder}:${target.name}`;
      tasks.push({
        address,
        crate: folder,
        mounts,
        containerCrateFolder,
        usesDerivedMounts,
      },);
      if (usesDerivedMounts) {
        if ((helperContainerCrateFolder !== undefined)
          && (helperContainerCrateFolder !== containerCrateFolder)) {
          findings.push(
            `${address}: crate ${folder} is mounted at ${containerCrateFolder}, but its dependency mounts target ${helperContainerCrateFolder}`,
          );
        }
        continue;
      }
      const missingKey = JSON.stringify([folder, containerCrateFolder, mounts,],);
      let missing = missingCache.get(missingKey,);
      if (missing === undefined) {
        missing = missingPathDependencyMountsForCrate({
          crate: folder,
          containerCrateFolder,
          mounts,
          repository,
        },);
        missingCache.set(missingKey, missing,);
      }
      for (const item of missing) {
        findings.push(
          `${address}: crate ${item.crate} needs ${item.dependency} mounted at ${item.expectedContainerFolder}`,
        );
      }
    }
  }
  return { tasks, findings, };
}

await describe({
  name: 'every container task that builds a Rust crate',
  children: [
    it({
      name: 'mounts each path dependency its crate reads, transitively and through #[path] and include!',
      fn: () => {
        const root = resolve(import.meta.dirname, '../../../..',);
        const { tasks, findings, } = auditRepository(root,);
        expect(tasks.length,).toBeGreaterThan(25,);
        for (const folder of [
          'package/forbidden-strings/cli',
          'package/ide/app',
          'package/linter/monochromatic-lint',
          'package/music-player/desktop-app',
          'package/nested-wayland-session/cli',
          'package/terminal/app',
        ]) {
          expect(tasks.some(function isInFolder(task) {
            return task.crate === folder;
          }),).toBe(true,);
        }
        expect(findings,).toEqual([],);
      },
    },),
  ],
},);

//endregion Repository audit
