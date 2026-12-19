/**
 Planning how each mise task maps onto Pants targets.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-destructuring -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable typescript/strict-boolean-expressions -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-base-to-string -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-unused-expressions -- scoped suppression justified in README.md */
/* oxlint-disable stylistic/max-statements-per-line -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  posix,
} from 'node:path';

import {
  createScanner,
  LanguageVariant,
  SyntaxKind,
} from 'typescript/ast';

import {
  expandTemplate,
} from './toml.ts';
import type {
  RepositoryTasks,
  SequenceStep,
  TaskDefinition,
  TaskPlan,
  TomlTable,
} from './types.ts';
import {
  expandEnv,
  relativeDir,
  settingsOf,
} from './workdir.ts';
import {
  binaryTargetName,
  expandWildcard,
  forwardedUsageArgv,
  resolveAddress,
  simpleArgv,
  targetName,
} from './words.ts';

export {
  binaryTargetName,
  resolveAddress,
  targetName,
} from './words.ts';

//region Classification

/**
 Name the direct children a mise fanout template addresses.

 @param taskName - fanout task name

 @param names - task names in the same config

 @returns direct child task names
 */
function directFanoutChildren({
  taskName,
  names,
}: {
  readonly taskName: string;
  readonly names: readonly string[];
},): string[] {
  /**
   Prefix value computed for this task.
   */
  const prefix = `${taskName}:`;
  /**
   Depth value computed for this task.
   */
  const depth = prefix.split(':',)
    .length;
  return names.filter(function directChild(name: string,) {
    return name.startsWith(prefix,) && (name.split(':',)
      .length
      === depth);
  },);
}

/**
 Whether a task writes into the checkout or has side effects outside it.

 @param task - resolved task

 @param declaredOutputs - package-relative outputs the manifest declares for the task

 @returns true for formatters, generators and other side-effect tasks
 */
