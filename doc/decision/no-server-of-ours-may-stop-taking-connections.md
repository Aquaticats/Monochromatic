# No server of ours may stop taking connections

## What the owner decided

On 2027-01-01 at about 23:05 -05:00,
after reading that a command waits up to five seconds when the commit service takes nobody:
"Does it make sense for the service to be able to get into such a state?
I suppose not."

A minute later:
"Use tests or something to ensure it can't get into that state ever.
In fact,
apply this to every service."

## What it means

**Written by Claude**;
the owner can change any of it.

A server takes a connection and says something to it within a short time,
whatever else it is doing.
"Something" can be that it is full,
or that it is ending.
A client never sits in front of a door nobody opens.

That has to hold in each of these states,
and a test starts the real program and brings it into each of them:

- all the work the server does at once is stuck;
- more clients than it can serve have connected and say nothing,
  or stop in the middle of a message;
- it has no open file left;
- the system gives it no further thread;
- it has just started,
  and is not ready for work yet;
- it is ending,
  and still waits for work it began.

One check holds these states and every server uses it,
so a new server gets all of them at once.
The code that takes connections stands in one library,
and a program of ours that listens by other means is an error the linter names.

## What no test can promise

The system can stop a whole process:
by a signal,
in a debugger,
or for as long as its memory comes back from the disk.
Nothing in the process runs then,
so nothing in it can answer.
For that case the client keeps its own bound,
sleeps while it waits,
and says what it waited for.

## Left out for now

`package/agent-wall` listens too.
Its owner keeps work on it on hold,
so it is named here and not changed.
