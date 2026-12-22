/**
 Client entry for the terminal recording player page.
 
 Validates the query path, fetches the cast from the repository's `main` branch
 under the byte cap, verifies the cast before it reaches the player, and wires
 the accessible start, pause, speed, copy and theme controls. The player is
 always created without an autoplay option, so playback starts only from a
 reader's button press or key.
 
 @module
 */

import {
  parseRecordingRequest,
} from '../recording-path.ts';
import {
  missingRecordingMessage,
  refusedPathMessage,
} from '../messages.ts';
import {
  copyVisibleText,
} from './copy-text.ts';
import {
  copyButton,
  speedButtons,
  startButton,
} from './dom.ts';
import {
  fetchCastResponse,
  validateResponseCast,
} from './loading.ts';
import {
  changeSpeed,
  createPlayer,
  rebuildForColorScheme,
  togglePlayback,
} from './player.ts';
import {
  colorSchemeQuery,
  state,
} from './state.ts';
import {
  showError,
  showLoading,
} from './ui.ts';

/**
 Loads the recording named by the page URL and prepares its player.
 */
async function initializePage(): Promise<void> {
  /**
   Request parsed from the raw page query string.
   */
  const request = parseRecordingRequest(globalThis.location
    .search,);
  if (request.kind === 'missing') {
    showError({ message: missingRecordingMessage(), },);
    return;
  }
  if (request.kind === 'refused') {
    showError({
      message: refusedPathMessage({
        raw: request.raw,
        reason: request.reason,
      },),
    },);
    return;
  }
  /**
   Accepted repository-relative recording path.
   */
  const recordingPath = request.path;
  state.path = recordingPath;
  document.title = `${recordingPath} - Monochromatic terminal recordings`;
  showLoading({ recordingPath, },);
  /**
   Fetch outcome for the recording file.
   */
  const fetched = await fetchCastResponse({ recordingPath, },);
  if (fetched.kind === 'error') {
    showError({ message: fetched.message, },);
    return;
  }
  /**
   Validation outcome for the fetched cast.
   */
  const validated = await validateResponseCast({
    recordingPath,
    response: fetched.response,
  },);
  if (validated.kind === 'error') {
    showError({ message: validated.message, },);
    return;
  }
  state.castText = validated.cast
    .text;
  createPlayer({
    recordingPath,
    castText: validated.cast
      .text,
    speed: state.speed,
    startAt: 0,
    resumePlaying: false,
  },);
}

startButton.addEventListener(
  'click',
  function handleStartClick(): void {
    void togglePlayback();
  },
);

copyButton.addEventListener(
  'click',
  function handleCopyClick(): void {
    void copyVisibleText();
  },
);

for (const button of speedButtons) {
  button.addEventListener(
    'click',
    function handleSpeedClick(): void {
    /**
     Raw speed text on this button.
     */
      const speedText = button.dataset
        .speed;
      if (speedText === undefined) {
        return;
      }
    /**
     Numeric speed multiplier chosen by this button.
     */
      const speed = Number(speedText,);
      if (!Number.isFinite(speed,)) {
        return;
      }
      if (speed <= 0) {
        return;
      }
      changeSpeed({ speed, },);
    },
  );
}

colorSchemeQuery.addEventListener(
  'change',
  function handleColorSchemeChange(): void {
    rebuildForColorScheme();
  },
);

await initializePage();
