/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// fixtures and toolchains for inspect-language-toolchain.
import {
  notes,
  script
} from './inspect-language-toolchain.fixture-texts.ts';
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import {
  offsetOf,
  write
} from './inspect-language-toolchain.fixture-writers.ts';
import {
  join,
  resolve
} from 'node:path';
import { homedir } from 'node:os';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  stat,
  symlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { spawnProcess } from './async-child-process.ts';

/**
 Assert the bin lookup JSON answer.

 @param value - The parsed lookup JSON.

 @returns Whether the value matches the shape.

 @internal
 */
function assertBinAnswer(value: unknown): value is {
  readonly exposureDir: string;
  readonly pathDirs: readonly string[];
  readonly bins: Record<string, string>
} {
  return isJsonObject(value) && Array.isArray(value.pathDirs)
    && isJsonObject(value.bins);
}
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The mode of the private agent scratch root.
 */
const PRIVATE_AGENT_SCRATCH_MODE = 0o700;
/**
 The EXECUTABLE_FILE_MODE value used by this script.
 */
const EXECUTABLE_FILE_MODE = 0o755;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_40 value used by this script.
 */
export const VALUE_40 = 40;
/**
 The VALUE_300 value used by this script.
 */
export const VALUE_300 = 300;

/**
 The binary value.
 */
export const binary: string = resolve('target/debug/ide-language-inspect');
/**
 The private agent scratch root: its ancestors may hold other sessions' toolchain files, so the project without the
 toolchain lives below the system temporary directory instead (the sandbox binds a project below /tmp again).
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: PRIVATE_AGENT_SCRATCH_MODE,
  },
);
await chmod(
  privateRoot,
  PRIVATE_AGENT_SCRATCH_MODE,
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The base value.
 */
export const base: string = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-language-toolchain-'
  ))),
));
/**
 The outside value.
 */
/**
 The parent directory for projects placed outside the toolchain root.
 */
const outsideRoot = join(
  import.meta.dirname,
  '../../../..',
  'node_modules',
  '.monochromatic',
  'ide-language-toolchain'
);
(await mkdir(
  outsideRoot,
  { recursive: true }
));
/**
 The outside value.
 */
export const outside: string = (await realpath(
  (await mkdtemp(join(
    outsideRoot,
    'ide-language-toolchain-'
  ))),
));
/**
 The results value.
 */
export const results: string = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`LANGUAGE_TOOLCHAIN_ARTIFACT=${  base}`);


/**
 The worktree's own toolchain layout. This file lives at package/ide/app/bin, so the repository root is four
 directories up.
 */
const repoRoot = resolve(
  import.meta.dirname,
  '../../../..'
);
/**
 The names value.
 */
export const names: {
  plan: string;
  lock: string;
  program: string;
  command: string;
  install: string
} = {
  plan: 'chromapm.plan.jsonc',
  lock: 'chromapm.lock.json',
  program: 'chromapm',
  command: 'chromapm bin --json',
  install: 'pants --no-pantsd run //:chromapm.install'
};
/**
 The worktree's own program link and the pinned answer of the repository: where its provisioned tools are. The lookup is
 run by the link path itself, as the IDE does, because the launcher behind the link learns the tree from the path it was
 started under.
 */
const programGiven = join(
  repoRoot,
  '.cache/chromapm-bin',
  names.program
);
if (!(await pathExists(programGiven))) throw new Error(`This check needs the installed ${  names.program
   } link at ${
   programGiven
   }; run \`${
   names.install
   }\` first`);
/**
 The plan text value.
 */
const planText = (await readFile(
  join(
    repoRoot,
    names.plan
  ),
  'utf8'
));
/**
 The answerOf function.

 @param program - The program argument.

 @returns The answerOf result.
 */
async function answerOf(program: string): Promise<{
  readonly exposureDir: string;
  readonly pathDirs: readonly string[];
  readonly bins: Record<string, string>
}> {
  /**
   The run value.
   */
  const run = (await spawnProcess({
    program,
    args: [
      'bin',
      '--json'
    ],
    options: {
      encoding: 'utf8',
      cwd: repoRoot
    }
  }));
  if (run.status !== 0) throw new Error(`the bin lookup failed: ${  run.stderr || run.stdout}`);
  return parseJsonAs({
    text: run.stdout,
    guard: assertBinAnswer
  });
}
/**
 The provisioned value.
 */
