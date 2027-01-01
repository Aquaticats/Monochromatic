/**
 The word every unit of this package that must outlive the kernel's kill of one of its processes is given, and what each state of
 the setting does (`systemd.service(5)`, `OOMPolicy=`, of systemd 262):

 - `continue`: "If set to continue and a process in the unit is killed by the OOM killer, this is logged but the unit continues
   running."
 - `stop`, the default: "If set to stop the event is logged and the unit's processes are terminated cleanly by the service manager."
 - `kill`: "the kernel is instructed to kill all remaining processes of the unit too, by setting the memory.oom.group attribute to
   1".

 A unit is given `continue` when the process the kernel kills is one piece of work the unit supervises, so the work has to be
 reported as failed and the unit has to go on: a run's agent reads a command that was killed and writes a better one, a batch
 reports the entry whose launcher was killed and starts the rest, and a pass over Pi's plugins names the plugin whose build was
 killed.

 A unit whose whole answer is void once a process of it was killed keeps the default: the write-and-sync probe stops rather than
 write a reading taken beside a killed arm, and its own fail rule is what a reader sees.

 @module
 */

/**
 What the manager does when the kernel kills one process of a unit that must go on: log it and leave the unit running.
 */
export const OOM_POLICY_OF_A_UNIT = 'continue';
