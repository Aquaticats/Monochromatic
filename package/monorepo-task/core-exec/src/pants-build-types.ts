/**
 Shapes shared by the Pants BUILD-file generator.

 @module
 */

/**
 A decoded TOML table.
 */
export type TomlTable = Readonly<Record<string, unknown>>;

/**
 Shell specifier mise uses for an inline Node body.
 */
export const NODE_INLINE_SHELL = 'node --input-type=module-typescript -e';

/**
 Seconds every generated Pants target gets unless its task declares a timeout.
 */
export const DEFAULT_TASK_TIMEOUT_SECONDS = 900;

/**
 One task definition read from a package configuration.
 */
export type TaskDefinition = {
  /**
   Task name in mise.
   */
  readonly name: string;
  /**
   Task table as the package declared it.
   */
  readonly raw: TomlTable;
  /**
   Task table after resolving its `extends` chain.
   */
  readonly merged: TomlTable;
  /**
   Why the task could not be resolved, when the chain failed.
   */
  readonly resolutionError?: string;
};

/**
 One task command reference, already converted to a Pants address.
 */
export type TaskReference = {
  /**
   Pants address such as `:build.js.node` or `//package/a/b:lint.types`.
   */
  readonly address: string;
  /**
   Local task name this reference names, absent for another package's task.
   */
  readonly localName?: string;
};

/**
 One step of a sequence task.
 */
export type TaskStep =
  | {
    readonly kind: 'task';
    /**
     The task this step runs.
     */
    readonly reference: TaskReference;
  }
    | {
      readonly kind: 'command';
    /**
     The argv words this step runs.
     */
      readonly argv: readonly string[];
    }
    | {
      readonly kind: 'tasks';
    /**
     The tasks this step groups.
     */
      readonly references: readonly TaskReference[];
    };

/**
 Fields every emitted task plan carries.
 */
type TaskPlanBase = {
  /**
   Name in the mise configuration.
   */
  readonly taskName: string;
  /**
   Name in the Pants BUILD file.
   */
  readonly targetName: string;
  /**
   Timeout in seconds.
   */
  readonly timeout: number;
  /**
   Workdir relative to the package folder.
   */
  readonly workdir: string;
  /**
   Extra environment entries beyond the shared three.
   */
  readonly extraEnvVars: readonly string[];
  /**
   Whether mise hid this task from its listing.
   */
  readonly hidden: boolean;
  /**
   Execution dependencies from mise `depends`.
   */
  readonly dependencies: readonly TaskReference[];
  /**
   Local task names this plan reaches, used to refuse dependents of a refused task.
   */
  readonly localReferences: readonly string[];
};

/**
 A task whose body is an inline Node module.
 */
export type NodeInlineTaskPlan = TaskPlanBase & {
  readonly kind: 'node-inline';
  /**
   The inline JavaScript body.
   */
  readonly body: string;
  /**
   The `node` arguments, including the body.
   */
  readonly args: readonly string[];
};

/**
 A task whose body is an argv list.
 */
export type ArgvTaskPlan = TaskPlanBase & {
  readonly kind: 'argv';
  /**
   The argv words of the body.
   */
  readonly argv: readonly string[];
};

/**
 A task that fans out to its direct child tasks.
 */
export type FanoutTaskPlan = TaskPlanBase & {
  readonly kind: 'fanout';
  /**
   Direct child task names.
   */
  readonly children: readonly string[];
};

/**
 A task that runs its steps in order.
 */
export type SequenceTaskPlan = TaskPlanBase & {
  readonly kind: 'sequence';
  /**
   Steps in execution order.
   */
  readonly steps: readonly TaskStep[];
};

/**
 A task with no body of its own, such as one that only lists dependencies.
 */
export type NoopTaskPlan = TaskPlanBase & {
  readonly kind: 'noop';
};

/**
 A task the generator cannot express, with the reason it named.
 */
export type RefusedTaskPlan = {
  readonly kind: 'refused';
  /**
   Name in the mise configuration.
   */
  readonly taskName: string;
  /**
   Why the task cannot be expressed.
   */
  readonly reason: string;
};

/**
 Every plan the generator can produce for one task.
 */
export type TaskPlan =
  | NodeInlineTaskPlan
    | ArgvTaskPlan
    | FanoutTaskPlan
    | SequenceTaskPlan
    | NoopTaskPlan
    | RefusedTaskPlan;

/**
 One refused task, ready for a report line or a BUILD comment.
 */
export type RefusedTask = {
  readonly taskName: string;
  readonly reason: string;
};

/**
 Result of generating one package's BUILD file.
 */
export type PackageGeneration = {
  readonly packagePath: string;
  readonly text: string;
  readonly plans: readonly TaskPlan[];
  readonly refused: readonly RefusedTask[];
  readonly binaries: readonly string[];
};
