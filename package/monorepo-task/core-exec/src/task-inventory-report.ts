/**
 The JSON shape the task inventory prints and the short summary it can print for a reader.

 @module
 */

import type { InventoryTask, } from './task-inventory-types.ts';
import type { MiseInfoDifference, } from './task-inventory-mise.ts';

/**
 One Pants kind's name, count, reason for its Pants answer, and sample tasks.
 */
export type KindSummary = {
  readonly kind: string;
  readonly title: string;
  readonly pantsQuestion: string;
  readonly count: number;
  readonly examples: readonly string[];
};

/**
 One group of package tasks whose effective text is identical.
 */
export type SharedTextGroup = {
  readonly id: string;
  readonly shell: string;
  readonly body: string;
  readonly packageCount: number;
  readonly taskCount: number;
  readonly localNames: readonly {
    readonly name: string;
    readonly count: number
  }[];
  readonly examples: readonly string[];
};

/**
 One machine capability's count and sample tasks.
 */
export type CapabilitySummary = {
  readonly capability: string;
  readonly count: number;
  readonly examples: readonly string[];
};

/**
 One task declaration mismatch between files and mise's listing.
 */
export type InventoryMismatch = {
  readonly declaredNotListed: readonly {
    readonly source: string;
    readonly task: string
  }[];
  readonly listedNotDeclared: readonly {
    readonly name: string;
    readonly source: string
  }[];
  readonly duplicateNames: readonly string[];
  readonly duplicateDeclarations: readonly {
    readonly source: string;
    readonly task: string
  }[];
};

/**
 The whole printed inventory.
 */
export type InventoryReport = {
  readonly schemaVersion: number;
  readonly commands: {
    readonly listing: string;
    readonly info: string;
    readonly run: string;
  };
  readonly counts: {
    readonly tasks: number;
    readonly rootTasks: number;
    readonly packageTasks: number;
    readonly hiddenTasks: number;
    readonly configFiles: number;
    readonly configFilesWithTasks: number;
    readonly configFilesWithoutTasks: number;
    readonly distinctUsageSpecs: number;
    readonly infoChecked: number;
    readonly referencesFilesRead: number;
    readonly referencesFilesSkipped: number;
  };
  readonly mismatches: InventoryMismatch;
  readonly info: {
    readonly checked: readonly MiseInfoDifference[];
    readonly error?: string;
  };
  readonly capabilities: readonly CapabilitySummary[];
  readonly startKinds: readonly {
    readonly kind: string;
    readonly count: number
  }[];
  readonly kinds: readonly KindSummary[];
  readonly sharedTextGroups: readonly SharedTextGroup[];
  readonly orphans: readonly string[];
  readonly tasks: readonly (InventoryTask & { readonly sharedTextGroup?: string })[];
};

/**
 Human titles and the Pants question each kind raises.
 */
export const KIND_DETAILS: Readonly<Record<string, {
  readonly title: string;
  readonly pantsQuestion: string
}>> = {
  'stays-alive': {
    title: 'stays alive',
    pantsQuestion: 'Pants has no long-running loop: timeout, watch flag, or external process',
  },
  'needs-outside-repository': {
    title: 'uses a path outside the repository',
    pantsQuestion: 'the process reads or writes a path no sandbox or cache can declare',
  },
  'needs-machine-capability': {
    title: 'needs a machine capability',
    pantsQuestion: 'sandbox and environment permissions for network, podman, display, GPU, password, person or user services',
  },
  'needs-own-workdir': {
    title: 'runs in a custom working directory',
    pantsQuestion: 'Pants has no per-task dir field in the generated addresses',
  },
  'cross-package-or-root': {
    title: 'crosses package or root boundaries',
    pantsQuestion: 'inputs and outputs span packages or the root, so each dependency and side effect needs a target edge',
  },
  'needs-arguments': {
    title: 'takes forwarded arguments',
    pantsQuestion: 'usage arguments must become Pants args or environment variables',
  },
  'task-chain-or-fanout': {
    title: 'chains or fans out over other tasks',
    pantsQuestion: 'the body is task edges, not one process',
  },
  'shell-text': {
    title: 'needs a shell or multiple commands',
    pantsQuestion: 'the body is shell text or a command list, not one argv',
  },
  'node-text': {
    title: 'is an inline Node program',
    pantsQuestion: 'Node -e body needs a node runnable and argv instead of a shell string',
  },
  'no-body': {
    title: 'declares no run body',
    pantsQuestion: 'empty target: dependencies only or a declaration to fix',
  },
  words: {
    title: 'is a plain argv command',
    pantsQuestion: 'ordinary adhoc_tool argv target',
  },
};

