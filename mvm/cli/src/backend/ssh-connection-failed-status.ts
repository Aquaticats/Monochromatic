/**
 The exit status `ssh` gives when its own connection failed or was lost, so that it says nothing about the guest's command.

 @module
 */

/**
 Exit status of `ssh` for its own failure: "ssh exits with the exit status of the remote command or with 255 if an error
 occurred" (`man ssh`, "EXIT STATUS").
 */
export const SSH_CONNECTION_FAILED_EXIT_STATUS = 255;
