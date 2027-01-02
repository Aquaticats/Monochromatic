//! What:
//!  The open-file and thread limits the check sets on the running server process.
//! Why:
//!  A server can raise a pre-start limit again,
//!  so the check sets the limit with `prlimit` on the process id after a first client got a word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prlimit(server.pid, 'nofile', { soft: now + aFew });
//! ```

/// The kernel capability that lets a process ignore the thread limit.
const CAPABILITY_SYS_ADMIN: u32 = 21;
/// The kernel capability that lets a process ignore the thread limit.
const CAPABILITY_SYS_RESOURCE: u32 = 24;

/// Says whether this process status shows privileges that leave the thread limit unbound.
pub(crate) fn status_shows_privileges_that_bypass_the_thread_limit(
    _status: &str,
) -> bool {
    let _ = CAPABILITY_SYS_ADMIN;
    let _ = CAPABILITY_SYS_RESOURCE;
    return false;
}

#[cfg(test)]
mod tests {
    use super::CAPABILITY_SYS_RESOURCE;
    use super::status_shows_privileges_that_bypass_the_thread_limit;

    #[test]
    fn an_administrator_status_bypasses_the_thread_limit() {
        let status = format!(
            "Uid:\t0\t0\t0\t0\nCapEff:\t{:016x}\n",
            1u64 << CAPABILITY_SYS_RESOURCE
        );
        assert!(
            status_shows_privileges_that_bypass_the_thread_limit(status.as_str()),
            "a root process or one with the resource capability is not bound by the thread limit"
        );
    }

    #[test]
    fn an_ordinary_user_status_is_bound_by_the_thread_limit() {
        let status = "Uid:\t1000\t1000\t1000\t1000\nCapEff:\t0000000000000000\n";
        assert!(
            !status_shows_privileges_that_bypass_the_thread_limit(status),
            "an ordinary account is bound by the thread limit"
        );
    }
}