/**
 Groups the summary lists before it ends.
 */
const SUMMARY_GROUP_LIMIT = 20;

/**
 Local names the summary shows for one shared group.
 */
const SUMMARY_NAME_LIMIT = 3;

/**
 Renders the short human-readable report.

 @param report - parsed inventory report

 @returns text with counts, kinds, shared groups and orphans

 @example
 ```ts
 summaryText({ report }).includes('Tasks:');
 ```
 */
export function summaryText({ report, }: { readonly report: InventoryReport; },): string {
  /**
   The anonymous value.
   */
  const {
    counts,
    mismatches,
    kinds,
    capabilities,
    sharedTextGroups,
    orphans,
  } = report;
  /**
   The task line value.
   */
  const taskLine = `Tasks: ${counts.tasks} (root ${counts.rootTasks}, package ${counts.packageTasks}, hidden ${counts.hiddenTasks})`;
  /**
   The file line value.
   */
  const fileLine = `Config files: ${counts.configFiles} (${counts.configFilesWithTasks} with tasks, ${counts.configFilesWithoutTasks} empty)`;
  /**
   The usage line value.
   */
  const usageLine = `Mise usage specs: ${counts.distinctUsageSpecs}; ${counts.infoChecked} representative info reads`;
  /**
   The mismatch line value.
   */
  const mismatchLine = `Declaration mismatches: declaredNotListed ${mismatches.declaredNotListed
    .length}, listedNotDeclared ${mismatches.listedNotDeclared
      .length}, duplicateNames ${mismatches.duplicateNames
        .length}, duplicateDeclarations ${mismatches.duplicateDeclarations
          .length}`;
  /**
   The kind lines value.
   */
  const kindLines = kinds.map(function kindLine(kind): string {
    /**
     The examples value.
     */
    const examples = kind.examples
      .join(', ',);
    return `- ${kind.kind}: ${kind.count} (${examples})`;
  },);
  /**
   The capability lines value.
   */
  const capabilityLines = capabilities.map(function capabilityLine(capability): string {
    /**
     The examples value.
     */
    const examples = capability.examples
      .join(', ',);
    return `- ${capability.capability}: ${capability.count} (${examples})`;
  },);
  /**
   The group lines value.
   */
  const groupLines = sharedTextGroups.slice(
    0,
    SUMMARY_GROUP_LIMIT,
  )
    .map(function groupLine(group): string {
      /**
       The names value.
       */
      const names = group.localNames
        .slice(
        0,
        SUMMARY_NAME_LIMIT,
        )
        .map(function nameOf(entry): string {
          return `${entry.name} x${entry.count}`;
        },)
        .join(', ',);
      /**
       The examples value.
       */
      const examples = group.examples
        .join(', ',);
      return `- ${group.packageCount} packages, ${group.taskCount} tasks: ${names} (${examples})`;
    },);
  /**
   The orphan lines value.
   */
  const orphanLines = orphans.map(function orphanLine(orphan): string {
    return `- ${orphan}`;
  },);
  /**
   The lines value.
   */
  const lines = [
    taskLine,
    fileLine,
    usageLine,
    mismatchLine,
    'Kinds (hard first):',
    ...kindLines,
    'Capabilities (overlapping):',
    ...capabilityLines,
    'Top shared texts:',
    ...groupLines,
    `Orphans: ${orphans.length}`,
    ...orphanLines,
  ];
  return lines.join('\n',);
}