const provisioned = (await answerOf(programGiven))
  .bins;
/**
 The wanted value.
 */
export const wanted: string[] = [
  'node',
  'taplo',
  'marksman',
  'bash-language-server'
];
for (const name of wanted) {
  if ((provisioned[name] ?? '') === '') throw new Error(`the provisioned toolchain has no ${  name
     }; run \`${
     names.install
     }\` first; this check never installs anything`);
}

/**
 What the desktop launcher has: the PATH line of the systemd user session, read for that line only.
 */
export const sessionPath: string = await (async function valueCallback(): Promise<string> {
  /**
   The shown value.
   */
  const shown = (await spawnProcess({
    program: 'systemctl',
    args: [
      '--user',
      'show-environment'
    ],
    options: { encoding: 'utf8' }
  }));
  /**
   The line value.
   */
  const line = (shown.stdout ?? '').split('\n')
    .find(function findText(text) { return text.startsWith('PATH='); });
  /**
   The found value.
   */
  const found = line !== undefined ? line.slice('PATH='.length) : process.env
    .PATH;
  if (found === undefined) throw new Error('Neither the systemd user session nor this process has a PATH');
  return found;
})();
console.log(`launcher-like PATH entries: ${
   sessionPath.split(':')
     .length}`);

/**
 The data toml value.
 */
const dataToml = [
  '[package]',
  'name = "example"',
  'version = "0.1.0"',
  ''
].join('\n');

/**
 A disposable toolchain worktree: the plan, the link (or a fixture program in its place), and the
 tool links of one exposure directory, plus the sample files the servers need.
 */
async function worktree({
  root,
  tools = wanted,
  program
}: {
  readonly root: string;
  readonly tools?: readonly string[];
  readonly program?: { readonly text: string }
}): Promise< void > {
  (await write({
    root,
    relative: names.plan,
    text: planText
  }));
  (await mkdir(
    join(
      root,
      '.cache/chromapm-bin'
    ),
    { recursive: true }
  ));
  for (const name of tools) {
    /**
     The target value.
     */
    const target = provisioned[name];
    if (target === undefined) throw new Error(`the provisioned toolchain has no ${  name}`);
    (await symlink(
      target,
      join(
        root,
        '.cache/chromapm-bin',
        name
      )
    ));
  }
  /**
   The link value.
   */
  const link = join(
    root,
    '.cache/chromapm-bin',
    names.program
  );
  if (program === undefined) (await symlink(
    programGiven,
    link
  ));
  else {
    // A fixture program replaces the real one: it fails or hangs the way a damaged toolchain would.
    (await writeFile(
      link,
      program.text
    ));
    (await chmod(
      link,
      EXECUTABLE_FILE_MODE
    ));
  }
  (await write({
    root,
    relative: 'run.sh',
    text: script
  }));
  (await write({
    root,
    relative: 'data.toml',
    text: dataToml
  }));
  (await write({
    root,
    relative: 'notes.md',
    text: notes
  }));
  // marksman roots its workspace at a folder with this marker (or a .git folder).
  (await write({
    root,
    relative: '.marksman.toml',
    text: '[core]\n'
  }));
  (await write({
    root,
    relative: 'other.md',
    text: '# Other note\n\nSome text.\n'
  }));
}
/**
 The with toolchain value.
 */
export const withToolchain: string = join(
  base,
  'toolchain-project'
);
(await worktree({ root: withToolchain }));
/**
 A worktree whose lookup program is damaged: it fails and the notice quotes the lookup.
 */
export const broken: string = join(
  base,
  'broken-project'
);
(await worktree({
  root: broken,
  program: { text: `#!/bin/sh\necho "${  names.program
     }: ${
     names.lock
     } is unreadable" >&2\nexit 1\n` }
}));
/**
 The hung value.
 */
export const hung: string = join(
  base,
  'hung-project'
);
(await worktree({
  root: hung,
  program: { text: '#!/bin/sh\nexec sleep 600\n' }
}));
/**
 A worktree that has the plan and no program link: nothing is installed yet.
 */
export const uninstalled: string = join(
  base,
  'uninstalled-project'
);
(await worktree({ root: uninstalled }));
(await write({
  root: outside,
  relative: 'a.lua',
  text: 'local value = 1\nprint(value)\n'
}));
