#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Real toolchain worktrees against the production setup: servers found through the tree's own `bin --json` lookup and
// started confined, a lookup that fails and falls back to PATH with the notice, a folder without the toolchain that keeps
// the PATH lookup and its message, a worktree whose toolchain is not installed, a hung lookup program that is stopped, and
// project trees compared before and after every run. Everything runs on disposable worktrees below the private agent
// scratch root. The tools are the ones this worktree's install task provisioned (read with the same lookup the IDE uses:
// `chromapm bin --json`); nothing is installed, trusted, or written into a project, and no server touches this repository.
import { spawnProcess } from './async-child-process.ts';
import { createHash } from 'node:crypto';
import {
  chmod,
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  symlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import {
  homedir,
  tmpdir
} from 'node:os';
import {
  dirname,
  join,
  resolve
} from 'node:path';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The EXECUTABLE_FILE_MODE value used by this script.
 */
const EXECUTABLE_FILE_MODE = 0o755;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_40 value used by this script.
 */
const VALUE_40 = 40;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;

/**
 The binary value.
 */
const binary = resolve('target/debug/ide-language-inspect');
/**
 The private agent scratch root: its ancestors may hold other sessions' toolchain files, so the project without the
 toolchain lives below the system temporary directory instead (the sandbox binds a project below /tmp again).
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The base value.
 */
const base = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-language-toolchain-'
  ))),
));
/**
 The outside value.
 */
const outside = (await realpath(
  (await mkdtemp(join(
    tmpdir(),
    'ide-language-toolchain-'
  ))),
));
/**
 The results value.
 */
const results = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`LANGUAGE_TOOLCHAIN_ARTIFACT=${  base}`);

/**
 The write function.
 */
async function write({
  root,
  relative,
  text
}: {
  readonly root: string;
  readonly relative: string;
  readonly text: string
}): Promise< void > {
  /**
   The target value.
   */
  const target = join(
    root,
    relative
  );
  (await mkdir(
    join(
      target,
      '..'
    ),
    { recursive: true }
  ));
  (await writeFile(
    target,
    text
  ));
}
/**
 The offsetOf function.

 @returns The offsetOf result.
 */
function offsetOf({
  text,
  needle,
  within = 0
}: {
  readonly text: string;
  readonly needle: string;
  readonly within?: number
}): number {
  /**
   The index value.
   */
  const index = text.indexOf(needle);
  if (index === (-1)) throw new Error(`fixture text lacks ${  needle}`);
  return [...text.slice(
    0,
    index
  )].length + within;
}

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
const names = {
  plan: 'chromapm.plan.jsonc',
  lock: 'chromapm.lock.json',
  program: 'chromapm',
  command: 'chromapm bin --json',
  install: 'chromapm:install'
};
/**
 The worktree's own program link and the pinned answer of the repository: where its provisioned tools are. The lookup is
 run by the link path itself, as the IDE does, because the launcher behind the link learns the tree from the path it was
 started under.
 */
const programGiven = join(
  repoRoot,
  '.cache/toolchain-bin',
  names.program
);
if (!(await pathExists(programGiven))) throw new Error(`This check needs the installed ${  names.program
   } link at ${
   programGiven
   }; run \`mise run ${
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
  const run = (await spawnProcess(
    program,
    [
      'bin',
      '--json'
    ],
    {
      encoding: 'utf8',
      cwd: repoRoot
    }
  ));
  if (run.status !== 0) throw new Error(`the bin lookup failed: ${  run.stderr || run.stdout}`);
  return JSON.parse(run.stdout);
}
/**
 The provisioned value.
 */
const provisioned = (await answerOf(programGiven))
  .bins;
/**
 The wanted value.
 */
const wanted = [
  'node',
  'taplo',
  'marksman',
  'bash-language-server'
];
for (const name of wanted) {
  if (!provisioned[name]) throw new Error(`the provisioned toolchain has no ${  name
     }; run \`mise run ${
     names.install
     }\` first; this check never installs anything`);
}

/**
 What the desktop launcher has: the PATH line of the systemd user session, read for that line only.
 */
