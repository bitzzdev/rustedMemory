//! System notifications for daemon actions.
//!
//! Notifications are delivered via `notify-send` (freedesktop) and are
//! best-effort: the daemon never fails because a notification daemon is
//! absent or a notification could not be displayed.

use std::process::Command;

/// Send a desktop notification.
///
/// Returns `Ok(())` when `notify-send` was successfully invoked. A missing
/// `notify-send` binary or a non-responsive notification daemon is treated
/// as success so the daemon keeps running.
pub fn notify(summary: &str, body: &str) -> std::io::Result<()> {
    let _status = Command::new("notify-send")
        .args(["--app-name", "rustedMemory", summary, body])
        .status();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_without_binary_does_not_error() {
        // notify-send may not be installed; the call must not propagate an error.
        let result = notify("rustedMemory test", "notifications are working");
        assert!(result.is_ok());
    }
}
