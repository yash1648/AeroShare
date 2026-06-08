//! Desktop notifications — feature-gated behind `notify` feature.
//!
//! Uses `notify-rust` for cross-platform desktop notifications:
//! - Linux: libnotify (D-Bus)
//! - macOS: Notification Center
//! - Windows: Toast notifications (not yet tested)

/// Send a desktop notification about a completed transfer.
///
/// This is a no-op when the `notify` feature is disabled.
#[cfg(feature = "notify")]
pub fn notify_transfer_complete(file_name: &str, file_size: u64, peer_name: &str) {
    use notify_rust::Notification;
    use std::time::Duration;

    let size_str = format_size(file_size);

    if let Err(e) = Notification::new()
        .summary("AeroShare — Transfer Complete")
        .body(&format!("{file_name} ({size_str}) from {peer_name}"))
        .icon("dialog-information")
        .timeout(Duration::from_secs(10))
        .show()
    {
        tracing::warn!("Desktop notification failed: {e}");
    }
}

/// Send a desktop notification about an incoming transfer starting.
#[cfg(feature = "notify")]
pub fn notify_transfer_started(file_name: &str, file_size: u64, peer_name: &str) {
    use notify_rust::Notification;
    use std::time::Duration;

    let size_str = format_size(file_size);

    if let Err(e) = Notification::new()
        .summary("AeroShare — Incoming Transfer")
        .body(&format!("Receiving {file_name} ({size_str}) from {peer_name}"))
        .icon("dialog-information")
        .timeout(Duration::from_secs(5))
        .show()
    {
        tracing::warn!("Desktop notification failed: {e}");
    }
}

/// No-op stubs when the `notify` feature is disabled.
#[cfg(not(feature = "notify"))]
pub fn notify_transfer_complete(_file_name: &str, _file_size: u64, _peer_name: &str) {}

#[cfg(not(feature = "notify"))]
pub fn notify_transfer_started(_file_name: &str, _file_size: u64, _peer_name: &str) {}

/// Format bytes into a human-readable string (copied from CLI module for independence).
fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{:.0} {}", size, UNITS[unit_idx])
    } else {
        format!("{:.2} {}", size, UNITS[unit_idx])
    }
}