const sessionPath = await (async function valueCallback() {
  /**
   The shown value.
   */
  const shown = (await spawnProcess(
    'systemctl',
    [
      '--user',
      'show-environment'
    ],
    { encoding: 'utf8' }
  ));
  /**
   The line value.
   */
  const line = (shown.stdout ?? '').split('\n')
    .find(function findText(text) { return text.startsWith('PATH='); });
  /**
   The found value.
   */
  const found = line ? line.slice('PATH='.length) : process.env
    .PATH;
  if (found === undefined) throw new Error('Neither the systemd user session nor this process has a PATH');
  return found;
})();
console.log(`launcher-like PATH entries: ${
   sessionPath.split(':')
     .length}`);

/**
 The script value.
 */
const script = [
  '#!/bin/sh',
  '# Greet one name.',
  'greet() {',
  '  echo "hello $1"',
  '}',
  '',
  'greet "world"',
  '',
].join('\n');
/**
 The notes value.
 */
const notes = [
  '# Notes',
  '',
  'See [[other]] and [the other note](other.md).',
  ''
].join('\n');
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
  readonly program?: { text: string } | null
}): Promise< void > {
  (await write({
    root,
    relative: names.plan,
    text: planText
  }));
  (await mkdir(
    join(
      root,
      '.cache/toolchain-bin'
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
        '.cache/toolchain-bin',
        name
      )
    ));
  }
  /**
   The link value.
   */
  const link = join(
    root,
    '.cache/toolchain-bin',
    names.program
  );
  if (program === undefined) (await symlink(
    programGiven,
    link
  ));
  else if (program !== null) {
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
const withToolchain = join(
  base,
  'toolchain-project'
);
(await worktree({ root: withToolchain }));
/**
 A worktree whose lookup program is damaged: it fails and the notice quotes the lookup.
 */
const broken = join(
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
const hung = join(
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
const uninstalled = join(
  base,
  'uninstalled-project'
);
(await worktree({
  root: uninstalled,
  program: null
}));
(await write({
  root: outside,
  relative: 'a.lua',
  text: 'local value = 1\nprint(value)\n'
}));

/**
 The PlanStep type.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  [field: string]: unknown;
};
/**
 The plan function.

 @returns The plan result.
 */
function plan({
  root,
  steps
}: {
  readonly root: string;
  readonly steps: readonly PlanStep[]
}): {
  readonly project: string;
  readonly steps: readonly PlanStep[]
} { return {
  project: root,
  steps
}; }
/**
 The bashHover function.

 @param at - The at argument.

 @returns The bashHover result.
 */
function bashHover(at: number): PlanStep {
  return {
    label: 'hover',
    do: 'request',
    kind: 'hover',
    at,
    until: 'hover',
    seconds: 60
  };
}
/**
 The LookupCase type.
 */
type LookupCase = {
  readonly name: string;
  readonly root: string;
  readonly path: string;
  readonly plan: {
    readonly project: string;
    readonly steps: readonly PlanStep[]
  };
};
/**
 The cases value.
 */
const cases: LookupCase[] = [
  {
    name: 'toolchain-project-node-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        bashHover(offsetOf({
          text: script,
          needle: 'greet "world"',
          within: 1
        })),
        {
          label: 'diagnostics',
          do: 'diagnostics',
          minimum: 0,
          maximum: 0,
          seconds: 2
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'toolchain-project-binary-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'data.toml'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        {
          label: 'diagnostics',
          do: 'diagnostics',
          minimum: 0,
          maximum: 0,
          seconds: 2
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'toolchain-project-markdown-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'notes.md'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        {
          label: 'hover',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: notes,
            needle: '[[other]]',
            within: 3
          }),
          until: 'hover',
          seconds: 60
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'broken-project',
    root: broken,
    path: sessionPath,
    plan: plan({
      root: broken,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'uninstalled-project',
    root: uninstalled,
    path: sessionPath,
    plan: plan({
      root: uninstalled,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'folder-without-toolchain',
    root: outside,
    path: sessionPath,
    plan: plan({
      root: outside,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'a.lua'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'hung-lookup-program',
    root: hung,
    path: sessionPath,
    plan: plan({
      root: hung,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 60
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
];

/**
 Every path with type, size, mode, times, link count, inode, content hash, and link target.
 */
type SnapshotEntry = {
  readonly mode: number;
  readonly size: number;
  readonly mtime: string;
  readonly ctime: string;
  readonly nlink: number;
  readonly ino: string;
  target?: string;
  sha256?: string;
};
/**
 The snapshot function.

 @param root - The root argument.

 @returns The snapshot result.
 */
async function snapshot(root: string): Promise<Record<string, SnapshotEntry>> {
  /**
   The entries value.
   */
  const entries: Record<string, SnapshotEntry> = {};
  /**
   The walk value.
   
   @param directory - The directory argument.
   */
  async function walk(directory: string): Promise< void > {
    for (const name of (await readdir(directory))
      .toSorted()) {
      /**
       The path value.
       */
      const path = join(
        directory,
        name
      );
      /**
       The stat value.
       */
      const stat = (await lstat(
        path,
        { bigint: true }
      ));
      /**
       The entry value.
       */
      const entry: SnapshotEntry = {
        mode: Number(stat.mode),
        size: Number(stat.size),
        mtime: String(stat.mtimeNs),
        ctime: String(stat.ctimeNs),
        nlink: Number(stat.nlink),
        ino: String(stat.ino)
      };
      if (stat.isSymbolicLink()) entry.target = (await readlink(path));
      else if (stat.isFile()) entry.sha256 = createHash('sha256')
        .update((await readFile(path)))
        .digest('hex');
      entries[path.slice(root.length + 1)] = entry;
      if (stat.isDirectory()) await walk(path);
    }
  }
  await walk(root);
  return entries;
}
/**
 The TreeDifference type.
 */
type TreeDifference = {
  readonly added: readonly string[];
  readonly removed: readonly string[];
  readonly changed: readonly string[]
};
/**
 The difference function.

 @returns The difference result.
 */
function difference({
  before,
  after
}: {
  readonly before: Record<string, SnapshotEntry>;
  readonly after: Record<string, SnapshotEntry>
}): TreeDifference { return {
  added: Object.keys(after)
    .filter(function filterKey(key) { return !(key in before); }),
  removed: Object.keys(before)
    .filter(function filterKey(key) { return !(key in after); }),
  changed: Object.keys(after)
    .filter(function filterKey(key) { return (key in before) && (JSON.stringify(before[key]) !== JSON.stringify(after[key])); }),
}; }
/**
 The unchanged function.

 @param tree - The tree argument.

 @returns The unchanged result.
 */
function unchanged(tree: TreeDifference): boolean {
  return (tree.added
    .length
    === 0) && (tree.removed
      .length
      === 0)
    && (tree.changed
      .length
      === 0);
}

/**
 Processes of the fixtures: a working directory inside a fixture.
 
 @returns The leftovers result.
 */
async function leftovers() {
  return (await readdir('/proc'))
    .filter(function filterName(name) { return /^\d+$/u.test(name); })
    .flatMap(async function flatMapPid(pid) {
      try {
      /**
       The cwd value.
       */
        const cwd = (await readlink(join(
          '/proc',
          pid,
          'cwd'
        )));
      /**
       The command value.
       */
        const command = (await readFile(
          join(
            '/proc',
            pid,
            'cmdline'
          ),
          'utf8'
        )).split('\0')
          .join(' ')
          .trim();
      /**
       The inside value.
       */
        const inside = cwd.startsWith(base) || cwd.startsWith(outside);
        return inside ? [`${pid  } ${  cwd  } ${  command}`] : [];
      } catch (error) { return []; }
    });
}

/**
 The summary value.
 */
const summary: {
  readonly base: string;
  readonly outside: string;
  readonly tools: readonly string[];
  readonly cases: unknown[]
} = {
  base,
  outside,
  tools: wanted,
  cases: []
};
/**
 The failed value.
 */
let failed = false;
/**
 The report function.
 */
function report({
  name,
  passed
}: {
  readonly name: string;
  readonly passed: boolean
}): void {
  if (!passed) failed = true;
  console.log((passed ? 'PASS ' : 'FAIL ') + name);
}
/**
 The application's private state goes below the fixture. The launcher-like PATH replaces the shell's.
 
@param path - The path argument.
 
 @returns The environment result.
 */
function environment(path: string): NodeJS.ProcessEnv {
  return {
    ...process.env,
    PATH: path,
    XDG_CACHE_HOME: join(
      base,
      'app-cache'
    )
  };
}
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
type LookupEvent = {
  readonly step?: unknown;
  readonly result?: {
    readonly ready?: boolean;
    readonly matched?: boolean
  };
  readonly reply?: { outcome: { text?: string } };
  readonly diagnostics?: { items?: {
    readonly source?: string;
    readonly message?: string
  }[] };
};
/**
 The noticeText function.

 @param events - The events argument.

 @returns The noticeText result.
 */
function noticeText(events: LookupEvent[]): string {
  return events.flatMap(function flatMapEvent(event) {
    return (event.diagnostics ? [event.diagnostics] : []); 
  })
    .flatMap(function flatMapDiagnostics(diagnostics) { return diagnostics.items ?? []; })
    .filter(function filterItem(item) { return item.source === 'language support'; })
    .map(function mapItem(item) { return item.message; })
    .join('\n');
}

for (const item of cases) {
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      item.plan,
      null,
      2
    )
  ));
  /**
   The before value.
   */
  const before = await snapshot(item.root);
  /**
   The started value.
   */
  const started = Date.now();
  /**
   The run value.
   */
  const run = (await spawnProcess(
    binary,
    [planPath],
    {
      encoding: 'utf8',
      env: environment(item.path),
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  /**
   The seconds value.
   */
  const seconds = (Date.now() - started) / MILLISECONDS_PER_SECOND;
  /**
   The tree value.
   */
  const tree = difference({
    before,
    after: await snapshot(item.root)
  });
  (await writeFile(
    join(
      results,
      `${item.name  }.events.jsonl`
    ),
    run.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.stderr.txt`
    ),
    run.stderr ?? ''
  ));
  if (run.error) throw run.error;
  /**
   The events value.
   */
  const events = (run.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LookupEvent { return JSON.parse(line); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The result function.
  
   @param label - The label argument.
  
   @returns The result result.
   */
  function result(label: string): {
    readonly ready?: boolean;
    readonly matched?: boolean
  } { return steps[item.plan
    .steps
    .findIndex(function findIndexStep(step) { return step.label === label; })]
    ?.result
    ?? {}; }
  /**
   The replies value.
   */
  const replies = events.flatMap(function flatMapEvent(event) {
    return (event.reply ? [event.reply] : []); 
  });
  /**
   The hover value.
   */
  const hover = replies.map(function mapReply(reply) {
    return reply.outcome
      .text
      ?? '';
  })
    .join('\n');
  /**
   The notice value.
   */
  const notice = noticeText(events);
  /**
   The stderr value.
   */
  const stderr = (run.stderr ?? '').replaceAll(
    // oxlint-disable-next-line eslint/no-control-regex -- ANSI colour sequences start with the ESC control character.
    /\u001B\[[0-9;]*m/ug,
    ''
  );
  /**
   The elapsed value.
   */
  const elapsed = [...stderr.matchAll(/elapsed_ms=(\d+)/ug)].map(function mapFound(found) {
    return Number(found[1]); 
  });
  /**
   The checks value.
   */
  const checks: [
    string,
    boolean
  ][] = [
    [
      'process exited cleanly',
      run.status === 0
    ],
    [
      'every step was recorded',
      steps.length
        === item.plan
          .steps
          .length
    ]
  ];
  if (item.name === 'toolchain-project-node-server') {
    checks.push(
      [
        'the toolchain provides tool directories for the project',
        stderr.includes('the toolchain provides tool directories for the project')
      ],
      [
        'the Node server became ready through the toolchain',
        result('ready')
          .ready
          === true
      ],
      [
        'hover names the function',
        (result('hover')
          .matched
          === true) && hover.includes('greet')
      ],
      [
        'the notice does not mention the toolchain',
        !/toolchain/ui.test(notice)
      ]
    );
  }
  if (item.name === 'toolchain-project-markdown-server') {
    checks.push(
      [
        'the Markdown server became ready through the toolchain',
        result('ready')
          .ready
          === true
      ],
      [
        'hover on a wiki link shows the linked note',
        (result('hover')
          .matched
          === true) && hover.includes('Other note')
      ]
    );
  }
  if (item.name === 'toolchain-project-binary-server') {
    checks.push(
      [
        'the binary server became ready through the toolchain',
        result('ready')
          .ready
          === true
      ],
      [
        'taplo is not reported missing and the lookup has nothing to say',
        (!notice.includes('taplo is not available')) && (!notice.includes('toolchain lookup said'))
          && (!notice.includes('toolchain lookup reported'))
      ]
    );
  }
  if (item.name === 'broken-project') {
    checks.push(
      [
        'the notice quotes the lookup',
        notice.includes('the toolchain lookup said:')
      ],
      [
        'the notice names the lookup the user runs',
        notice.includes(names.command)
      ],
      [
        'the server falls back to PATH and its shim is not started',
        notice.includes('bash-language-server is not available: the program \'bash-language-server\' for bash-language-server was not found on PATH')
      ]
    );
  }
  if (item.name === 'uninstalled-project') {
    checks.push(
      [
        'the notice says the toolchain is not installed and names the install task',
        notice.includes(`mise run ${  names.install}`)
      ],
      [
        'the server falls back to PATH',
        notice.includes('bash-language-server is not available')
      ]
    );
  }
  if (item.name === 'folder-without-toolchain') {
    checks.push(
      [
        'the notice keeps the PATH message',
        notice.includes('lua-language-server is not available: the program \'lua-language-server\' for lua-language-server was not found on PATH.')
      ],
      [
        'the toolchain is not mentioned',
        !/toolchain/ui.test(notice)
      ],
      [
        'the lookup was not asked to provide anything',
        !stderr.includes('the toolchain provides tool directories')
      ]
    );
  }
  if (item.name === 'hung-lookup-program') {
    checks.push(
      [
        'the hung lookup program was stopped at the time limit',
        notice.includes('did not finish within 10 s and was stopped')
      ],
      [
        'the whole run stayed near the limit',
        seconds < VALUE_40
      ]
    );
  }
  checks.push([
    'the project tree is unchanged',
    unchanged(tree)
  ]);
  /**
   The left value.
   */
  const left = (await leftovers());
  checks.push([
    'no process is left in the fixtures',
    left.length === 0
  ]);
  summary.cases
    .push({
      name: item.name,
      seconds,
      lookupMilliseconds: elapsed,
      tree,
      leftovers: left,
      notice,
      hover: hover.slice(
        0,
        VALUE_300
      ),
      checks: checks.map(function mapName([name, passed]) { return ({
        name,
        passed
      }); })
    });
  for (const [name, passed] of checks) report({
    name: `${item.name  }: ${
       name}`,
    passed
  });
}

/**
 Positive control: the comparison sees a created file.
 */
const control = join(
  base,
  'control-project'
);
(await cp(
  withToolchain,
  control,
  { recursive: true }
));
/**
 The control before value.
 */
const controlBefore = await snapshot(control);
(await write({
  root: control,
  relative: 'scratch-note.txt',
  text: '# written by the control\n'
}));
/**
 The control tree value.
 */
const controlTree = difference({
  before: controlBefore,
  after: await snapshot(control)
});
report({
  name: 'control: the tree comparison sees a created file',
  passed: controlTree.added
    .includes('scratch-note.txt')
});
(await rm(
  control,
  {
    recursive: true,
    force: true
  }
));
report({
  name: 'no scratch note exists in any project',
  passed: (await Promise.all([
    withToolchain,
    broken,
    hung,
    uninstalled,
    outside
  ].map(async function noScratchNote(root) { return !(await pathExists(join(
    root,
    'scratch-note.txt'
  ))); }))).every(function allClean(clean) { return clean; })
});

/**
 The results path value.
 */
const resultsPath = join(
  results,
  'results.json'
);
(await writeFile(
  resultsPath,
  JSON.stringify(
    summary,
    null,
    2
  )
));
if (failed) throw new Error(`Language toolchain inspection FAILED: ${  resultsPath}`);
console.log(`Language toolchain inspection passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
