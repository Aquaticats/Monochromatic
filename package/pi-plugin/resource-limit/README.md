# Resource limits for Pi

This package implements the [session and command limits](../../../doc/planning/pi-resource-limited-execution.md)
for Pi on Linux.
The command and process profiles sit under one independent slice per terminal session.

The scope monitor is a private executable.
It checks its actual control group and working directory before it tells the controller that it is ready.
Only a reply from that launch's controller permits it to start the requested program.
It remains in the scope to report the exit status and memory events before the scope can disappear.

The launcher and global activation are still in development.
The driver for Pi subagents continues to manage its own runs.
