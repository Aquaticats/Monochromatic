/**
 Types shared by the Pants BUILD-file generator.

 @module
 */



/**
 Decoded TOML table.
 */
export type TomlTable = Readonly<Record<string, unknown>>;

/**
 One resolved mise task, with package-local variables merged over the root ones.
 */
export type TaskDefinition = {
  /**
   Task name as it appears in `mise.toml`.
   */
  readonly name: string;
  /**
   Raw package task table before `extends` resolution.
   */
  readonly raw: TomlTable;
  /**
   Task table after `extends` resolution.
   */
  readonly merged: TomlTable;
  /**
   Variables visible to this task, package-local values overriding root values.
   */
  readonly vars: TomlTable;
  /**
   Repository-relative package directory, or empty for the root config.
   */
  readonly packagePath: string;
};

/**
 One step in a sequence task.
 */
export type SequenceStep = {
  /**
   Step shape: a task dependency, a plain argv command, or an inline Node body.
   */
  readonly kind: 'task' | 'argv' | 'node-inline' | 'fanout';
  /**
   Pants address for a task step.
   */
  readonly address?: string;
  /**
   Executable words for an argv or inline Node step.
   */
  readonly argv?: readonly string[];
};

/**
 How one mise task maps onto Pants targets.
 */
export type TaskPlan = {
  /**
   Plan shape.
   */
  readonly kind: 'argv' | 'node-inline' | 'fanout' | 'sequence' | 'unsupported';
  /**
   Why the task cannot be emitted, when unsupported.
   */
  readonly reason?: string;
  /**
   Executable and arguments for an argv task.
   */
  readonly argv?: readonly string[];
  /**
   Node arguments for an inline Node task.
   */
  readonly args?: readonly string[];
  /**
   Direct child task names for a fanout task.
   */
  readonly children?: readonly string[];
  /**
   Sequence steps.
   */
  readonly steps?: readonly SequenceStep[];
  /**
   Repository-relative working directory inside the Pants sandbox.
   */
  readonly workdir: string;
  /**
   Seconds before Pants ends the process.
   */
  readonly timeout: number;
  /**
   Environment entries added to the process.
   */
  readonly extraEnv: Readonly<Record<string, string>>;
  /**
   Whether the task writes into the checkout or has side effects outside the sandbox.
   */
  readonly writer: boolean;
  /**
   Whether the task declares arguments after `--` that Pants cannot forward.
   */
  readonly usage: boolean;
  /**
   Whether the task stays alive instead of ending.
   */
  readonly watch: boolean;
  /**
   Output directories declared for a sandboxed task.
   */
  readonly outputs: readonly string[];
};

/**
 Everything a package generation needs to resolve references across packages.
 */
export type RepositoryTasks = {
  /**
   Task names by package path, including the empty path for root tasks.
   */
  readonly namesByPackage: ReadonlyMap<string, ReadonlySet<string>>;
  /**
   Package paths that have a `mise.toml`.
   */
  readonly packages: readonly string[];
  /**
   Root `mise.toml` tables.
   */
  readonly rootConfig: TomlTable;
  /**
   Root variables.
   */
  readonly rootVars: TomlTable;
  /**
   Root task templates.
   */
  readonly templates: TomlTable;
};

/**
 Rendered BUILD files and the notices the generator must print.
 */
export type GenerationResult = {
  /**
   Files keyed by repository-relative path.
   */
  readonly files: ReadonlyMap<string, string>;
  /**
   One-line notices naming every restricted or unsupported task.
   */
  readonly notices: readonly string[];
  /**
   Numbers of emitted and unsupported package tasks.
   */
  readonly counts: {
    readonly tasks: number;
    readonly emitted: number;
    readonly unsupported: number;
    readonly rootTasks: number;
    readonly rootEmitted: number;
  };
};