export function isWriterTask({
  task,
  declaredOutputs = [],
}: {
  readonly task: TaskDefinition;
  readonly declaredOutputs?: readonly string[];
},): boolean {
  if (declaredOutputs.length > 0) {
    return true;
  }
  /**
   Segments value computed for this task.
   */
  const segments = task.name
    .split(':',);
  if (segments.some(function isWriterSegment(segment: string,) {
    return [
      'format',
      'generate',
      'sync',
      'write',
      'fix',
    ].includes(segment,);
  },)) {
    return true;
  }
  /**
   Task body fields, omitting prose that names a flag the default run never passes.
   */
  const text = JSON.stringify({
    ...task.merged,
    description: undefined,
    usage: undefined,
  },);
  return /\bfile-enforcer write\b|--fix\b|--write\b|--lockfile-only\b|writeFile(?:Sync)?\(\s*(?:new URL\(\s*)?['"]\.?\/?src\/|cargo fmt\b|dprint fmt\b/u.test(text,);
}

/**
 Repository-relative directory a Pants target runs in.

 @param packagePath - package directory relative to repository root

 @param workdir - Pants working directory from settings

 @returns directory path relative to repository root
 */
function workdirRepoPathOf({
  packagePath,
  workdir,
}: {
  readonly packagePath: string;
  readonly workdir: string;
},): string {
  if ((workdir === '') || (workdir === '.')) {
    return packagePath;
  }
  if (workdir === '/') {
    return '';
  }
  if (workdir.startsWith('/',)) {
    return workdir.slice(1,);
  }
  if (packagePath === '') {
    return workdir;
  }
  return `${packagePath}/${workdir}`;
}

/**
 Value of `{{config_root}}` relative to a task's working directory.

 @param packagePath - package directory relative to repository root

 @param workdir - Pants working directory from settings

 @returns path from the working directory to package directory, prefixed with `./` when a bare relative path would be read as a module name
 */
function runConfigRootOf({
  packagePath,
  workdir,
}: {
  readonly packagePath: string;
  readonly workdir: string;
},): string {
  /**
   Relative path from the task directory to the package directory.
   */
  const relative = relativeDir({
    from: workdirRepoPathOf({
      packagePath,
      workdir,
    },),
    to: packagePath,
  },);
  if ((relative === '.') || relative.startsWith('..',)) {
    return relative;
  }
  return `./${relative}`;
}

/**
 Shared plan fields that command helpers start from.
 */
type PlanBase = {
  readonly workdir: string;
  readonly timeout: number;
  readonly extraEnv: Readonly<Record<string, string>>;
  readonly writer: boolean;
  readonly usage: boolean;
  readonly watch: boolean;
  readonly outputs: readonly string[];
  readonly extraEnvNames?: readonly string[];
  readonly workspaceReason?: string;
  readonly extraInvalidationPackages?: readonly string[];
  readonly session?: boolean;
};

/**
 Quote one word so mise's shell word parser hands the program the same token.

 @param word - argument word

 @returns shell-quoted word
 */
function shellWord(word: string,): string {
  if (/^[A-Za-z0-9_@%+=:,./-]+$/u.test(word,)) {
    return word;
  }
  return `'${word.replaceAll(
    "'",
    String.raw`'\''`,
  )}'`;
}

/**
 Join argument words for mise's forwarded-argument tail.

 @param words - argument words

 @returns space-separated shell-quoted words
 */
function shellJoin(words: readonly string[],): string {
  return words
    .map(function quoteWord(word: string,) {
      return shellWord(word,);
    },)
    .join(' ',);
}

/**
 Replace mise usage template placeholders with shell variable expansions.

 @param text - expanded task body

 @returns body with placeholders replaced and the placeholder names used
 */
function expandUsagePlaceholders(text: string,): {
  readonly text: string;
  readonly names: string[]
} {
  /**
   Placeholder names referenced by the body.
   */
  const names = new Set<string>();
  /**
   Body with placeholders turned into usage environment expansions.
   */
  const replaced = text.replaceAll(
    /\{\{\s*(?<name>[A-Za-z_][A-Za-z0-9_-]*)(?:\(\))?\s*\}\}/gu,
    function replacePlaceholder(
      _match: string,
      name: string,
    ): string {
      names.add(name,);
      return `\${usage_${name.replaceAll(
        '-',
        '_'
      )}}`;
    },
  );
  return {
    text: replaced,
    names: [...names],
  };
}

/**
 List environment names a shell body reads, so Pants can copy them from its invoking environment.

 @param command - shell command text

 @returns sorted variable names
 */
function shellEnvNamesOf(command: string,): string[] {
  /**
   Names referenced through `$NAME` or `${NAME...}`.
   */
  const names = new Set<string>();
  for (const match of command.matchAll(/\$(?:\{(?<braced>[A-Za-z_][A-Za-z0-9_]*)[^}]*\}|(?<bare>[A-Za-z_][A-Za-z0-9_]*))/gu,)) {
    /**
     Variable name captured by either branch.
     */
    const name = match.groups
      ?.braced
      ?? match.groups
        ?.bare;
    if ((name !== undefined) && (name !== '')) {
      names.add(name,);
    }
  }
  return [...names].toSorted();
}

/**
 Emit a shell body as a Pants target whose runnable is `sh`.

 @param command - shell command text

 @param base - shared plan fields

 @param extraNames - additional environment names to copy

 @returns argv plan running `sh -c`
 */
function shellCommandPlan({
  command,
  base,
  extraNames = [],
}: {
  readonly command: string;
  readonly base: PlanBase;
  readonly extraNames?: readonly string[];
},): TaskPlan {
  return {
    ...base,
    kind: 'argv',
    argv: [
      'sh',
      '-c',
      command,
    ],
    outputs: [],
    session: true,
    workspaceReason: base.workspaceReason
      ?? 'runs shell text or a checkout executable from the workspace',
    extraEnvNames: [...new Set([
      ...(base.extraEnvNames ?? []),
      ...shellEnvNamesOf(command,),
      ...extraNames.map(function usageName(name: string,) {
        return `usage_${name.replaceAll(
          '-',
          '_'
        )}`;
      },),
    ],)].toSorted(),
  };
}

/**
 Resolve a mise task reference to its package path and raw task name.

 @param reference - local task name or `//package/...:task` spec

 @param packagePath - package containing the calling task

 @param repo - repository task index

 @returns package path and task name, or a not-found result
 */
function rawTaskReference({
  reference,
  packagePath,
  repo,
}: {
  readonly reference: string;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): {
  readonly found: false;
} | {
  readonly found: true;
  readonly packagePath: string;
  readonly taskName: string
} {
  if (reference.startsWith('//',)) {
    /**
     Spec after the repository marker.
     */
    const rest = reference.slice(2,);
    /**
     First colon separating package path and task name.
     */
    const colon = rest.indexOf(':',);
    /**
     Package path from the reference.
     */
    const path = colon === (-1) ? rest : rest.slice(
      0,
      colon,
    );
    /**
     Task name from the reference, keeping its own colons.
     */
    const taskName = colon === (-1) ? '' : rest.slice(colon + 1,);
    if (!repo.namesByPackage
      .get(path,)
      ?.has(taskName,)) {
      return { found: false, };
    }
    return {
      found: true,
      packagePath: path,
      taskName,
    };
  }
  if (repo.namesByPackage
    .get(packagePath,)
    ?.has(reference,)) {
    return {
      found: true,
      packagePath,
      taskName: reference,
    };
  }
  return { found: false, };
}

/**
 Convert a task's Pants workdir into a repository-root-relative absolute workdir.

 @param packagePath - package containing the task

 @param workdir - task workdir relative to its package BUILD

 @returns Pants workdir beginning at the repository root
 */
function absoluteRepoWorkdir({
  packagePath,
  workdir,
}: {
  readonly packagePath: string;
  readonly workdir: string;
},): string {
  /**
   Repository-relative directory the task runs in.
   */
  const repoPath = workdirRepoPathOf({
    packagePath,
    workdir,
  },);
  return repoPath === '' ? '/' : `/${repoPath}`;
}

/**
 Host session variables copied into a target that touches the display, a
 desktop session or a user runtime directory.
 */
const HOST_SESSION_ENV_NAMES = [
  'WAYLAND_DISPLAY',
  'DISPLAY',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'XDG_SESSION_TYPE',
  'XDG_CURRENT_DESKTOP',
];

/**
 Host display terminal programs whose declared use needs the host session
 variables, even when the task body names none of them.
 */
const HOST_DISPLAY_TERMINAL_PROGRAMS = new Set([
  'odytty',
]);

/**
 Whether declared host programs include a display terminal.

 @param commands - declared host program names

 @returns true when one is a known display terminal
 */
function declaresDisplayTerminal(commands: ReadonlySet<string>,): boolean {
  for (const command of commands) {
    if (HOST_DISPLAY_TERMINAL_PROGRAMS.has(command,)) {
      return true;
    }
  }
  return false;
}

/**
 User home configuration folders copied into a target that reads or writes them.
 */
const HOST_HOME_ENV_NAMES = [
  'XDG_CONFIG_HOME',
  'XDG_DATA_HOME',
  'XDG_STATE_HOME',
  'XDG_CACHE_HOME',
  'USER',
];

/**
 Android and Java toolchain variables copied into a target that runs them.
 */
const HOST_ANDROID_ENV_NAMES = [
  'ANDROID_HOME',
  'ANDROID_SERIAL',
  'ANDROID_NDK_HOME',
  'JAVA_HOME',
];

/**
 Every host variable this generator copies when a task reads it.
 */
const HOST_ENV_NAMES = [
  ...HOST_SESSION_ENV_NAMES,
  ...HOST_HOME_ENV_NAMES,
  ...HOST_ANDROID_ENV_NAMES,
];

/**
 Commands that belong to the repository toolchain rather than a host program.
 */
const REPO_TOOLCHAIN_COMMANDS = new Set([
  'node',
  'npm',
  'pnpm',
  'npx',
  'cargo',
  'rustc',
  'rustup',
  'cargo-nextest',
  'git',
  'mise',
  'sh',
  'bash',
  'env',
  'rolldown',
  'tsrs',
  'dprint',
  'oxlint',
  'file-enforcer',
  'chromapm',
  'python3',
  'python',
  'which',
  'pkg-config',
  'mv',
  'cp',
  'rm',
  'mkdir',
  'rmdir',
  'ln',
  'cat',
  'sed',
  'awk',
  'grep',
  'find',
  'xargs',
  'sort',
  'uniq',
  'head',
  'tail',
  'wc',
  'tr',
  'cut',
  'tee',
  'touch',
  'chmod',
  'test',
  'true',
  'false',
  'echo',
  'printf',
  'sleep',
  'kill',
  'ps',
  'basename',
  'dirname',
  'realpath',
  'readlink',
  'stat',
  'date',
  'tar',
  'gzip',
  'unzip',
  'zip',
  'tar',
]);

/**
 Known host programs whose names count as host tools even when called from a
 shell script or a package script file.
 */
const KNOWN_HOST_TOOL_NAMES = [
  'agent-browser',
  'adb',
  'emulator',
  'slint-viewer',
  'magick',
  'ffmpeg',
  'ffplay',
  'avifenc',
  'ssimulacra2',
  'caddy',
  'gio',
  'update-desktop-database',
  'desktop-file-validate',
  'qdbus6',
  'kwriteconfig6',
  'systemctl',
  'systemd-run',
  'wl-paste',
  'wl-copy',
  'pandoc',
  'gh',
  'wrangler',
  'cargo-mutants',
  'podman',
  'docker',
  'mutation-test',
  'sops',
  'age-keygen',
  'age',
  'mvm',
  'virsh',
  'qemu-img',
  'virt-install',
  'cosign',
  'bun',
  'rg',
  'convert',
];

/**
 Default timeout in seconds for watch targets that name none of their own, one day.
 */
const DEFAULT_WATCH_TIMEOUT_SECONDS = 86_400;

/**
 Task name segments that make a target manual.
 */
const MANUAL_TAG_SEGMENTS = new Set([
  'install',
  'uninstall',
  'publish',
  'release',
  'deploy',
  'notarize',
  'sign',
  'campaign',
  'distribute',
  'migrate',
  'publication',
  'central',
  'start',
  'import',
  'push',
  'hetzner',
  'ovh',
  'live',
  'e2e',
]);

/**
 Text markers that show a task reads or changes host state.
 */
const HOST_STATE_MARKERS = /\bhomedir\(\)|process\.env\.HOME|['"]~\/|\.local\/share|\.local\/bin|\.config\/|\/sys\/|\/proc\/|\bsystemctl\b|\bqdbus6\b|\bkwriteconfig6?\b|\bjournalctl\b|\blsblk\b|\bsmartctl\b/u;

/**
 Collect the task body text with its variables expanded for host signals.

 @param task - resolved task

 @param configRoot - value of `{{config_root}}`

 @param rootVars - root variables that belong to shared templates

 @returns expanded body text
 */
function taskBodyTextOf({
  task,
  configRoot,
  rootVars,
}: {
  readonly task: TaskDefinition;
  readonly configRoot: string;
  readonly rootVars: TomlTable;
},): string {
  /**
   Body pieces from the task run field.
   */
  const parts: string[] = [];
  /**
   Raw run field value.
   */
  const {run} = task.merged;
  if ((typeof run) === 'string') {
    parts.push(run,);
  }
  else if (Array.isArray(run,)) {
    for (const item of run) {
      if ((typeof item) === 'string') {
        parts.push(item,);
      }
      else if (((typeof item) === 'object') && (item !== null)) {
        /**
         Nested tasks list of an object run entry.
         */
        const tasksField = (item as TomlTable).tasks;
        if (Array.isArray(tasksField,)) {
          for (const entry of tasksField) {
            if ((typeof entry) === 'string') {
              parts.push(entry,);
            }
          }
        }
      }
    }
  }
  /**
   Joined raw body.
   */
  const joined = parts.join('\n',);
  /**
   Package-local variables, excluding shared root template variables.
   */
  const localVars = Object.fromEntries(Object.entries(task.vars,)
    .filter(function localVariable(entry: readonly [
      string,
      unknown,
    ],) {
      return !Object.hasOwn(
        rootVars,
        entry[0],
      );
    },),);
  return expandTemplate({
    text: joined,
    vars: localVars,
    configRoot,
  },) ?? joined;
}

/**
 Compute target tags from the mise task name.

 @param name - mise task name

 @returns tags for the generated target
 */
function tagsForTask(name: string,): string[] {
  if (name
    .split(':',)
    .some(function isManualSegment(segment: string,) {
      return MANUAL_TAG_SEGMENTS.has(segment,);
    },)) {
    return ['manual',];
  }
  return [];
}

/**
 Scanner token kinds after which a slash is division rather than a regular expression start.
 */
const NO_REGEX_AFTER_TOKENS = new Set<SyntaxKind>([
  SyntaxKind.Identifier,
  SyntaxKind.PrivateIdentifier,
  SyntaxKind.NumericLiteral,
  SyntaxKind.BigIntLiteral,
  SyntaxKind.StringLiteral,
  SyntaxKind.RegularExpressionLiteral,
  SyntaxKind.NoSubstitutionTemplateLiteral,
  SyntaxKind.TemplateTail,
  SyntaxKind.CloseParenToken,
  SyntaxKind.CloseBracketToken,
  SyntaxKind.TrueKeyword,
  SyntaxKind.FalseKeyword,
  SyntaxKind.NullKeyword,
  SyntaxKind.ThisKeyword,
  SyntaxKind.SuperKeyword,
  SyntaxKind.PlusPlusToken,
  SyntaxKind.MinusMinusToken,
],);

/**
 Remove slash and block comments from inline TypeScript source while keeping
 strings, template literals and regular expressions intact.

 @param source - inline TypeScript task body

 @returns source with comments replaced by spaces
 */
function stripTypeScriptComments(source: string,): string {
  /**
   Scanner that returns comment and whitespace trivia as tokens.
   */
  const scanner = createScanner(
    false,
    LanguageVariant.Standard,
    source,
  );
  /**
   Output pieces with comments omitted.
   */
  const output: string[] = [];
  /**
   Brace depths of the open template expressions.
   */
  const templateBraceDepths: number[] = [];
  /**
   Whether a slash token starts a regular expression.
   */
  let canStartRegex = true;
  /**
   Token returned by the scanner, or after a rescan.
   */
  let tokenKind = scanner.scan();
  while (tokenKind !== SyntaxKind.EndOfFile) {
    if ((tokenKind === SyntaxKind.SingleLineCommentTrivia)
      || (tokenKind === SyntaxKind.MultiLineCommentTrivia)) {
      output.push(' ',);
      tokenKind = scanner.scan();
      continue;
    }
    if ((tokenKind === SyntaxKind.WhitespaceTrivia)
      || (tokenKind === SyntaxKind.NewLineTrivia)) {
      output.push(scanner.getTokenText(),);
      tokenKind = scanner.scan();
      continue;
    }
    if ((tokenKind === SyntaxKind.SlashToken) && canStartRegex) {
      tokenKind = scanner.reScanSlashToken();
    }
    else if (tokenKind === SyntaxKind.TemplateHead) {
      templateBraceDepths.push(0,);
    }
    else if ((tokenKind === SyntaxKind.OpenBraceToken)
      && (templateBraceDepths.length > 0)) {
      /**
       Depth of the current template expression.
       */
      const depth = templateBraceDepths.at(-1,) ?? 0;
      templateBraceDepths[templateBraceDepths.length - 1] = depth + 1;
    }
    else if ((tokenKind === SyntaxKind.CloseBraceToken)
      && (templateBraceDepths.length > 0)) {
      /**
       Depth of the current template expression.
       */
      const depth = templateBraceDepths.at(-1,) ?? 0;
      if (depth === 0) {
        tokenKind = scanner.reScanTemplateToken(false,);
        if (tokenKind === SyntaxKind.TemplateTail) {
          templateBraceDepths.pop();
        }
      }
      else {
        templateBraceDepths[templateBraceDepths.length - 1] = depth - 1;
      }
    }
    output.push(scanner.getTokenText(),);
    canStartRegex = !NO_REGEX_AFTER_TOKENS.has(tokenKind,);
    tokenKind = scanner.scan();
  }
  return output.join('',);
}

/**
 Characters that separate shell words.
 */
const SHELL_SPACE_CHARACTERS = new Set([
  ' ',
  '\t',
  '\f',
  '\v',
],);

/**
 Shell operators that end a word.
 */
const SHELL_OPERATOR_CHARACTERS = new Set([
  ';',
  '|',
  '&',
  '(',
  ')',
  '<',
  '>',
  '`',
],);

/**
 Whether a character separates shell words.

 @param character - one source character

 @returns true for shell horizontal whitespace
 */
function isShellSpace(character: string,): boolean {
  return SHELL_SPACE_CHARACTERS.has(character,);
}

/**
 Whether a character is a shell operator that ends a word.

 @param character - one source character

 @returns true for a shell control or redirection operator
 */
function isShellOperator(character: string,): boolean {
  return SHELL_OPERATOR_CHARACTERS.has(character,);
}

/**
 Remove shell `#` comments from a task command while keeping quoted text
 and a `#` inside a word intact.

 @param source - shell task body

 @returns shell text with comments removed
 */
function stripShellComments(source: string,): string {
  /**
   Output pieces with comments omitted.
   */
  const output: string[] = [];
  /**
   Position in the source text.
   */
  let index = 0;
  /**
   Whether the next character starts a shell word.
   */
  let atWordStart = true;
  while (index < source.length) {
    /**
     Character at the current position.
     */
    const character = source[index] ?? '';
    if (character === '\\') {
      output.push(character,);
      index += 1;
      /**
       Escaped character after a backslash.
       */
      const escaped = source[index] ?? '';
      if (escaped !== '') {
        output.push(escaped,);
        index += 1;
      }
      atWordStart = false;
      continue;
    }
    if (character === "'") {
      output.push(character,);
      index += 1;
      while (index < source.length) {
        /**
         Character inside single quotes.
         */
        const inner = source[index] ?? '';
        output.push(inner,);
        index += 1;
        if (inner === "'") {
          break;
        }
      }
      atWordStart = false;
      continue;
    }
    if (character === '"') {
      output.push(character,);
      index += 1;
      while (index < source.length) {
        /**
         Character inside double quotes.
         */
        const inner = source[index] ?? '';
        output.push(inner,);
        index += 1;
        if (inner === '\\') {
          /**
           Escaped character inside double quotes.
           */
          const escaped = source[index] ?? '';
          if (escaped !== '') {
            output.push(escaped,);
            index += 1;
          }
          continue;
        }
        if (inner === '"') {
          break;
        }
      }
      atWordStart = false;
      continue;
    }
    if ((character === '#') && atWordStart) {
      output.push(' ',);
      index += 1;
      while (index < source.length) {
        /**
         Character inside the shell comment.
         */
        const inner = source[index] ?? '';
        if ((inner === '\n') || (inner === '\r')) {
          break;
        }
        index += 1;
      }
      continue;
    }
    if ((character === '\n') || (character === '\r')) {
      output.push(character,);
      index += 1;
      atWordStart = true;
      continue;
    }
    if (isShellSpace(character,)) {
      output.push(character,);
      index += 1;
      atWordStart = true;
      continue;
    }
    if (isShellOperator(character,)) {
      output.push(character,);
      index += 1;
      atWordStart = true;
      continue;
    }
    output.push(character,);
    index += 1;
    atWordStart = false;
  }
  return output.join('',);
}

/**
 Extract literal child_process command names from source text.

 @param text - source text

 @returns command names
 */
function spawnCommandsOf(text: string,): string[] {
  /**
   Commands found.
   */
  const commands = new Set<string>();
  for (const match of text.matchAll(/(?:execFileSync|execFile|spawnSync|spawn|execSync|exec)\(\s*(?<quote>['"`])(?<command>[^'"`$\\\n]+)\k<quote>/gu,)) {
    /**
     Command captured from the literal first argument.
     */
    const command = (match.groups
      ?.command
      ?? '').trim();
    if (/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(command,)) {
      commands.add(command,);
    }
  }
  return [...commands];
}

/**
 Extract the package-relative JavaScript or TypeScript script files a task body runs.

 @param body - expanded task body

 @param packagePath - repository-relative package path

 @returns package-relative script paths, sorted and unique
 */
function packageScriptPathsOf({
  body,
  packagePath,
}: {
  readonly body: string;
  readonly packagePath: string;
},): string[] {
  /**
   Package-relative script paths named by the body.
   */
  const paths = new Set<string>();
  for (const match of body.matchAll(/\bnode\s+(?:--?[^\s]+\s+)*(?<quote>['"]?)(?<path>[A-Za-z0-9_./-]+\.(?:ts|mts|cts|js|mjs|cjs))\k<quote>/gu,)) {
    /**
     Script path as the task body wrote it.
     */
    const rawPath = match.groups
      ?.path
      ?? '';
    /**
     Script path normalized for the repository package.
     */
    let path = rawPath.replaceAll(
      '{{config_root}}/',
      '',
    );
    if (path.startsWith('./',)) {
      path = path.slice(2,);
    }
    if ((packagePath !== '')
      && path.startsWith(`${packagePath}/`,)) {
      path = path.slice(packagePath.length + 1,);
    }
    if ((path !== '')
      && (!path.startsWith('/',))
      && (!path.startsWith('..',))) {
      paths.add(path,);
    }
  }
  for (const match of body.matchAll(/execFileSync\(\s*process\.execPath\s*,\s*\[\s*(?<quote>['"])(?<path>[^'"]+\.(?:ts|mts|cts|js|mjs|cjs))\k<quote>/gu,)) {
    /**
     Script path from an execFileSync call.
     */
    const rawPath = match.groups
      ?.path
      ?? '';
    /**
     Script path from the execFileSync call, normalized for the repository package.
     */
    let path = rawPath.replaceAll(
      '{{config_root}}/',
      '',
    );
    if (path.startsWith('./',)) {
      path = path.slice(2,);
    }
    if ((packagePath !== '')
      && path.startsWith(`${packagePath}/`,)) {
      path = path.slice(packagePath.length + 1,);
    }
    if ((path !== '')
      && (!path.startsWith('/',))
      && (!path.startsWith('..',))) {
      paths.add(path,);
    }
  }
  return [...paths].toSorted();
}

/**
 Collect literal child_process commands from the given package script files and the
 relative modules they import, staying inside the package.

 @param sourceScriptFiles - each package-relative source file's commands and imports

 @param entryPaths - package-relative script files the task runs

 @returns sorted command names
 */
function scriptCommandsReachedFrom({
  sourceScriptFiles,
  entryPaths,
}: {
  readonly sourceScriptFiles: Readonly<Record<string, {
    readonly commands: readonly string[];
    readonly imports: readonly string[];
  }>>;
  readonly entryPaths: readonly string[];
},): string[] {
  /**
   Commands reached from the entry scripts.
   */
  const commands = new Set<string>();
  /**
   Files still to visit.
   */
  const queue = [...entryPaths];
  /**
   Files already visited.
   */
  const visited = new Set<string>();
  while (queue.length > 0) {
    /**
     File being visited.
     */
    const file = queue.shift();
    if ((file === undefined) || visited.has(file,)) {
      continue;
    }
    visited.add(file,);
    /**
     Source file metadata, when the scanner recorded it.
     */
    const source = sourceScriptFiles[file];
    if (source === undefined) {
      continue;
    }
    for (const command of source.commands) {
      commands.add(command,);
    }
    for (const specifier of source.imports) {
      /**
       Import target normalized inside the package.
       */
      const base = posix.normalize(
        posix.join(
          posix.dirname(file,),
          specifier,
        ),
      );
      if (base.startsWith('..',)) {
        continue;
      }
      /**
       Extension the specifier named, empty for a directory-style specifier.
       */
      const extension = posix.extname(base,);
      /**
       Target path without its extension, for trying another extension.
       */
      const withoutExtension = extension === ''
        ? base
        : base.slice(
          0,
          -extension.length,
        );
      for (const candidate of [
        base,
        `${withoutExtension}.ts`,
        `${withoutExtension}.tsx`,
        `${withoutExtension}.mts`,
        `${withoutExtension}.cts`,
        `${withoutExtension}.js`,
        `${withoutExtension}.mjs`,
        `${withoutExtension}.cjs`,
        `${base}/index.ts`,
        `${base}/index.tsx`,
        `${base}/index.js`,
      ]) {
        if (Object.hasOwn(
          sourceScriptFiles,
          candidate,
        )) {
          queue.push(candidate,);
          break;
        }
      }
    }
  }
  return [...commands].toSorted();
}

/**
 Collect host signals from a task body and the package it belongs to.

 @param task - resolved task

 @param repo - repository task index

 @param configRoot - value of `{{config_root}}`

 @param declaredBinaries - host programs the package manifest declares

 @returns environment names, session flag, workspace reason and host binaries
 */
function hostSignalsOf({
  task,
  repo,
  configRoot,
  declaredBinaries = [],
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly configRoot: string;
  readonly declaredBinaries?: readonly string[];
},): {
  readonly extraEnvNames: string[];
  readonly session: boolean;
  readonly workspaceReason?: string;
  readonly extraBinaries: string[];
} {
  /**
   Expanded task body text.
   */
  const body = taskBodyTextOf({
    task,
    configRoot,
    rootVars: repo.rootVars,
  },);
  /**
   Raw run field text.
   */
  const rawRun = (typeof task.merged
    .run) === 'string' ? task.merged
      .run : '';
  /**
   Text searched for host names and variables.
   */
  const allText = `${body}\n${rawRun}`;
  /**
   Configured shell for this task.
   */
  const taskShell = task.merged
    .shell;
  /**
   Whether the task body is an inline TypeScript script.
   */
  const inlineTypeScript = taskShell === 'node --input-type=module-typescript -e';
  /**
   Task text searched for host programs, with comments removed.
   */
  const programText = inlineTypeScript
    ? `${stripTypeScriptComments(body,)}\n${stripTypeScriptComments(rawRun,)}`
    : `${stripShellComments(body,)}\n${stripShellComments(rawRun,)}`;
  /**
   Host programs this task can start.
   */
  const hostBinaries = new Set<string>();
  /**
   Host programs the package manifest declares for this task.
   */
  const declared = new Set(declaredBinaries,);
  for (const binary of declared) {
    hostBinaries.add(binary,);
  }
  for (const command of spawnCommandsOf(programText,)) {
    hostBinaries.add(command,);
  }
  for (const tool of KNOWN_HOST_TOOL_NAMES) {
    /**
     Match for the tool as a whole word.
     */
    const match = new RegExp(
      `(?:^|[^A-Za-z0-9_.-])${tool.replaceAll(
        '.',
        String.raw`\.`,
      )}(?:$|[^A-Za-z0-9_.-])`,
      'u'
    )
      .test(programText,);
    if (match) {
      hostBinaries.add(tool,);
    }
  }
  /**
   Package metadata for the current package.
   */
  const info = repo.packageInfo
    ?.get(task.packagePath,);
  /**
   Commands of package scripts this task runs.
   */
  const packageScriptCommands = info === undefined
    ? []
    : scriptCommandsReachedFrom({
      sourceScriptFiles: info.sourceScriptFiles,
      entryPaths: packageScriptPathsOf({
        body,
        packagePath: task.packagePath,
      },),
    },);
  for (const command of packageScriptCommands) {
    hostBinaries.add(command,);
  }
  if (hostBinaries.has('mutation-test',)) {
    hostBinaries.add('podman',);
  }
  /**
   Environment names referenced in the task body.
   */
  const envNames = new Set<string>();
  for (const name of HOST_ENV_NAMES) {
    if (new RegExp(
      `\\b${name}\\b`,
      'u'
    )
      .test(allText,)) {
      envNames.add(name,);
    }
  }
  /**
   Lowercase task name.
   */
  const nameLower = task.name
    .toLowerCase();
  /**
   Task name segments.
   */
  const nameSegments = nameLower.split(':',);
  /**
   Whether the task is a Wayland or display-session task.
   */
  const isWayland = nameLower.includes('wayland',)
    || allText.includes('WAYLAND_DISPLAY',)
    || allText.includes('XDG_SESSION_TYPE',)
    || declaresDisplayTerminal(declared,);
  /**
   Whether the task is an Android or Java Gradle task.
   */
  const isAndroid = nameLower.includes('android',)
    || task.packagePath
      .endsWith('/android-app',)
    || hostBinaries.has('adb',)
    || hostBinaries.has('emulator',)
    || hostBinaries.has('gradlew',)
    || allText.includes('ANDROID_HOME',)
    || allText.includes('gradlew',);
  /**
   Whether the task changes or reads state outside a sandbox.
   */
  const isHomeState = nameSegments.some(function isHomeSegment(segment: string,) {
    return [
      'install',
      'uninstall',
      'campaign'
    ].includes(segment,);
  },)
    || nameLower.includes('installed',)
    || nameLower.includes('since-boot',)
    || HOST_STATE_MARKERS.test(allText,);
  /**
   Whether the task reads or changes host state or starts a host process.
   */
  const isHostState = nameLower.startsWith('run:',)
    || nameSegments.some(function isStateSegment(segment: string,) {
      return [
        'publish',
        'release',
        'deploy',
        'start',
        'import',
        'push',
        'hetzner',
        'ovh',
        'live',
        'e2e'
      ].includes(segment,);
    },)
    || nameLower.includes('capture',)
    || nameLower.includes('mutation',)
    || nameLower.includes('hetzner',)
    || nameLower.includes('ovh',)
    || nameLower.includes('live',)
    || isHomeState
    || packageScriptCommands.includes('git',);
  /**
   Whether the task starts host programs outside the repository toolchain.
   */
  const isHostTool = [...hostBinaries].some(function isHostProgram(command: string,) {
    return declared.has(command,) || (!REPO_TOOLCHAIN_COMMANDS.has(command,));
  },);
  if (isWayland) {
    for (const name of HOST_SESSION_ENV_NAMES) {
      envNames.add(name,);
    }
  }
  if (isAndroid) {
    for (const name of HOST_ANDROID_ENV_NAMES) {
      envNames.add(name,);
    }
  }
  /**
   Whether the task belongs to the host-tool or host-state route.
   */
  const hostTask = isWayland || isAndroid
    || isHostState
    || isHostTool;
  if ((hostTask || packageScriptCommands.includes('git',)) && (info !== undefined)) {
    for (const name of info.envNames) {
      if (/^(?:OVH_|MVM_|HCLOUD_|HETZNER_|ANDROID_|JAVA_|XDG_|WAYLAND_|DISPLAY$|DBUS_|GRADLE_|GH_|GITHUB_|CLOUDFLARE_|USER$)/u.test(name,)) {
        envNames.add(name,);
      }
    }
  }
  if (isHomeState) {
    for (const name of [
      ...HOST_HOME_ENV_NAMES,
      'DBUS_SESSION_BUS_ADDRESS',
      'XDG_RUNTIME_DIR',
    ]) {
      envNames.add(name,);
    }
  }
  /**
   Reason to run in the workspace when this task needs host access.
   */
  const workspaceReason = packageScriptCommands.includes('git',)
    ? 'invokes git, whose repository metadata a Pants sandbox lacks'
    : (hostTask
      ? (isHostTool || isAndroid
        ? 'runs host programs or toolchains from the workspace'
        : 'reads host session variables or host state from the workspace')
      : undefined);
  return {
    extraEnvNames: [...envNames].toSorted(),
    session: hostTask,
    ...(workspaceReason === undefined ? {} : { workspaceReason, }),
    extraBinaries: [...hostBinaries]
      .filter(function hostProgram(command: string,) {
        return (command !== '')
          && (declared.has(command,) || (!REPO_TOOLCHAIN_COMMANDS.has(command,)));
      },)
      .toSorted(),
  };
}

/**
 Resolve a Pants target address back to its package path and mise task name.

 @param address - target address such as `:build` or `//package/demo:build`

 @param packagePath - package containing the owning task

 @param repo - repository task index

 @returns package path and mise task name, when the address names a task
 */
function taskReferenceOfAddress({
  address,
  packagePath,
  repo,
}: {
  readonly address: string;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): {
  readonly packagePath: string;
  readonly taskName: string;
} | undefined {
  /**
   Package path the address names.
   */
  let targetPackage = packagePath;
  /**
   Target name the address names.
   */
  let target = address;
  if (address.startsWith('//',)) {
    /**
     Address after the repository marker.
     */
    const rest = address.slice(2,);
    /**
     Colon separating package path and target name.
     */
    const colon = rest.indexOf(':',);
    if (colon === (-1)) {
      return undefined;
    }
    targetPackage = rest.slice(
      0,
      colon,
    );
    target = rest.slice(colon + 1,);
  }
  else if (address.startsWith(':',)) {
    target = address.slice(1,);
  }
  else {
    return undefined;
  }
  /**
   Task names of the target package.
   */
  const names = repo.namesByPackage
    .get(targetPackage,);
  if (names === undefined) {
    return undefined;
  }
  for (const taskName of names) {
    if (targetName(taskName,) === target) {
      return {
        packagePath: targetPackage,
        taskName,
      };
    }
  }
  return undefined;
}

/**
 Plan a `mise run <target> -- <fixed args>` body as a Pants invocation of the
 target with those arguments appended.

 @param reference - target task reference

 @param forwardedWords - fixed arguments after `--`

 @param task - owning task

 @param repo - repository task index

 @param planningStack - tasks already being planned, to refuse cycles

 @returns plan, or an unsupported reason
 */
function planForwardedInvocation({
  reference,
  forwardedWords,
  task,
  repo,
  planningStack,
}: {
  readonly reference: string;
  readonly forwardedWords: readonly string[];
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly planningStack: ReadonlySet<string>;
},): TaskPlan | string {
  /**
   Referenced task's package path and raw name.
   */
  const targetRef = rawTaskReference({
    reference,
    packagePath: task.packagePath,
    repo,
  },);
  if (!targetRef.found) {
    return `mise run names missing task ${reference}`;
  }
  /**
   Target task and its package config environment.
   */
  const lookup = repo.taskFor?.({
    packagePath: targetRef.packagePath,
    taskName: targetRef.taskName,
  },);
  if ((lookup === undefined) || (!lookup.found)) {
    return `mise run names missing task ${reference}`;
  }
  /**
   Planning key of the referenced task.
   */
  const key = `${targetRef.packagePath}\0${targetRef.taskName}`;
  if (planningStack.has(key,)) {
    return `mise run references ${reference} in a planning cycle`;
  }
  /**
   Plan of the referenced task.
   */
  const targetPlan = planTask({
    task: lookup.task,
    repo,
    configEnv: lookup.configEnv,
    planningStack: new Set([
      ...planningStack,
      key,
    ],),
  },);
  if (targetPlan.kind === 'unsupported') {
    return `mise run names task ${reference} that cannot run under Pants: ${targetPlan.reason ?? 'unsupported'}`;
  }
  /**
   Environment names the forwarding task declares for itself.
   */
  const declaredEnvNames = repo.packageInfo
    ?.get(task.packagePath,)
    ?.taskPlacements[task.name]
    ?.env
    ?? [];
  /**
   Plan fields shared by every forwarded shape.
   */
  const common = {
    ...targetPlan,
    workdir: absoluteRepoWorkdir({
      packagePath: targetRef.packagePath,
      workdir: targetPlan.workdir,
    },),
    extraEnv: { ...targetPlan.extraEnv, },
    extraEnvNames: [...new Set([
      ...(targetPlan.extraEnvNames ?? []),
      ...declaredEnvNames,
    ],)].toSorted(),
    workspaceReason: `runs ${reference} with fixed forwarded arguments, so it reads that task from the checkout`,
    extraInvalidationPackages: [...new Set([
      ...(targetPlan.extraInvalidationPackages ?? []),
      targetRef.packagePath,
    ],)],
  };
  if (targetPlan.kind === 'argv') {
    return {
      ...common,
      argv: [
        ...(targetPlan.argv ?? []),
        ...forwardedWords,
      ],
    };
  }
  if (targetPlan.kind === 'node-inline') {
    /**
     Inline Node arguments of the referenced task.
     */
    const args = targetPlan.args ?? [];
    if ((args.length >= 3) && (forwardedWords.length > 0)) {
      return {
        ...common,
        args: [
          ...args.slice(
            0,
            2,
          ),
          `${args[2] ?? ''} ${shellJoin(forwardedWords,)}`,
          ...args.slice(3,),
        ],
      };
    }
    return {
      ...common,
      args: [
        ...args,
        ...forwardedWords,
      ],
    };
  }
  return `mise run forwards arguments to ${reference}, whose ${targetPlan.kind} plan cannot receive them`;
}

/**
 Decide how one task maps onto Pants.

 @param task - resolved task

 @param repo - repository task index

 @param configEnv - package-level `[env]` table

 @param planningStack - tasks already being planned, for forwarded references

 @returns plan

 @example
 ```ts
 planTask({ task: task, repo: repo, configEnv: {}, },);
 ```
 */
export function planTask({
  task,
  repo,
  configEnv = {},
  planningStack = new Set<string>(),
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly configEnv?: TomlTable;
  readonly planningStack?: ReadonlySet<string>;
},): TaskPlan {
  /**
   This task's planning key, added before any forwarded recursion.
   */
  const stack = new Set([
    ...planningStack,
    `${task.packagePath}\0${task.name}`,
  ],);
  /**
   Placement the package manifest declares for this task, when it declares one.
   */
  const declaredPlacement = repo.packageInfo
    ?.get(task.packagePath,)
    ?.taskPlacements[task.name];
  /**
   Target tags for this task from its name, plus any declared manual tag.
   */
  const planTags = [...new Set([
    ...tagsForTask(task.name,),
    ...(declaredPlacement?.manual === true ? ['manual',] : []),
  ],)];
  /**
   Whether the task is a watch task.
   */
  const watchTask = task.name
    .startsWith('watch:',);
  /**
   Timeout the task itself declares, when it declares one.
   */
  const timeoutOverride = task.merged
    .timeout;
  /**
   Settings value computed for this task.
   */
  const settings = settingsOf({
    ...task,
    merged: {
      ...task.merged,
      __configEnv: expandEnv({
        table: configEnv,
        vars: task.vars,
        configRoot: task.packagePath === '' ? '.' : task.packagePath,
      },),
    },
  },);
  if ('error' in settings) {
    return {
      kind: 'unsupported',
      reason: settings.error,
      workdir: '.',
      timeout: watchTask && (timeoutOverride === undefined)
        ? DEFAULT_WATCH_TIMEOUT_SECONDS
        : 900,
      extraEnv: {},
      writer: isWriterTask({
        task,
        declaredOutputs: declaredPlacement?.outputs ?? [],
      },),
      usage: task.merged
        .usage
        !== undefined,
      watch: watchTask,
      outputs: [],
      tags: planTags,
    };
  }
  /**
   LocalNames value computed for this task.
   */
  const localNames = [...repo.namesByPackage
    .get(task.packagePath,)
    ?? []];
  /**
   ConfigRoot value computed for this task.
   */
  const configRoot = runConfigRootOf({
    packagePath: task.packagePath,
    workdir: settings.workdir,
  },);
  /**
   Host signals for this task.
   */
  const hostSignals = hostSignalsOf({
    task,
    repo,
    configRoot,
    declaredBinaries: declaredPlacement?.binaries ?? [],
  },);
  /**
   Workspace reason from host signals, then from a declared workspace placement.
   */
  const workspaceReason = hostSignals.workspaceReason
    ?? (declaredPlacement?.workspace === true
      ? 'package declares this task runs in the workspace'
      : undefined);
  /**
   Base value computed for this task.
   */
  const base = {
    ...settings,
    timeout: watchTask && (timeoutOverride === undefined)
      ? DEFAULT_WATCH_TIMEOUT_SECONDS
      : settings.timeout,
    writer: isWriterTask({
      task,
      declaredOutputs: declaredPlacement?.outputs ?? [],
    },),
    usage: task.merged
      .usage
      !== undefined,
    watch: watchTask,
    outputs: [] as string[],
    extraEnvNames: [...new Set([
      ...hostSignals.extraEnvNames,
      ...(declaredPlacement?.env ?? []),
    ],)].toSorted(),
    session: hostSignals.session || (declaredPlacement?.session === true),
    ...(workspaceReason === undefined ? {} : { workspaceReason, }),
    extraBinaries: hostSignals.extraBinaries,
    tags: planTags,
  };
  /**
   Build the unsupported plan for this task with the given reason.

   @param reason - sentence saying why the task cannot be expressed

   @returns an unsupported plan carrying the reason
   */
  function unsupported(reason: string,): TaskPlan { return {
    ...base,
    kind: 'unsupported',
    reason,
  }; }
  /**
   Plan the task a step address names, with a cycle guard.

   @param address - Pants target address of the step

   @returns planned target, when the address names a task
   */
  function planForAddress(address: string,): TaskPlan | undefined {
    if (repo.taskFor === undefined) {
      return undefined;
    }
    /**
     Package and task the address names.
     */
    const reference = taskReferenceOfAddress({
      address,
      packagePath: task.packagePath,
      repo,
    },);
    if (reference === undefined) {
      return undefined;
    }
    /**
     Planning key of the referenced task.
     */
    const key = `${reference.packagePath}\0${reference.taskName}`;
    if (stack.has(key,)) {
      return undefined;
    }
    /**
     Looked-up task and its config environment.
     */
    const lookup = repo.taskFor({
      packagePath: reference.packagePath,
      taskName: reference.taskName,
    },);
    if (!lookup.found) {
      return undefined;
    }
    return planTask({
      task: lookup.task,
      repo,
      configEnv: lookup.configEnv,
      planningStack: stack,
    },);
  }
  /**
   Build a sequence plan, giving it session scope when any step starts a
   privileged host program.

   @param steps - ordered sequence steps

   @returns the sequence plan
   */
  function sequencePlan(steps: readonly SequenceStep[],): TaskPlan {
    /**
     Whether the sequence needs session cache scope.
     */
    let session = base.session;
    /**
     Whether any step writes the checkout or declares an output there.
     */
    let writer = base.writer;
    /**
     Workspace reason inherited from a privileged step, when the task has none.
     */
    let sequenceWorkspaceReason = base.workspaceReason;
    for (const step of steps) {
      /**
       Plan of the step, when the step carries one.
       */
      const stepPlan = step.plan;
      if ((step.kind === 'plan') && (stepPlan !== undefined)) {
        if (stepPlan.session === true) {
          session = true;
        }
        if (stepPlan.writer) {
          writer = true;
        }
        sequenceWorkspaceReason ??= stepPlan
          .workspaceReason;
        continue;
      }
      /**
       Executable word of an argv or inline Node step.
       */
      const command = step.argv?.[0];
      if ((command !== undefined) && (command !== '')
        && (!REPO_TOOLCHAIN_COMMANDS.has(command,))) {
        session = true;
        sequenceWorkspaceReason ??= 'runs host programs or toolchains from the workspace';
        continue;
      }
      if ((step.kind === 'task') && (step.address !== undefined)) {
        /**
         Plan of the referenced task, when it resolves.
         */
        const childPlan = planForAddress(step.address,);
        if (childPlan?.session === true) {
          session = true;
          sequenceWorkspaceReason ??= childPlan.workspaceReason;
        }
        if (childPlan?.writer === true) {
          writer = true;
        }
        continue;
      }
      if ((step.kind === 'fanout') && (step.address !== undefined)) {
        for (const address of step.address
          .split(' ',)) {
          if (address === '') {
            continue;
          }
          /**
           Plan of one fanout child task, when it resolves.
           */
          const childPlan = planForAddress(address,);
          if (childPlan?.session === true) {
            session = true;
            sequenceWorkspaceReason ??= childPlan.workspaceReason;
          }
          if (childPlan?.writer === true) {
            writer = true;
          }
        }
      }
    }
    return {
      ...base,
      writer,
      ...(sequenceWorkspaceReason === undefined ? {} : { workspaceReason: sequenceWorkspaceReason, }),
      session,
      kind: 'sequence',
      steps,
    };
  }
  /**
   Whether the package manifest names dist as a published folder.
   */
  const packageBuildsDist = packageBuildsDistFor({
    repo,
    packagePath: task.packagePath,
  },);
  /**
   Anonymous value computed for this task.
   */
  const {merged} = task;
  if (merged.run === undefined) {
    /**
     Depends value computed for this task.
     */
    const depends = Array.isArray(merged.depends,)
      ? merged.depends
        .filter(function isStringItem(item: unknown,): item is string {
          return (typeof item) === 'string';
        },)
      : [];
    /**
     Steps value computed for this task.
     */
    const steps: SequenceStep[] = [];
    for (const dep of depends) {
      /**
       Address value computed for this task.
       */
      const address = resolveAddress({
        reference: dep,
        packagePath: task.packagePath,
        repo,
      },);
      if (address === null) {
        return unsupported(`depends on unknown task ${dep}, which Pants cannot follow`,);
      }
      steps.push({
        kind: 'task',
        address,
      },);
    }
    if (steps.length === 0) {
      return unsupported('task has no run body and no depends entry, so no target work exists',);
    }
    return sequencePlan(steps,);
  }
  if ((merged.shell !== undefined)
    && (merged.shell !== 'node --input-type=module-typescript -e')) {
    return unsupported(`shell "${String(merged.shell)}" is shell text Pants cannot run as argv`,);
  }
  /**
   Anonymous value computed for this task.
   */
  const {run} = merged;
  if (Array.isArray(run,)) {
    /**
     Steps value computed for this task.
     */
    const steps: SequenceStep[] = [];
    for (const item of run) {
      if ((typeof item) === 'string') {
        if (item.includes('{{vars.fanout_packages}}',)) {
          /**
           Suffix value computed for this task.
           */
          const suffix = suffixForFanout({
            task,
            repo,
          },);
          /**
           Children value computed for this task.
           */
          const children = fanoutPackages({
            suffix,
            repo,
          },);
          if (children.length === 0) {
            return unsupported(`repository-wide fanout finds no package task ${suffix}`,);
          }
          steps.push({
            kind: 'fanout',
            address: children.join(' ',),
          },);
          continue;
        }
        /**
         Parsed value computed for this task.
         */
        const parsed = classifyRunString({
          raw: item,
          task,
          repo,
          localNames,
          configRoot,
          base,
          planningStack: stack,
        },);
        if ((typeof parsed) === 'string') {
          return unsupported(parsed,);
        }
        steps.push(parsed,);
        continue;
      }
      if (((typeof item) === 'object') && (item !== null)) {
        /**
         TasksField value computed for this task.
         */
        const tasksField = (item as TomlTable).tasks;
        if (!Array.isArray(tasksField,)) {
          return unsupported('run array object has no tasks list',);
        }
        for (const entry of tasksField) {
          if ((typeof entry) !== 'string') {
            return unsupported('run array tasks list has a non-string entry',);
          }
          /**
           Addresses value computed for this task.
           */
          const addresses = expandWildcard({
            reference: entry,
            packagePath: task.packagePath,
            repo,
          },);
          if (addresses.length === 0) {
            return unsupported(`run array names missing task ${entry}`,);
          }
          for (const address of addresses) {
            steps.push({
              kind: 'task',
              address,
            },);
          }
        }
        continue;
      }
      return unsupported('run array item is neither a command string nor a tasks object',);
    }
    return sequencePlan(steps,);
  }
  if ((typeof run) !== 'string') {
    return unsupported('run is neither a string nor an array',);
  }
  if (run.includes('{{vars.fanout_packages}}',)) {
    /**
     Suffix value computed for this task.
     */
    const suffix = suffixForFanout({
      task,
      repo,
    },);
    /**
     Children value computed for this task.
     */
    const children = fanoutPackages({
      suffix,
      repo,
    },);
    if (children.length === 0) {
      return unsupported(`repository-wide fanout finds no package task ${suffix}`,);
    }
    return {
      ...base,
      kind: 'fanout',
      children,
    };
  }
  if (run.includes('{{vars.fanout}}',)) {
    /**
     Children value computed for this task.
     */
    const children = directFanoutChildren({
      taskName: task.name,
      names: localNames,
    },);
    if (children.length === 0) {
      return unsupported('fanout task has no direct child task',);
    }
    return {
      ...base,
      kind: 'fanout',
      children,
    };
  }
  /**
   Expanded value computed for this task.
   */
  const expanded = expandTemplate({
    text: run,
    vars: task.vars,
    configRoot,
  },);
  if (expanded === null) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(run,)?.[0] ?? '{{...}}';
    return unsupported(`placeholder ${placeholder} is not a build-time variable Pants can expand`,);
  }
  /**
   Body after replacing mise usage placeholders with environment expansions.
   */
  const usageExpanded = expandUsagePlaceholders(expanded,);
  if (usageExpanded.text
    .includes('{{',)) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(usageExpanded.text,)?.[0] ?? '{{...}}';
    return unsupported(`placeholder ${placeholder} is not a build-time variable Pants can expand`,);
  }
  if (merged.shell === 'node --input-type=module-typescript -e') {
    /**
     Body value computed for this task.
     */
    const body = usageExpanded.text
      .replace(
      /\n+$/u,
      '',
      );
    /**
     Outputs value computed for this task.
     */
    const outputs = task.name
      .includes('build',)
      && (body.includes('rolldown',) || packageBuildsDist) ? ['dist'] : [];
    return {
      ...base,
      kind: 'node-inline',
      args: [
        '--input-type=module-typescript',
        '-e',
        body,
      ],
      outputs,
    };
  }
  /**
   Trimmed value computed for this task.
   */
  const trimmed = usageExpanded.text
    .trim();
  /**
   MiseWords value computed for this task.
   */
  const miseWords = simpleArgv(trimmed,);
  /**
   Environment assignments written before the task invocation.
   */
  const leadingAssignments: Record<string, string> = {};
  /**
   Words left after the leading environment assignments.
   */
  let invocationWords: string[] | null = miseWords;
  if (miseWords !== null) {
    /**
     Index of the first word that is not an assignment.
     */
    let index = 0;
    while (index < miseWords.length) {
      /**
       Current argument word.
       */
      const word = miseWords[index];
      if (word === undefined) {
        break;
      }
      /**
       Leading `NAME=VALUE` assignment.
       */
      const assignment = /^(?<name>[A-Za-z_][A-Za-z0-9_]*)=(?<value>.*)$/su.exec(word,);
      if (assignment === null) {
        break;
      }
      /**
       Named groups of the assignment match.
       */
      const groups = assignment.groups;
      /**
       Name of the assigned variable.
       */
      const name = groups?.name;
      /**
       Value assigned to the variable.
       */
      const value = groups?.value;
      if ((name !== undefined) && (value !== undefined)) {
        leadingAssignments[name] = value;
      }
      index += 1;
    }
    if (index > 0) {
      invocationWords = miseWords.slice(index,);
    }
  }
  /**
   Whether the command assigns environment variables before invoking a task.
   */
  /**
   Names of the leading environment assignments.
   */
  const leadingAssignmentNames = Object.keys(leadingAssignments,);
  /**
   Whether the command assigns environment variables before invoking a task.
   */
  const hasLeadingAssignments = leadingAssignmentNames.length > 0;
  if ((invocationWords !== null) && (invocationWords[0] === 'mise')
    && (invocationWords[1] === 'run')) {
    /**
     Target value computed for this task.
     */
    const target = invocationWords[2];
    if (target === undefined) {
      return unsupported('mise run names no task',);
    }
    /**
     Position of the `--` separator before forwarded arguments.
     */
    const separator = invocationWords.indexOf(
      '--',
      3,
    );
    /**
     Arguments forwarded after the target task name.
     */
    const forwardedWords = separator === (-1)
      ? invocationWords.slice(3,)
      : [
        ...invocationWords.slice(
          3,
          separator,
        ),
        ...invocationWords.slice(separator + 1,),
      ];
    if (forwardedWords.length > 0) {
      /**
       Planned invocation of the referenced task with the fixed arguments.
       */
      const planned = planForwardedInvocation({
        reference: target,
        forwardedWords,
        task,
        repo,
        planningStack: stack,
      },);
      if ((typeof planned) === 'string') {
        return unsupported(planned,);
      }
      return hasLeadingAssignments
        ? {
          ...planned,
          extraEnv: {
            ...planned.extraEnv,
            ...leadingAssignments,
          },
        }
        : planned;
    }
    /**
     Address value computed for this task.
     */
    const address = resolveAddress({
      reference: target,
      packagePath: task.packagePath,
      repo,
    },);
    if (address === null) {
      return unsupported(`mise run names missing task ${target}`,);
    }
    if (hasLeadingAssignments) {
      /**
       Whether the address names a task of this package.
       */
      const localAddress = address.startsWith(':',)
        || address.startsWith(`//${task.packagePath}:`,);
      /**
       Referenced task's own plan, when it is one inline target.
       */
      const targetPlan = localAddress
        ? planForAddress(address,)
        : undefined;
      if ((targetPlan !== undefined)
        && ((targetPlan.kind === 'argv') || (targetPlan.kind === 'node-inline'))) {
        return {
          ...targetPlan,
          extraEnv: {
            ...targetPlan.extraEnv,
            ...leadingAssignments,
          },
          tags: [...new Set([
            ...(targetPlan.tags ?? []),
            ...planTags,
          ],)],
        };
      }
      return unsupported('an environment assignment before another task cannot pass through a Pants dependency',);
    }
    return sequencePlan([{
      kind: 'task',
      address,
    },],);
  }
  /**
   BareTask value computed for this task.
   */
  const bareTask = localNames.includes(trimmed,);
  if (bareTask) {
    return sequencePlan([{
      kind: 'task',
      address: `:${targetName(trimmed,)}`,
    },],);
  }
  /**
   Argv value computed for this task.
   */
  const argv = simpleArgv(trimmed,) ?? forwardedUsageArgv(trimmed,);
  if ((argv === null) || (usageExpanded.names
    .length
    > 0)) {
    return shellCommandPlan({
      command: trimmed,
      base,
      extraNames: usageExpanded.names,
    },);
  }
  /**
   First value computed for this task.
   */
  const first = argv[0];
  if ((first !== undefined) && (first.startsWith('./',) || first.startsWith('/',)
    || first.startsWith('../',))) {
    return shellCommandPlan({
      command: trimmed,
      base,
    },);
  }
  /**
   Command value computed for this task.
   */
  const command = commandOf({
    argv,
    base,
    taskName: task.name,
    packageBuildsDist,
  },);
  if ((typeof command) === 'string') {
    return unsupported(command,);
  }
  return command;
}

/**
 Choose the target suffix a repository-wide fanout uses.

 @param task - fanout task

 @param repo - repository task index

 @returns task name suffix
 */
function suffixForFanout({
  task,
  repo,
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
},): string {
  repo;
  /**
   Anonymous value computed for this task.
   */
  const {env} = task.merged;
  if (((typeof env) === 'object') && (env !== null)) {
    /**
     FanoutTask value computed for this task.
     */
    const fanoutTask = (env as TomlTable).FANOUT_TASK;
    if ((typeof fanoutTask) === 'string') {
      return fanoutTask;
    }
  }
  return task.name;
}

/**
 List package target addresses whose task suffix matches a root fanout.

 @param suffix - task name suffix

 @param repo - repository task index

 @returns target addresses

 @example
 ```ts
 fanoutPackages({ suffix: 'build', repo: repo, },);
 ```
 */
export function fanoutPackages({
  suffix,
  repo,
}: {
  readonly suffix: string;
  readonly repo: RepositoryTasks;
},): string[] {
  /**
   Out value computed for this task.
   */
  const out: string[] = [];
  for (const packagePath of repo.packages) {
    if (repo.namesByPackage
      .get(packagePath,)
      ?.has(suffix,)) {
      out.push(`//${packagePath}:${targetName(suffix,)}`,);
    }
  }
  return out;
}

/**
 Classify a string item of a run array as a task reference or command.

 @param raw - raw array entry

 @param task - owning task

 @param repo - repository task index

 @param localNames - sibling task names

 @param configRoot - value of `{{config_root}}`

 @param base - shared plan fields of the owning task

 @param planningStack - tasks already being planned, to refuse cycles

 @returns sequence step, or an unsupported reason
 */
function classifyRunString({
  raw,
  task,
  repo,
  localNames,
  configRoot,
  base,
  planningStack,
}: {
  readonly raw: string;
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly localNames: readonly string[];
  readonly configRoot: string;
  readonly base: PlanBase;
  readonly planningStack: ReadonlySet<string>;
},): SequenceStep | string {
  if (raw.includes('{{vars.fanout}}',)) {
    /**
     Children value computed for this task.
     */
    const children = directFanoutChildren({
      taskName: task.name,
      names: localNames,
    },);
    if (children.length === 0) {
      return 'fanout task has no direct child task';
    }
    /**
     OnlyChild value computed for this task.
     */
    const onlyChild = children[0];
    if ((children.length === 1) && (onlyChild !== undefined)) {
      return {
        kind: 'task',
        address: `:${targetName(onlyChild,)}`,
      };
    }
    return {
      kind: 'fanout',
      address: children.map(function childAddress(child: string,) {
        return `:${targetName(child,)}`;
      },)
        .join(' ',),
    };
  }
  /**
   Expanded value computed for this task.
   */
  const expanded = expandTemplate({
    text: raw.trim(),
    vars: task.vars,
    configRoot,
  },);
  if (expanded === null) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(raw,)?.[0] ?? '{{...}}';
    return `placeholder ${placeholder} is not a build-time variable Pants can expand`;
  }
  /**
   Body after replacing mise usage placeholders with environment expansions.
   */
  const usageExpanded = expandUsagePlaceholders(expanded,);
  if (usageExpanded.text
    .includes('{{',)) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(usageExpanded.text,)?.[0] ?? '{{...}}';
    return `placeholder ${placeholder} is not a build-time variable Pants can expand`;
  }
  /**
   Body with usage placeholders expanded.
   */
  const body = usageExpanded.text;
  if (body.includes('mise run ',)) {
    /**
     Words value computed for this task.
     */
    const words = simpleArgv(body,);
    if ((words !== null) && (words[0] === 'mise')
      && (words[1] === 'run')) {
      /**
       Target value computed for this task.
       */
      const target = words[2];
      if (target === undefined) {
        return 'mise run names no task';
      }
      /**
       Position of the `--` separator before forwarded arguments.
       */
      const separator = words.indexOf(
        '--',
        3,
      );
      /**
       Arguments forwarded after the target task name.
       */
      const forwardedWords = separator === (-1)
        ? words.slice(3,)
        : [
          ...words.slice(
            3,
            separator,
          ),
          ...words.slice(separator + 1,),
        ];
      if (forwardedWords.length > 0) {
        /**
         Planned invocation of the referenced task with the fixed arguments.
         */
        const planned = planForwardedInvocation({
          reference: target,
          forwardedWords,
          task,
          repo,
          planningStack,
        },);
        if ((typeof planned) === 'string') {
          return planned;
        }
        return {
          kind: 'plan',
          plan: planned,
        };
      }
      /**
       Address value computed for this task.
       */
      const address = resolveAddress({
        reference: target,
        packagePath: task.packagePath,
        repo,
      },);
      if (address === null) {
        return `mise run names missing task ${target}`;
      }
      return {
        kind: 'task',
        address,
      };
    }
  }
  if (localNames.includes(body,)) {
    return {
      kind: 'task',
      address: `:${targetName(body,)}`,
    };
  }
  /**
   Argv value computed for this task.
   */
  const argv = simpleArgv(body,);
  if ((argv === null) || (usageExpanded.names
    .length
    > 0)) {
    return {
      kind: 'plan',
      plan: shellCommandPlan({
        command: body,
        base,
        extraNames: usageExpanded.names,
      },),
    };
  }
  /**
   First value computed for this task.
   */
  const first = argv[0];
  if ((first !== undefined) && (first.startsWith('./',) || first.startsWith('/',)
    || first.startsWith('../',))) {
    return {
      kind: 'plan',
      plan: shellCommandPlan({
        command: body,
        base,
      },),
    };
  }
  /**
   Classified value computed for this task.
   */
  const classified = commandOf({
    argv,
    base,
    taskName: task.name,
    packageBuildsDist: packageBuildsDistFor({
      repo,
      packagePath: task.packagePath,
    },),
  },);
  if ((typeof classified) === 'string') {
    return classified;
  }
  return {
    kind: 'argv',
    argv: classified.argv ?? [],
  };
}

/**
 Validate an argv command and return a leaf plan or a reason.

 @param argv - executable words

 @param base - shared plan fields

 @returns argv/node-inline plan or unsupported reason
 */
function commandOf({
  argv,
  base,
  taskName,
  packageBuildsDist,
}: {
  readonly argv: readonly string[];
  readonly base: Omit<TaskPlan, 'kind' | 'argv' | 'args'>;
  readonly taskName: string;
  readonly packageBuildsDist: boolean;
},): TaskPlan | string {
  if (argv.length === 0) {
    return 'command is empty';
  }
  /**
   First value computed for this task.
   */
  const first = argv[0];
  if (first === undefined) {
    return 'command is empty';
  }
  if (first.startsWith('./',) || first.startsWith('/',)
    || first.startsWith('../',)) {
    return `relative command ${first} is built at run time and cannot be a Pants system_binary`;
  }
  /**
   Assignment value computed for this task.
   */
  const assignment = /^[A-Za-z_][A-Za-z0-9_]*=.*/u.exec(first,);
  if (assignment !== null) {
    return 'an environment assignment before another task cannot pass through a Pants dependency';
  }
  if (!/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(first,)) {
    return `command ${first} is not a plain executable name Pants can resolve`;
  }
  /**
   Outputs value computed for this task.
   */
  const outputs = outputsFor({
    argv,
    taskName,
    packageBuildsDist,
  },);
  if ((first === 'node') && (argv[1] === '--input-type=module-typescript')
    && (argv[2] === '-e')) {
    return {
      ...base,
      kind: 'node-inline',
      args: argv.slice(1,),
      outputs,
    };
  }
  return {
    ...base,
    kind: 'argv',
    argv,
    outputs,
  };
}

/**
 Whether package.json for one package names dist as a published folder.

 @param repo - repository task index

 @param packagePath - repository-relative package path

 @returns true when the package's manifest publishes dist
 */
function packageBuildsDistFor({
  repo,
  packagePath,
}: {
  readonly repo: RepositoryTasks;
  readonly packagePath: string;
},): boolean {
  /**
   Package metadata by repository-relative path.
   */
  const infos = repo.packageInfo;
  if (infos === undefined) {
    return false;
  }
  /**
   The package's metadata.
   */
  const info = infos.get(packagePath,);
  if (info === undefined) {
    return false;
  }
  return info.buildsDist;
}

/**
 Infer output directories from a leaf command for sandbox capture.

 @param argv - executable words

 @param taskName - owning task name

 @param packageBuildsDist - whether the package manifest names dist

 @returns output directories

 @example
 ```ts
 outputsFor({ argv: ['rolldown', '--config', 'rolldown.node.config.ts'], taskName: 'build', packageBuildsDist: false, },);
 ```
 */
function outputsFor({
  argv,
  taskName,
  packageBuildsDist,
}: {
  readonly argv: readonly string[];
  readonly taskName: string;
  readonly packageBuildsDist: boolean;
},): string[] {
  /**
   Command value computed for this task.
   */
  const command = argv[0];
  if ((command === 'rolldown') && (!argv.includes('--watch',))) {
    return ['dist',];
  }
  if ((command === 'node') && taskName.startsWith('build',)
    && packageBuildsDist) {
    return ['dist',];
  }
  return [];
}

//endregion Classification
