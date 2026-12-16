/**
 Task CRUD operations against the SQLite database.
 
 Read-only queries are in task-queries.ts; timer and completion
 operations are in task-timer.ts. Re-exports all query and timer
 functions so existing consumers can import from one place.
 */
import type { Transaction, } from '@tursodatabase/database';

import db from '../db.ts';
import {
  type Task,
  type TaskCreateInput,
  TASK_FIELD_CLEARED,
  TASK_NOT_FOUND,
  type TaskUpdateInput,
} from '../types.ts';
import {
  mapTask,
  normalizeStringArray,
  nowIso,
} from './task-mapping.ts';
import { getTaskById, } from './task-queries.ts';
import {
  SQL_DELETE_TASK,
  SQL_INSERT_TASK,
  SQL_REMOVE_BLOCKER_REFERENCES,
  SQL_SELECT_TASK_BY_ID,
  SQL_UPDATE_TASK,
  type TaskRow,
} from './task-sql.ts';

// Re-export all query functions for backward compatibility
export {
  getTaskById,
  listAllTags,
  listBlockedInboxTasks,
  listInboxUnblockedTasks,
  listInProgressTasks,
  listTasksForBlockerPicker,
  searchTasks,
} from './task-queries.ts';

// Re-export timer and completion functions
export {
  type BlockerSummary,
  completeTask,
  type CompleteTaskResult,
  startTaskTimer,
  stopTaskTimer,
} from './task-timer.ts';

/**
 Inserts a new task with a generated UUID and current timestamp.
 
 @param input - Task creation payload
 
 @returns Freshly created task
 
 @throws When the read-back fails
 
 @example
 ```ts
 const task = await createTask({ title: 'Buy groceries', tags: ['shopping'] });
 ```
 */
export async function createTask(input: TaskCreateInput,): Promise<Task> {
  /**
   Server-generated UUID assigned before the insert so the read-back can find the row.
   */
  const id = crypto.randomUUID();
  /**
   ISO timestamp reused for both `created_at` and `updated_at` to keep them aligned.
   */
  const timestamp = nowIso();

  await (await db.prepare(SQL_INSERT_TASK,))
    .run(
    id,
    input.title
      .trim(),
    input.description
      ?? null,
    JSON.stringify(normalizeStringArray(input.tags,),),
    JSON.stringify(normalizeStringArray(input.locations,),),
    input.priority
      ?? null,
    input.dueDate
      ?? null,
    input.complexity
      ?? null,
    JSON.stringify(normalizeStringArray(input.reminders,),),
    JSON.stringify(normalizeStringArray(input.blockedBy,),),
    0,
    null,
    'inbox',
    'local',
    null,
    null,
    timestamp,
    timestamp,
    );

  /**
   Read-back of the freshly inserted row; absence indicates a write/read race.
   */
  const createdTask = await getTaskById(id,);
  if (createdTask === TASK_NOT_FOUND)
    throw new Error('Failed to read created task',);
  return createdTask;
}

/**
 Applies a partial update to an existing task.
 
 @param id - Task UUID
 
 @param input - Fields to update
 
 @returns Updated task, or {@link TASK_NOT_FOUND} when not found
 
 @example
 ```ts
 const task = await updateTask({ id: 'uuid-123', input: { title: 'Updated title' } });
 ```
 */
