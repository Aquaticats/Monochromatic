# The client and the server of mvm

How [the decision for one server for each account](../decision/mvm-has-one-server-for-each-account-like-bazel.md)
is built.
Written by Claude;
the order and the cuts are Claude's choice.

## How one command goes

1.  `mvm` starts,
    finds the server of this account or starts it,
    and waits until it answers.
2.  It sends its words,
    its environment,
    its working folder and its open input,
    output and error.
    On Linux and macOS the open files themselves go over,
    so the server writes straight to the terminal;
    on Windows the client passes the bytes on.
3.  The server answers the command beside all others that run.
4.  Ctrl-C reaches the client,
    which tells the server to end this command.
5.  The client ends with the status the server names.
6.  Where no server can run,
    the same code answers inside the client.
    A command never fails because there is no server.

As long as the TypeScript program exists,
the client hands it what the Rust program does not answer,
as it does today,
and the files both programs read stay as they are.

## What the server keeps

- Open connections to the providers and their sign-ins.
- What a listing said,
  as long as nothing changed it.
- The names that are in use,
  with the run each belongs to.
- Runs,
  their output and their machines,
  also when no client looks.
- One tunnel for each machine at Google.
- The work nobody waits for:
  ending machines of ended runs,
  removing stored images after a day,
  baking new ones.

What must outlive a power loss stands in files:
which machine belongs to which run.
A server that starts reads them,
ends what belongs to nobody and goes on with what still runs.

## Order

Each step works alone and is landed alone.

1.  What every client and server needs gets packages of its own,
    cut so that one can be used without the others:
    the connection with its check of the other side,
    messages and passed open files;
    the life of a server
    (found or started,
    one for each account,
    idle end,
    giving way to another build);
    and something that runs while nobody looks,
    with its output kept and shown to who comes later.
    For Linux,
    macOS and Windows.
    What is there already is looked at first and changed where it is not good enough:
    `starting-and-watching-programs`,
    `browser-selector/shared-by-client-and-server`,
    the commit service of the Git program and the secret store.
    The browser selector moves onto them first.
2.  Every answer in `package/mvm/cli-rust` takes what belongs to the caller as an argument:
    environment,
    working folder,
    streams and the wish to end.
    91 reads of the environment stand in 46 files there.
3.  The server and `mvm shutdown`,
    with `list` as the first command it answers.
4.  Connections,
    sign-ins and listings are kept.
5.  `exec`,
    `create` and `destroy` go through the server.
6.  A run goes on in the server when nobody looks,
    and `mvm attach` shows it.
    This works for every command,
    and `run-commit` uses it from outside:
    it is [a program of its own](../decision/run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md),
    and `mvm` knows nothing of Git.
7.  Tunnels,
    cleanups and bakes move in,
    and the detached helpers go.
8.  The MCP server of mvm becomes a client.

## What is no longer built

- The take-over of a dead owner's name in Rust:
  the server knows who holds a name.
  The TypeScript program keeps its own as long as it exists.
- Detached helpers in Rust.

## What has to be shown

- Two commands at once do not wait for each other.
- A killed client leaves its run going,
  and `mvm attach` shows all of its output.
- A killed server loses no machine:
  the next command finds it.
- An update while runs go loses none of them.
- `mvm list` is not slower than without a server,
  also for the first command that has to start it.
- Memory with thirty runs at once,
  before and after.
- Two people on one computer do not reach each other's server.
