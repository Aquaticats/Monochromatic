#!/bin/sh
# A hand-written stand-in for `systemctl` and `loginctl`, started through a link of either name.
# It writes every call to $STAND_IN_STATE/calls and answers from files the test puts in that folder:
#   held-timer, held-service  one line each, as `systemctl --user list-units` prints a unit the manager holds
#   lets-go                   after a stop the timer's line, after a reset-failed the service's, is no longer listed
#   keeps-service             the service's line stays listed all the same
#   no-answer                 list-units fails the way a manager that cannot be reached does
state="$STAND_IN_STATE"
printf '%s %s\n' "${0##*/}" "$*" >> "$state/calls"
listed() {
  if [ -e "$state/held-$1" ] && ! [ -e "$state/let-go-of-$1" ]; then cat "$state/held-$1"; fi
}
case " $* " in
  *" show-user "*)
    printf 'Linger=yes\n'
    ;;
  *" list-units "*)
    if [ -e "$state/no-answer" ]; then
      printf 'Failed to connect to bus: No such file or directory\n' >&2
      exit 1
    fi
    listed timer
    listed service
    ;;
  *" reset-failed "*)
    if [ -e "$state/lets-go" ] && ! [ -e "$state/keeps-service" ]; then : > "$state/let-go-of-service"; fi
    ;;
  *" stop "*)
    if [ -e "$state/lets-go" ]; then : > "$state/let-go-of-timer"; fi
    ;;
esac
exit 0
