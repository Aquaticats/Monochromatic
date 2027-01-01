/**
 Library entry for the terminal recording player page.
 
 Exports the query path check, cast bounds and validation, reader-facing error
 messages, player options, pinned vendor metadata and static page renderer so
 the package's unit tests cover them through the built artifact.
 
 @module
 */

export {
  readResponseTextWithByteLimit,
} from './cast-fetch.ts';
export {
  CastTooLargeError,
  MalformedCastError,
} from './cast-errors.ts';
export {
  ASCIICAST_VERSION_2,
  ASCIICAST_VERSION_3,
  MAX_CAST_BYTES,
  MAX_CAST_COLUMNS,
  MAX_CAST_EVENTS,
  MAX_CAST_ROWS,
  MINIMUM_EVENT_TIME,
  MINIMUM_TERMINAL_SIZE,
} from './cast-limits.ts';
export {
  validateCastText,
  type ValidatedCast,
} from './cast-validation.ts';
export {
  loadFailedMessage,
  malformedRecordingMessage,
  missingFileMessage,
  missingRecordingMessage,
  playerFailedMessage,
  refusedPathMessage,
  tooLargeRecordingMessage,
} from './messages.ts';
export {
  renderPage,
} from './page.ts';
export {
  playerOptions,
  type PlayerOptions,
} from './player-options.ts';
export {
  isAcceptedRecordingPath,
  parseRecordingRequest,
  RECORDING_RAW_BASE_URL,
  recordingRawUrl,
  REPOSITORY_URL,
  type RecordingRequest,
} from './recording-path.ts';
export {
  ASCIINEMA_PLAYER_CSS_SHA256,
  ASCIINEMA_PLAYER_MIN_JS_SHA256,
  ASCIINEMA_PLAYER_SCRIPT_FILE,
  ASCIINEMA_PLAYER_STYLESHEET_FILE,
  ASCIINEMA_PLAYER_VERSION,
  THIRD_PARTY_NOTICES_FILE,
} from './vendor.ts';
