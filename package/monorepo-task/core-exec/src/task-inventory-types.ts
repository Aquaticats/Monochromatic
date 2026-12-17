/**
 Shared shapes of one task's inventory facts, edges and references.

 @module
 */

import type { Capabilities, } from './task-inventory-capabilities.ts';
import type { IoInfo, } from './task-inventory-needs.ts';
import type {
  ListedRunStep,
  UsageSpecSummary,
} from './task-inventory-mise.ts';
import type { StartInfo, } from './task-inventory-text-start.ts';
import type { LifetimeInfo, } from './task-inventory-text-lifetime.ts';

/**
 One task's edge sets in the reference graph.
 */
export type GraphEdges = {
  readonly declaredWaitsFor: readonly string[];
  readonly bodyWaitsFor: readonly string[];
  readonly fanoutTargets: readonly string[];
  readonly waitsFor: readonly string[];
  readonly waitedForBy: readonly string[];
  readonly unresolvedReferences: readonly string[];
};

/**
 Input to one graph resolution step.
 */
export type GraphTask = {
  readonly name: string;
  readonly localName: string;
  readonly packagePath?: string;
  readonly depends: readonly string[];
  readonly dependsPost: readonly string[];
  readonly waitFor: readonly string[];
  readonly env: readonly string[];
  readonly references: readonly string[];
  readonly start: StartInfo;
};

/**
 One task's text and behavior summary before graph references.
 */
export type TaskFacts = {
  readonly name: string;
  readonly localName: string;
  readonly packagePath?: string;
  readonly source: string;
  readonly description: string;
  readonly hidden: boolean;
  readonly aliases: readonly string[];
  readonly depends: readonly string[];
  readonly dependsPost: readonly string[];
  readonly waitFor: readonly string[];
  readonly env: readonly string[];
  readonly usage: string;
  readonly shell: string;
  readonly dir: string;
  readonly start: StartInfo & { readonly references: readonly string[] };
  readonly varsUsed: readonly string[];
  readonly varsAll: readonly string[];
  readonly varsUnresolved: readonly string[];
  readonly usageSpec?: UsageSpecSummary;
  readonly capabilities: Capabilities;
  readonly io: IoInfo;
  readonly lifetime: LifetimeInfo;
  readonly rawRun: readonly ListedRunStep[];
};

/**
 All facts and edges one task has after the repository scan.
 */
export type InventoryTask = TaskFacts & GraphEdges & {
  readonly references: {
    readonly workflow: readonly string[];
    readonly command: readonly string[];
    readonly code: readonly string[];
    readonly taskBody: readonly string[];
    readonly pages: readonly string[];
  };
  readonly github: {
    readonly direct: boolean;
    readonly reachable: boolean;
  };
  readonly pantsKind: string;
};
