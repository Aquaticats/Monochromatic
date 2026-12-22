//! Deletion request lines and the interrupt notice watch.

/// The command that deletes one machine,
/// spelled as a person types it.
pub fn delete_request_of(name: &str, remove_words: &[String]) -> String {
    return format!("mvm {} destroy {name}", remove_words.join(" "));
}

/// The notice printed when a signal ends a call.
pub fn interrupt_notice_line(signal: &str, name: &str, provider: &str, remove_words: &[String]) -> String {
    return format!(
        "git-policy rented machine: {signal} ended this call, so '{name}' stands on the {provider} provider; delete it with: {}",
        delete_request_of(name, remove_words)
    );
}

/// The signal names whose arrival ends a call before its action answers.
pub const INTERRUPT_SIGNALS: [&str; 3] = ["SIGHUP", "SIGINT", "SIGTERM"];

/// A signal watcher injected by the process host.
pub trait InterruptSignalRegistrar {
    fn register(&mut self, signal: &str);
    fn unregister(&mut self, signal: &str);
}

/// The watch a call keeps so an interrupt names the standing machine.
pub struct InterruptWatch<'a, R: InterruptSignalRegistrar> {
    registrar: &'a mut R,
    installed: bool,
}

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

impl<R: InterruptSignalRegistrar> Drop for InterruptWatch<'_, R> {
    fn drop(&mut self) {
        self.dispose();
    }
}
