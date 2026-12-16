/**
 Task mutation operations against the SQLite database.
 
 Read-only query functions are in `tasks-queries.ts`.
 Timer and completion operations are in `tasks-timer.ts`.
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
  type TaskRow,
} from './tasks-helpers.ts';
import { getTaskById, } from './tasks-queries.ts';
import {
  SQL_DELETE_TASK,
  SQL_INSERT_TASK,
  SQL_REMOVE_BLOCKER_REFERENCES,
  SQL_SELECT_TASK_BY_ID,
  SQL_UPDATE_TASK,
} from './tasks-sql.ts';

export type {
  BlockerSummary,
  CompleteTaskResult,
} from './tasks-helpers.ts';
export { getTaskById, } from './tasks-queries.ts';
export {
  completeTask,
  startTaskTimer,
  stopTaskTimer,
} from './tasks-timer.ts';

/**
 Inserts a new task with a generated UUID and a {@link nowIso} timestamp,
 normalizing array fields with {@link normalizeStringArray}.
 
 @param input - Task creation payload (only `title` is required)
 
 @returns Freshly created task read back from the database
 
 @throws When {@link getTaskById} returns {@link TASK_NOT_FOUND} for the read-back (should never happen)
 
 @example
 ```ts
 const task = await createTask({ title: 'Buy groceries' });
 ```
 */
export async function createTask(input: TaskCreateInput,): Promise<Task> {
  /**
   Fresh UUID used as both the primary key and the read-back lookup key.
   */
  const id = crypto.randomUUID();
  /**
   Captured once so `created_at` and `updated_at` start at the same value.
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
   Read-back so callers receive the canonical row including server-applied defaults.
   */
  const createdTask = await getTaskById(id,);
  if (createdTask === TASK_NOT_FOUND)
    throw new Error('Failed to read created task',);

  return createdTask;
}

/**
 Applies a partial update to an existing task, normalizing array fields via
 {@link normalizeStringArray} and stamping a fresh {@link nowIso} timestamp.
 
 @param id - Task UUID
 
 @param input - Fields to update (omitted fields keep their current value)
 
 @returns Updated task, or {@link TASK_NOT_FOUND} when the ID does not exist
 
 @example
 ```ts
 const task = await updateTask({ id: 'abc-123', input: { title: 'Updated title', }, });
 ```
 */
export function updateTask({
  id,
  input,
}: {
  readonly id: string;
  readonly input: TaskUpdateInput;
},): Promise<Task | typeof TASK_NOT_FOUND> {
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
     Merged shape: input wins, falling back to the current row, with a fresh updated-at.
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
 const deleted = await deleteTask('abc-123');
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
