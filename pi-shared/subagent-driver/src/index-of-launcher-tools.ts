/**
 The library surface of the commands that steer a run and read what it answered, kept in a file of its own so the package's index
 stays within the line budget a file is allowed.

 These were the last functions of the coordinating session's scratch launcher: reading a run's whole report out of its session,
 listing the branches of finished rounds that the integration lacks, publishing a note into a run's inbox, and reading back whether
 Pi took it (`gh issue view 6370`). Their tests read this surface, so a refusal a command cannot reach is still read: an inbox note
 whose name is no single entry, and a feed line whose fields are not the ones the driver writes.

 @module
 */

export {
  NoteNotPublishedError,
  inboxOf,
  publishNote,
} from './a-note-put-in-a-runs-inbox.ts';
export {
  RUN_FEED_FILE_NAME,
  RUN_INBOX_FOLDER_NAME,
} from './names-in-a-run-folder.ts';
export {
  MILLISECONDS_PER_FEED_SECOND,
  type SentNote,
  notesInFeed,
  sentNoteLineOf,
  waitingNoteLineOf,
  waitingNotesOf,
} from './notes-a-run-was-sent.ts';
export {
  type UnmergedBranch,
  noBranchLineOf,
  promptedRoundOf,
  unmergedBranchesOf,
  unmergedLineOf,
} from './unmerged-branches-of-finished-rounds.ts';
export {
  type WholeFinalMessage,
  wholeFinalMessageOf,
  wholeMessageLinesOf,
} from './whole-final-message-of-a-run.ts';
