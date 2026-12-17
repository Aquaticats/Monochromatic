/**
 Reference record shapes used by the repository task-name scanner.

 @module
 */

/**
 One reference to a task found in one repository file.
 */
export type TaskReference = {
  readonly file: string;
  readonly kind: 'workflow' | 'code' | 'doc' | 'task-body';
  readonly command: boolean;
  readonly mention: string;
};

/**
 Per-task reference sets gathered from the repository.
 */
export type TaskReferences = {
  readonly workflow: readonly string[];
  readonly command: readonly string[];
  readonly code: readonly string[];
  readonly taskBody: readonly string[];
  readonly pages: readonly string[];
};

/**
 What one repository scan found, keyed by full task name.
 */
export type ReferenceScan = {
  readonly references: ReadonlyMap<string, readonly TaskReference[]>;
  readonly filesRead: number;
  readonly filesSkipped: number;
};
