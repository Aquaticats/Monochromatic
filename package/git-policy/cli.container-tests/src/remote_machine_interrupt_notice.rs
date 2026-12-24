//! Deletion request lines and the interrupt notice watch.

/// The command that deletes one machine,
/// spelled as a person types it.
pub fn delete_request_of(
    name: &str,
    remove_words: &[String],
) -> String {
    return format!("mvm {} destroy {name}", remove_words.join(" "));
}

/// The notice printed when a signal ends a call.
pub fn interrupt_notice_line(
    signal: &str,
    name: &str,
    provider: &str,
    remove_words: &[String],
) -> String {
    return format!(
        "git-policy rented machine: {signal} ended this call, so '{name}' stands on the {provider} provider; delete it with: {}",
        delete_request_of(name, remove_words)
    );
}

/// The signal names whose arrival ends a call before its action answers.
pub const INTERRUPT_SIGNALS: [&str; 3] = ["SIGHUP", "SIGINT", "SIGTERM"];

/// A signal watcher injected by the process host.
pub trait InterruptSignalRegistrar {
    /// What:
    ///  `fn register` installs one handler for the named interrupt signal on the injected process host.
    /// Why:
    ///  the watch asks the host for all three signals before a machine call starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.on(signal, handler);
    /// ```
    fn register(
        &mut self,
        signal: &str,
    );
    /// What:
    ///  `fn unregister` removes the handler for the named signal so its default action returns.
    /// Why:
    ///  the watch removes its handlers when the call ends or its guard drops.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.off(signal, handler);
    /// ```
    fn unregister(
        &mut self,
        signal: &str,
    );
}

/// The watch a call keeps so an interrupt names the standing machine.
pub struct InterruptWatch<'a, R: InterruptSignalRegistrar> {
    /// The injected host that installs and removes the signal handlers.
    registrar: &'a mut R,
    /// Whether the three handlers are currently installed,
    /// so a second dispose removes nothing.
    installed: bool,
}

/// Installs the three interrupt handlers and removes them on dispose.
impl<'a, R: InterruptSignalRegistrar> InterruptWatch<'a, R> {
    /// Install handlers for the three interrupt signals.
    pub fn install(registrar: &'a mut R) -> Self {
        for signal in INTERRUPT_SIGNALS {
            registrar.register(signal);
        }
        return Self {
            registrar,
            installed: true,
        };
    }

    /// Remove the handlers,
    /// so a later signal has its default action.
    pub fn dispose(&mut self) {
        if !self.installed {
            return;
        }
        for signal in INTERRUPT_SIGNALS {
            self.registrar.unregister(signal);
        }
        self.installed = false;
    }
}

/// Removes the watch's signal handlers when the guard leaves its scope.
impl<R: InterruptSignalRegistrar> Drop for InterruptWatch<'_, R> {
    /// What:
    ///  `fn drop` calls the watch's own dispose so an early return or panic still removes the handlers.
    /// Why:
    ///  a leftover handler would keep the host's default signal action from returning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { this.dispose(); }
    /// ```
    fn drop(&mut self) {
        self.dispose();
    }
}
