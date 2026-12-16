/**
 DOM building helpers for the Inbox page.
 */
import type {
  BlockedTasksByBlocker,
  Task,
} from '../lib/types.ts';
import { buildTaskListItems, } from './lib/task-list.ts';
import { createTaskCard, } from './lib/task-card.ts';

/**
 Builds a task list with optional blocked-child nesting, rendering each
 task through {@link createTaskCard} inside a list item.

 @returns UL element whose direct children are LI elements
 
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
