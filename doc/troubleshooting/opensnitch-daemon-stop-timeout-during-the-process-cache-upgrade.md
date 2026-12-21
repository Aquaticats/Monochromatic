# OpenSnitch 1.9.0 timed out stopping the old daemon on 2026-12-20T19:17:04-05:00

## Symptom

During the [process cache upgrade][upgrade],
systemd logged `Stopping Application firewall OpenSnitch...` at 19:17:04.
The old daemon printed `Timed out while sending packet to queue channel 2574165786` seven times that second.
At 19:17:14 systemd reported `State 'stop-sigterm' timed out. Killing.` and sent `SIGKILL`.
At 19:17:24 it reported `Processes still around after SIGKILL. Ignoring.`.
At 19:17:34 it logged `Failed with result 'timeout'.` for the stop and started the new daemon.
All times are local with offset `-05:00`.

## Root cause and limits

The old package was `opensnitch-git 1.8.0.r224.a1353848-1`.
Its configured stop timeout and the daemon's own exit timer were both 10 seconds.
`systemctl cat opensnitchd.service` showed `TimeoutStopSec=10`.
The daemon log contained `[REVIEW] closing due to timeout` in the same second as systemd's kill.
[The signal handler in `daemon/main.go:251-268`][shutdown] schedules that message on cancellation.

```go
// daemon/main.go
cancel()
time.AfterFunc(10*time.Second, func() {
    log.Error("[REVIEW] closing due to timeout")
    os.Exit(0)
})
```

[The queue message in `daemon/netfilter/queue.go:233-246`][queue] names a different timer.

```go
// daemon/netfilter/queue.go
case <-time.After(1 * time.Millisecond):
    fmt.Fprintf(os.Stderr, "Timed out while sending packet to queue channel %d\n", idx)
```

No shutdown stack was captured.
The messages do not identify what held up cleanup or how long traffic went without verdicts.
The process cache patch touched neither timer.

## Verification and recovery

Codex read the following records of the authorized upgrade.

```sh
# doc/troubleshooting/opensnitch-daemon-stop-timeout-during-the-process-cache-upgrade.md
sudo journalctl --unit=opensnitchd --since='2026-12-20 19:17:00' --until='2026-12-20 19:17:40'
sudo rg 'closing due to timeout|UI connected' /var/log/opensnitchd.log
systemctl show opensnitchd.service --property=MainPID,ActiveState,NRestarts
sudo nft --stateless list table inet opensnitch | sha256sum
```

PID 145231 exited.
Only PID 1995057 remained as `opensnitchd`.
The UI reconnected at 19:17:35.
After the restart the stateless firewall table matched its pre-upgrade digest,
and queue zero progressed without a recorded drop.
A successful restart return alone would have missed the failed stop.
Codex left timeouts unchanged.
No separate fix was authorized or tested.

## Upstream filing decision

No filing for this observation.
There is no repeatable shutdown case,
established upstream cause,
or tested fix.
The daemon was already carrying the incident's history when stopped.
Repeating a live firewall interruption would risk losing decisions.
Any further shutdown test belongs in a disposable guest.

[upgrade]: opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
[shutdown]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L251-L268
[queue]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/netfilter/queue.go#L233-L246
