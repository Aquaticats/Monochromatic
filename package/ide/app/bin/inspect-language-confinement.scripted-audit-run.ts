// scripted audit run for inspect-language-confinement.
import { pathExists } from './async-file-system.ts';
import { join } from 'node:path';
import {
  mkdtemp,
  readFile,
  realpath,
  symlink,
  writeFile
} from 'node:fs/promises';
import { isEmptyDirectoryDifference } from './home-write-control.ts';
import {
  MILLISECONDS_PER_SECOND,
  VALUE_30,
  VALUE_3,
  base
} from './inspect-language-confinement.fixtures.ts';
import {
  snapshot,
  sleep,
  scratchOf,
  hostNamespaces,
  treeDiff,
  credentialNames,
  marked
} from './inspect-language-confinement.observation-helpers.ts';
import { run } from './inspect-language-confinement.plan-and-run.ts';
import {
  record,
  allowedMount
} from './inspect-language-confinement.summary-and-verdicts.ts';
import { replacedParents } from './inspect-language-confinement.replaced-parents.ts';
import {
  scriptedPlanFor,
  scriptedProject,
  scriptedState,
  type ScriptedLine,
  auditTargets,
  scriptedMarker,
  scriptedReport
} from './inspect-language-confinement.scripted-audit.ts';
/**
 The scripted plan value.
 */
