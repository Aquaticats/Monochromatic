/**
 The library surface of the agent watch and the send-back of an ended agent: the session's state files, the keys, handled and
 twin-name rules, the silent and spinning findings, the seven-day turn cap, the whole send-back brief, and the turn-cap rule of the
 watch.

 Both commands were scripts of the coordinating session's scratch folder until this surface took their rules
 (`wait-leaving-out-the-ended.py` and `send-back.py`), so no day-old cleaner stops them (`gh issue 6893`).

 @module
 */

export {
  DEFAULT_PROCESS_FOLDER,
  PROCESS_FOLDER_VARIABLE,
  type AgentWatchLookRequest,
  agentWatchLook,
  processFolderOf,
} from './agent-watch-look.ts';
export {
  ENDED_NOT_MERGED_FILE_NAME,
  HANDLED_FILE_NAME,
  KEYS_FILE_NAME,
  SENT_BACK_ON_TURN_CAP_FILE_NAME,
  SILENT_TOLD_FILE_NAME,
  SPINNING_TOLD_FILE_NAME,
  jsonStateOf,
  sentBackOnTurnCapOf,
  silentToldOf,
  spinningToldOf,
  stateFileIn,
  wordsOfStateFile,
  writeJsonStateWhole,
} from './agent-watch-state-files.ts';
export {
  SEND_BACK_HEAD,
  SEND_BACK_TAIL,
  TURN_CAP_CONTINUE_BRIEF,
} from './briefs/send-back-template.ts';
export {
  TWIN_SUMMARY_FRESH_DAYS,
  endedKeysOf,
  runFoldersOfKey,
  twinNamesOf,
} from './keys-and-twins-of-a-session.ts';
export {
  SILENT_MINUTES,
  SILENT_TELL_MINUTES,
  SPINNING_AVERAGE_PROCESSORS,
  SPINNING_KEPT_TELLS,
  SPINNING_MINIMUM_SECONDS,
  SPINNING_WORKTREE_MARKER,
  programOfPsLine,
  silentLinesOf,
  spinningLinesOf,
} from './silent-and-spinning-agents.ts';
export {
  SEND_BACK_TURN_CAP_FALLBACK,
  TURN_CAP_WINDOW_DAYS,
  type SendBackTurnCapSample,
  finishedTurnsInTheWindow,
  turnCapOfASendBack,
} from './turn-cap-of-a-send-back.ts';
export {
  AGENT_WATCH_PERIOD_SECONDS,
  AGENT_WATCH_USAGE,
  type AgentWatchOptions,
  AgentWatchOptionsError,
  parseAgentWatchOptions,
} from './parse-agent-watch-options.ts';
export {
  SEND_BACK_USAGE,
  type SendBackOptions,
  SendBackOptionsError,
  parseSendBackOptions,
} from './parse-send-back-options.ts';
export {
  branchInRefs,
  branchInWorktreeList,
  branchOfAnAgent,
} from './branch-of-an-ended-agent.ts';
export {
  LAUNCH_STDERR_CHARACTERS,
  RUN_NAME_KEY_CHARACTERS,
  SendBackOfAnEndedAgentError,
  WHOLE_BRIEF_EXTENSION,
  keyOfRunName,
  removeKeyFromWordFile,
  runNumberInFolder,
  sentBackLineOf,
  sessionFileOfNewestRun,
  wholeBriefFileOf,
  wholeBriefOf,
} from './send-back-of-an-ended-agent.ts';
export {
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_IO_WEIGHT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
  RUN_UNIT_CPU_PERCENT,
  RUN_UNIT_MEMORY,
  RUN_UNIT_TASK_COUNT,
  RUN_WALL_SECONDS,
  SEND_BACK_MODEL,
  SEND_BACK_PROVIDER,
  type SendBackLaunchRequest,
  type SendBackLaunchRun,
  type SendBackLaunchUnit,
  sendBackLaunchCommandOf,
  sendBackLaunchUnitNameOf,
} from './send-back-launch-command.ts';
export {
  FAILURE_TEXT_CHARACTERS,
  type EndedFolder,
  type SendBackRunner,
  endReasonOfSummary,
  newestSummaryOfKey,
  sendBackTurnCappedAgents,
} from './turn-capped-agents-of-a-watch.ts';
export {
  AGENT_WATCH_DEADLINE_LINE,
  type AgentWatchLook,
  type AgentWatchWaitEnding,
  type AgentWatchWaitRequest,
  waitForAgentFindings,
} from './wait-for-agent-findings.ts';
