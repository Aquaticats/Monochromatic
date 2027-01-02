/**
 The shell script that runs inside the container of the container proof: waits for its managers, installs the locked Node, copies
 the staged checkout, installs the units, asks the service, replaces its bundle, kills it, asks again, and uninstalls.

 The placeholders are filled with this run's paths and Node artifact instead of JavaScript template expressions, so the shell's own
 `$var` and `${var}` stay as written.
 */
export const CONTAINER_SCRIPT: string = String.raw`set -eu
echo 'STEP wait-system-manager'
for step in $(seq 1 240); do
  state=$(systemctl is-system-running 2>/dev/null || true)
  if [ "$state" = running ] || [ "$state" = degraded ]; then break; fi
  sleep 0.5
done
state=$(systemctl is-system-running 2>/dev/null || true)
case "$state" in
  running|degraded) ;;
  *) echo "the system manager never became ready: $state"; exit 1 ;;
esac
echo 'STEP user-manager'
export HOME=/root XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus
mkdir --parents /run/user/0/systemd/user /root/checkout/package/desktop-notification/core/src/bin /root/.config/systemd/user
chmod 700 /run/user/0
ulimit -n 65536
/usr/sbin/dbus-daemon --session --address=unix:path=/run/user/0/bus --nofork --nopidfile --syslog-only --fork
/usr/lib/systemd/systemd --user >/run/user/0/user-manager.log 2>&1 &
for step in $(seq 1 200); do [ -S /run/user/0/systemd/private ] && break; sleep 0.1; done
systemctl --user is-system-running --wait || true
echo 'STEP node'
if [ ! -e /usr/lib/libatomic.so.1 ]; then
  pacman --disable-sandbox --sync --refresh --noconfirm --needed libatomic
fi
mkdir --parents /root/node
curl --fail --silent --show-error --location --output /root/node.tar.gz '%NODE_URL%'
echo '%NODE_SHA%  /root/node.tar.gz' | sha256sum --check
tar --extract --file /root/node.tar.gz --directory /root/node --strip-components=1
ln --symbolic --force /root/node/bin/node /usr/local/bin/node
node --version
echo 'STEP checkout'
mkdir --parents /root/checkout
cp -R /mnt/staged/. /root/checkout/
: > /root/checkout/package/desktop-notification/core/src/bin/post-notification.ts
echo 'STEP install'
node /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --install --repository /root/checkout --home /root
[ "$(systemctl --user is-active claude-code-hooks.socket)" = active ] || { echo 'the socket is not active after install'; exit 1; }
[ "$(systemctl --user is-active claude-code-hooks.service || true)" != active ] || { echo 'the service ran before the first question'; exit 1; }
ask() {
  curl --silent --show-error --header 'content-type: application/json' --data '{"hook_event_name":"PreToolUse","session_id":"container-check","transcript_path":"","cwd":"/","permission_mode":"default","tool_name":"Bash","tool_input":{"command":"true"},"tool_use_id":"container-check"}' http://127.0.0.1:%PORT%/guardrail
}
echo 'STEP ask-first'
body=$(ask)
[ "$body" = '{}' ] || { echo "the first question answered: $body"; exit 1; }
pid1=$(systemctl --user show --property=MainPID --value claude-code-hooks.service)
[ -n "$pid1" ] && [ "$pid1" != 0 ] || { echo "no main process after the first question: $pid1"; exit 1; }
echo "pid1=$pid1"
echo 'STEP check'
check_output=$(node /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --check --repository /root/checkout --home /root 2>&1)
echo "$check_output"
echo "$check_output" | grep --fixed-strings 'the hooks service stands' >/dev/null || { echo "the check did not report a standing service: $check_output"; exit 1; }
echo 'STEP replace-bundle'
cp /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs.new
mv /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs.new /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs
now=$pid1
for step in $(seq 1 75); do
  now=$(systemctl --user show --property=MainPID --value claude-code-hooks.service || true)
  if [ -z "$now" ] || [ "$now" = 0 ]; then break; fi
  sleep 0.2
done
[ -z "$now" ] || [ "$now" = 0 ] || { echo "the service did not retire after its bundle was replaced: $now"; exit 1; }
echo 'STEP ask-after-replace'
body=$(ask)
[ "$body" = '{}' ] || { echo "the question after the replacement answered: $body"; exit 1; }
pid2=$(systemctl --user show --property=MainPID --value claude-code-hooks.service)
[ -n "$pid2" ] && [ "$pid2" != 0 ] || { echo "no main process after the replacement: $pid2"; exit 1; }
[ "$pid2" != "$pid1" ] || { echo "the same process $pid2 answered after the replacement"; exit 1; }
echo "pid2=$pid2"
echo 'STEP kill'
kill -9 "$pid2"
now=$pid2
for step in $(seq 1 75); do
  now=$(systemctl --user show --property=MainPID --value claude-code-hooks.service || true)
  if [ -z "$now" ] || [ "$now" = 0 ]; then break; fi
  sleep 0.2
done
echo 'STEP ask-after-kill'
body=$(ask)
[ "$body" = '{}' ] || { echo "the question after the kill answered: $body"; exit 1; }
pid3=$(systemctl --user show --property=MainPID --value claude-code-hooks.service)
[ -n "$pid3" ] && [ "$pid3" != 0 ] || { echo "no main process after the kill: $pid3"; exit 1; }
[ "$pid3" != "$pid2" ] || { echo "the killed process $pid2 still answered"; exit 1; }
echo "pid3=$pid3"
echo 'STEP uninstall'
node /root/checkout/package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --uninstall --repository /root/checkout --home /root
left=$(find /root/.config/systemd/user -name 'claude-code-hooks*' -print 2>/dev/null || true)
[ -z "$left" ] || { echo "unit files are left after uninstall: $left"; exit 1; }
[ "$(systemctl --user is-active claude-code-hooks.socket || true)" != active ] || { echo 'the socket is still active after uninstall'; exit 1; }
[ "$(systemctl --user is-enabled claude-code-hooks.socket || true)" != enabled ] || { echo 'the socket is still enabled after uninstall'; exit 1; }
echo 'PASS'
`;