const scriptedPlan = scriptedPlanFor({ project: scriptedProject });
{
  /**
   The before value.
   */
  const before = await snapshot(scriptedProject);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'scripted-confined',
    plan: scriptedPlan
  }));
  sleep(MILLISECONDS_PER_SECOND);
  /**
   The state value.
   */
  const state = scriptedState;
  /**
   The scratch directory and parsed scripted report lines.
   */
  const {
    scratch,
    lines
  } = await scriptedReport(state);
  /**
   The audit value.
   */
  const audit = lines.find(function findLine(line) {
    return line.audit; 
  })
    ?.audit;
  /**
   The audit mounts value.
   */
  const auditMounts = audit?.writableMounts ?? [];
  /**
   The writes value.
   */
  const writes = Object.fromEntries((audit?.writes ?? []).map(function mapEntry(entry) {
    return [
      entry.path,
      entry
    ];
  }));
  (await record({
    name: 'scripted-confined',
    checks: [
      [
        'the scripted server answered through the sandbox',
        outcome.result('hover')
          .matched
          === true
      ],
      [
        'the server ran in its own user, pid, network, and mount namespaces',
        (audit !== undefined) && [
          'user',
          'pid',
          'net',
          'mnt'
        ].every(function everyKind(kind) { return audit.namespaces[kind] !== hostNamespaces[kind]; })
      ],
      [
        'the project file write failed with error 30',
        writes[auditTargets[0]]
          ?.errno
          === VALUE_30
      ],
      [
        'private /tmp and private state were writable',
        (writes[auditTargets[1]]
          ?.ok
          === true) && (writes[auditTargets[2]]
            ?.ok
            === true)
      ],
      [
        'an unrelated directory was not writable',
        writes[auditTargets[VALUE_3]]
          ?.errno
          === VALUE_30
      ],
      [
        'the private /tmp write landed in state, not the host /tmp',
        (await pathExists(join(
          scratch,
          'audit-write'
        ))) && (!(await pathExists('/tmp/audit-write')))
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(treeDiff({
          before,
          after: await snapshot(scriptedProject)
        }))
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (auditMounts.length > 0) && auditMounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'no credential variable reached the server',
        (audit !== undefined) && (!audit.environment
          .some(function someName(name) { return credentialNames.includes(name); }))
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ],
    extra: {
      audit,
      state
    }
  }));
}
{
/**
   Fail closed: private state cannot be created because the cache directory is a regular file.
   */
  const blocked = join(
    base,
    'blocked-cache'
  );
  (await writeFile(
    blocked,
    'not a directory\n'
  ));
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'fail-closed-state',
    plan: scriptedPlan,
    options: { env: { XDG_CACHE_HOME: blocked } }
  }));
  (await record({
    name: 'fail-closed-state',
    checks: [
      [
        'the server was refused with the cause and remedy',
        outcome.statuses
          .includes('LaunchRefused')
          && outcome.statuses
            .includes('cannot create')
          && outcome.statuses
            .includes('restart the application')
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ]
  }));
}
{
/**
   Fail closed: user namespaces are denied around the whole application.
   */
  const outcome = (await run({
    name: 'fail-closed-userns',
    plan: scriptedPlan,
    options: {
      wrap: [
        '/usr/bin/bwrap',
        '--unshare-user',
        '--unshare-pid',
        '--disable-userns',
        '--ro-bind',
        '/',
        '/',
        '--dev',
        '/dev',
        '--proc',
        '/proc',
        '--bind',
        base,
        base,
        '--'
      ],
    }
  }));
  (await record({
    name: 'fail-closed-userns',
    checks: [
      [
        'the server was refused with the namespace cause and remedy',
        outcome.statuses
          .includes('LaunchRefused')
          && outcome.statuses
            .includes('could not create the language-server sandbox')
          && outcome.statuses
            .includes('user namespaces')
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ]
  }));
}
{
/**
   Helix's spelling: with PWD naming a symbolic link below /tmp, Helix roots servers at that spelling,
   which exists inside only because the project is bound there too.
   */
  const aliasParent = (await realpath(
    (await mkdtemp(join(
      '/tmp',
      'ide-language-alias-'
    ))),
  ));
  replacedParents.push(aliasParent);
  /**
   The alias value.
   */
  const alias = join(
    aliasParent,
    'project-link'
  );
  (await symlink(
    scriptedProject,
    alias
  ));
  /**
   The alias victim value.
   */
  const aliasVictim = join(
    alias,
    'victim.txt'
  );
  /**
   The before value.
   */
  const before = await snapshot(scriptedProject);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'scripted-pwd-alias',
    plan: scriptedPlanFor({
      project: scriptedProject,
      targets: [
        aliasVictim,
        ...auditTargets
      ]
    }),
    options: { env: { PWD: alias } }
  }));
  sleep(MILLISECONDS_PER_SECOND);
  /**
   The alias scratch directory and parsed scripted report lines.
   */
  const {
    scratch: aliasScratch,
    lines
  } = await scriptedReport(scriptedState);
  /**
   The audit value.
   */
  const audit = lines.find(function findLine(line) {
    return line.audit; 
  })
    ?.audit;
  /**
   The writes value.
   */
  const writes = Object.fromEntries((audit?.writes ?? []).map(function mapEntry(entry) {
    return [
      entry.path,
      entry
    ];
  }));
  /**
   The initialize value.
   */
  const initialize = lines.find(function findLine(line) {
    return line.received === 'initialize'; 
  })
    ?.params;
  (await record({
    name: 'scripted-pwd-alias',
    checks: [
      [
        'the scripted server answered through the sandbox',
        outcome.result('hover')
          .matched
          === true
      ],
      [
        'Helix gave the server its PWD spelling below /tmp as the root',
        initialize?.rootPath === alias
      ],
    // Error 30, not 2: the spelling exists inside (bound back) and is read-only.
      [
        'that spelling exists inside and a write through it failed with error 30',
        writes[aliasVictim]
          ?.errno
          === VALUE_30
      ],
    // bubblewrap clears the environment while parsing options, before it records the working directory,
    // so the server starts in the canonical spelling of the same directory (bubblewrap.c 0.12.0 lines 2476 and 3247).
      [
        'the server started in the project directory',
        audit?.cwd === scriptedProject
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(treeDiff({
          before,
          after: await snapshot(scriptedProject)
        }))
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ],
    extra: {
      alias,
      rootPath: initialize?.rootPath,
      rootUri: initialize?.rootUri,
      cwd: audit?.cwd,
      writes: audit?.writes
    }
  }));
}
// endregion
