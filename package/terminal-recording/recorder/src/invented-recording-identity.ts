/**
 The invented recording identity every cast shows: user, host name, home
 folder and shell. None of it comes from the host, so scenario files and
 shell start files can name it without reading the workstation.
 */

/**
 The invented identity every recording shows: user, host name, home folder
 and shell. None of it comes from the host.
 */
export const INVENTED_IDENTITY = {
  user: 'recorder',
  hostname: 'recording',
  home: '/home/recorder',
  shell: '/bin/bash',
} as const;

/**
 Prompt the invented bash shell shows, with `\w` expanding to the current
 folder and `\$` to `$` for the invented non-root user.
 */
export const INVENTED_PROMPT: string = String.raw`recorder@recording:\w\$ `;

/**
 Runtime folder the invented user owns inside the throwaway home.

 Programs that keep runtime sockets or private per-run folders, such as shell
 prompts, expect an absolute `XDG_RUNTIME_DIR` that exists and belongs to the
 user. The recording shell start-up creates it with owner-only permissions.
 */
export const INVENTED_RUNTIME_DIRECTORY = '/home/recorder/.run';
