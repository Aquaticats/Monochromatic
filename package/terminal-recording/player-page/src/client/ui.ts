/**
 Reader-facing status, control and error updates for the player page.
 
 @module
 */

import {
  copyButton,
  copyStatus,
  errorMessage,
  errorPanel,
  playerHost,
  speedButtons,
  speedControls,
  startButton,
  statusLine,
} from './dom.ts';
import {
  state,
} from './state.ts';

/**
 Status text shown while the cast is being fetched.
 */
const LOADING_TEXT: string = 'Loading recording...';

/**
 Status text shown once a recording is loaded but not started.
 */
const READY_TEXT: string = 'Recording loaded. Press Play recording to start.';

/**
 Start button label while playback is stopped.
 */
const PLAY_LABEL: string = 'Play recording';

/**
 Start button label while playback is running.
 */
const PAUSE_LABEL: string = 'Pause recording';

/**
 Enables or disables every playback, copy and speed control.
 
 @param enabled - whether the recording controls may be used
 
 @internal
 */
export function setControlsEnabled({ enabled, }: {
  readonly enabled: boolean;
},): void {
  startButton.disabled = !enabled;
  copyButton.disabled = !enabled;
  speedControls.disabled = !enabled;
}

/**
 Updates the speed buttons' pressed state for one multiplier.
 
 @param speed - selected speed multiplier
 
 @internal
 */
export function showSelectedSpeed({ speed, }: {
  readonly speed: number;
},): void {
  for (const button of speedButtons) {
    /**
     Raw speed value carried by this button.
     */
    const speedText = button.dataset
      .speed;
    if (speedText === undefined) {
      button.setAttribute(
        'aria-pressed',
        'false',
      );
      continue;
    }
    /**
     Numeric multiplier this button selects.
     */
    const buttonSpeed = Number(speedText,);
    button.setAttribute(
      'aria-pressed',
      String(buttonSpeed === speed),
    );
  }
}

/**
 Updates the start button label and playback state flag.
 
 @param playing - whether playback is running
 */
function setPlaying({ playing, }: {
  readonly playing: boolean;
},): void {
  state.playing = playing;
  startButton.textContent = playing ? PAUSE_LABEL : PLAY_LABEL;
}

/**
 Shows a reader-facing error and removes any player from the page.
 
 @param message - plain-text failure message
 
 @internal
 */
export function showError({ message, }: {
  readonly message: string;
},): void {
  state.player
    ?.dispose();
  delete state.player;
  playerHost.replaceChildren();
  setPlaying({ playing: false, },);
  setControlsEnabled({ enabled: false, },);
  statusLine.hidden = true;
  copyStatus.textContent = '';
  errorMessage.textContent = message;
  errorPanel.hidden = false;
}

/**
 Shows the loading status while hiding any previous error.
 
 @param recordingPath - accepted recording path being fetched
 
 @internal
 */
export function showLoading({ recordingPath, }: {
  readonly recordingPath: string;
},): void {
  errorPanel.hidden = true;
  errorMessage.textContent = '';
  statusLine.hidden = false;
  statusLine.textContent = `${LOADING_TEXT} ${recordingPath}`;
}

/**
 Shows that the recording is loaded and waiting for the reader to start it.
 
 @internal
 */
export function showReady(): void {
  setPlaying({ playing: false, },);
  statusLine.hidden = false;
  statusLine.textContent = READY_TEXT;
}

/**
 Shows that playback is running.
 
 @internal
 */
export function showPlaying(): void {
  setPlaying({ playing: true, },);
  statusLine.hidden = false;
  statusLine.textContent = 'Playing recording.';
}

/**
 Shows that playback is paused.
 
 @internal
 */
export function showPaused(): void {
  setPlaying({ playing: false, },);
  statusLine.hidden = false;
  statusLine.textContent = 'Paused.';
}

/**
 Shows that playback reached the end of the recording.
 
 @internal
 */
export function showEnded(): void {
  setPlaying({ playing: false, },);
  statusLine.hidden = false;
  statusLine.textContent = 'Recording ended.';
}

/**
 Sets the copy button's live status line.
 
 @param text - plain-text copy result
 
 @internal
 */
export function setCopyStatus({ text, }: {
  readonly text: string;
},): void {
  copyStatus.textContent = text;
}

/**
 Clears the copy button's live status line.
 
 @internal
 */
export function clearCopyStatus(): void {
  copyStatus.textContent = '';
}
