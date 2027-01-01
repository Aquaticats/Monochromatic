/**
 DOM building helpers for the Inbox page.
 */
import type { Task, } from '../lib/types.ts';
import {
  buildTaskListItems,
  type BlockedTasksByBlocker,
} from './lib/task-list.ts';
import { createTaskCard, } from './lib/task-card.ts';

export type { BlockedTasksByBlocker, } from './lib/task-list.ts';

/**
 Shape of the JSON blob embedded in the inbox page by the server.
 */
export type InboxPageData = {
  /**
   AI-prioritized suggested tasks for the current context.
   */
  readonly suggestedTasks: readonly Task[];
  /**
   All inbox tasks.
   */
  readonly allTasks: readonly Task[];
  /**
   Map of blocker task ID to the tasks it blocks.
   */
  readonly blockedTasksByBlocker: BlockedTasksByBlocker;
};

/**
 Builds a task list with optional blocked-child nesting, rendering each
 task with {@link createTaskCard}.
 
 @returns UL element containing task cards with nested blocker children
 
 @example
 ```ts
 const list = buildTaskList({ tasks, blockedTasksByBlocker, onOpen, onToggleComplete });
 app.append(list);
 ```
 */
export function buildTaskList(
  {
    tasks,
    blockedTasksByBlocker,
    onOpen,
    onToggleComplete,
  }: {
    readonly tasks: readonly Task[];
    readonly blockedTasksByBlocker: BlockedTasksByBlocker;
    readonly onOpen: (taskId: string,) => void;
    readonly onToggleComplete: (taskId: string,) => Promise<void>;
  },
): HTMLUListElement {
  return buildTaskListItems({
    tasks,
    blockedTasksByBlocker,
    onOpen,
    onToggleComplete,
    createCard: createTaskCard,
  },);
}