export function updateTask(
  {
    id,
    input,
  }: {
    readonly id: string;
    readonly input: TaskUpdateInput;
  },
): Promise<Task | typeof TASK_NOT_FOUND> {
  /**
   Reads, merges, and writes one row inside a single transaction.
   
   @param transaction - Transaction handle that owns the connection for the merge
   
   @returns Updated task, or {@link TASK_NOT_FOUND} when the ID does not exist
   */
  async function applyUpdate(transaction: Transaction,): Promise<Task | typeof TASK_NOT_FOUND> {
    /**
     Raw row used as the merge baseline; absence returns the not-found sentinel.
     */
    const row: unknown = await transaction.get(
      SQL_SELECT_TASK_BY_ID,
      id,
    );
    if ((row === undefined) || (row === null))
      return TASK_NOT_FOUND;
    /**
     Mapped baseline row used for the merge.
     */
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- database row carries the TaskRow columns
    const currentTask = mapTask(row as TaskRow,);
    /**
     Current optional scalar values split out so a cleared field leaves no stale property behind.
     */
    const {
      description: currentDescription,
      priority: currentPriority,
      dueDate: currentDueDate,
      complexity: currentComplexity,
      ...currentRest
    } = currentTask;
    /**
     Merged description; `TASK_FIELD_CLEARED` removes it instead of inheriting the stored value.
     */
    const description = input.description === undefined
      ? currentDescription
      : input.description === TASK_FIELD_CLEARED
        ? undefined
        : input.description;
    /**
     Merged priority; `TASK_FIELD_CLEARED` removes it.
     */
    const priority = input.priority === undefined
      ? currentPriority
      : input.priority === TASK_FIELD_CLEARED
        ? undefined
        : input.priority;
    /**
     Merged due date; `TASK_FIELD_CLEARED` removes it.
     */
    const dueDate = input.dueDate === undefined
      ? currentDueDate
      : input.dueDate === TASK_FIELD_CLEARED
        ? undefined
        : input.dueDate;
    /**
     Merged complexity; `TASK_FIELD_CLEARED` removes it.
     */
    const complexity = input.complexity === undefined
      ? currentComplexity
      : input.complexity === TASK_FIELD_CLEARED
        ? undefined
        : input.complexity;
    /**
     Merged task object combining the previous values with any fields supplied in `input`.
     */
    const updatedTask: Task = {
      ...currentRest,
      title: input.title
        ?.trim()
        ?? currentTask.title,
      ...(description === undefined ? {} : { description, }),
      tags: input.tags
        ?? currentTask.tags,
      locations: input.locations
        ?? currentTask.locations,
      ...(priority === undefined ? {} : { priority, }),
      ...(dueDate === undefined ? {} : { dueDate, }),
      ...(complexity === undefined ? {} : { complexity, }),
      reminders: input.reminders
        ?? currentTask.reminders,
      blockedBy: input.blockedBy
        ?? currentTask.blockedBy,
      status: input.status
        ?? currentTask.status,
      updatedAt: nowIso(),
    };

    await transaction.run(
      SQL_UPDATE_TASK,
      updatedTask.title,
      updatedTask.description
        ?? null,
      JSON.stringify(normalizeStringArray(updatedTask.tags,),),
      JSON.stringify(normalizeStringArray(updatedTask.locations,),),
      updatedTask.priority
        ?? null,
      updatedTask.dueDate
        ?? null,
      updatedTask.complexity
        ?? null,
      JSON.stringify(normalizeStringArray(updatedTask.reminders,),),
      JSON.stringify(normalizeStringArray(updatedTask.blockedBy,),),
      updatedTask.status,
      updatedTask.updatedAt,
      id,
    );

    /**
     Row read back through the transaction so the response reflects this write.
     */
    const updatedRow: unknown = await transaction.get(
      SQL_SELECT_TASK_BY_ID,
      id,
    );
    if ((updatedRow === undefined) || (updatedRow === null))
      return TASK_NOT_FOUND;
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- database row carries the TaskRow columns
    return mapTask(updatedRow as TaskRow,);
  }

  return db.transactionAsync(applyUpdate,)
    .immediate();
}

/**
 Permanently removes a task by UUID.
 
 @param id - Task UUID
 
 @returns `true` when the task existed and was deleted
 
 @example
 ```ts
 const deleted = await deleteTask('uuid-123');
 ```
 */
export function deleteTask(id: string,): Promise<boolean> {
  /**
   Removes the row and every reference to it inside one transaction.
   
   @param transaction - Transaction handle that owns the connection for the delete
   
   @returns True when a row existed and was deleted
   */
  async function applyDelete(transaction: Transaction,): Promise<boolean> {
    /**
     Run result whose `changes` distinguishes a real delete from a missing row.
     */
    const deleteResult = await transaction.run(
      SQL_DELETE_TASK,
      id,
    );
    if (deleteResult.changes === 0)
      return false;
    await transaction.run(
      SQL_REMOVE_BLOCKER_REFERENCES,
      id,
      id,
      id,
    );
    return true;
  }

  return db.transactionAsync(applyDelete,)
    .immediate();
}
