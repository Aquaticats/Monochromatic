/**
 Name of the user unit mvm runs libvirt's session daemon in, without `.service`.

 All clients of the user session share this service. A second `systemd-run`
 for the same name fails and mvm waits for the daemon the first starter began.
 Keep the name independent of per-user paths so a caller can identify the
 shared service without loading a guest's configuration.
 */
export const SESSION_DAEMON_UNIT = 'mvm-libvirt-session';
