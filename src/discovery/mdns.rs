//! mDNS responder and query client.
//!
//! Registers `_aeroshare._tcp.local.` services and discovers peers
//! advertising the same service type.

use std::collections::HashSet;
use std::time::Duration;

use anyhow::{Context, Result};
use mdns_sd::{ScopedIp, ServiceDaemon, ServiceInfo};
use tracing::{debug, info};

use super::peer::{Capability, Peer, PeerId};

/// The mDNS service type for AeroShare.
const SERVICE_TYPE: &str = "_aeroshare._tcp.local.";

/// A handle to the mDNS discovery service.
pub struct MdnsService {
    daemon: ServiceDaemon,
}

impl MdnsService {
    /// Start the mDNS daemon and register our service.
    pub fn start(
        hostname: &str,
        port: u16,
        version: &str,
        os: &str,
        device_id: &str,
    ) -> Result<Self> {
        let daemon = ServiceDaemon::new().context("Failed to create mDNS daemon")?;

        let instance_name = format!("aeroshare-{hostname}");

        let properties: &[(&str, &str)] = &[
            ("os", os),
            ("version", version),
            ("hostname", hostname),
            ("capabilities", "encrypted,resume"),
            ("device_id", device_id),
        ];

        let service_info = ServiceInfo::new(
            SERVICE_TYPE,
            &instance_name,
            &format!("{hostname}.local."),
            "",
            port,
            properties,
        )
        .context("Failed to create ServiceInfo")?;

        daemon
            .register(service_info)
            .context("Failed to register mDNS service")?;

        info!("Registered mDNS service as {instance_name}.{SERVICE_TYPE}");

        Ok(Self { daemon })
    }

    /// Query for peers on the network.
    pub fn discover(&self, timeout: Duration) -> Result<Vec<Peer>> {
        let receiver = self
            .daemon
            .browse(SERVICE_TYPE)
            .context("Failed to browse mDNS service")?;

        let mut peers = Vec::new();

        // Collect responses within the timeout
        let deadline = std::time::Instant::now() + timeout;
        while std::time::Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }

            match receiver.recv_timeout(remaining) {
                Ok(event) => {
                    debug!("mDNS event: {event:?}");
                    if let Some(peer) = event_to_peer(&event) {
                        peers.push(peer);
                    }
                }
                Err(_) => break, // timeout
            }
        }

        Ok(peers)
    }

    /// Get a receiver for live peer updates (used in watch mode).
    pub fn subscribe(&self) -> mdns_sd::Receiver<mdns_sd::ServiceEvent> {
        self.daemon
            .browse(SERVICE_TYPE)
            .expect("Failed to subscribe to mDNS")
    }

    /// Stop the mDNS daemon.
    pub fn shutdown(self) -> Result<()> {
        self.daemon
            .shutdown()
            .context("Failed to shutdown mDNS daemon")?;
        info!("mDNS daemon shut down");
        Ok(())
    }
}

/// Convert a `ServiceEvent` into a `Peer` if it contains valid AeroShare data.
pub fn event_to_peer(event: &mdns_sd::ServiceEvent) -> Option<Peer> {
    match event {
        mdns_sd::ServiceEvent::ServiceResolved(info) => {
            let hostname = info.get_hostname();
            let fullname = &info.get_fullname();
            let port = info.get_port();

            // Extract first IPv4 address
            let ip = info
                .get_addresses()
                .iter()
                .filter_map(|addr| match *addr {
                    ScopedIp::V4(ref v4) => Some(*v4.addr()),
                    ScopedIp::V6(_) => None,
                    _ => None,
                })
                .next()?;

            let properties = info.get_properties();

            let txt_val = |key: &str| -> Option<String> {
                properties
                    .get(key)?
                    .val()
                    .map(|v| String::from_utf8_lossy(v).to_string())
            };

            let os = txt_val("os").unwrap_or_else(|| "unknown".to_string());

            let version_str = txt_val("version").unwrap_or_else(|| "0.0.0".to_string());
            let version = semver::Version::parse(&version_str).ok()?;

            let device_id = txt_val("device_id").unwrap_or_else(|| fullname.to_string());

            let capabilities: HashSet<Capability> = txt_val("capabilities")
                .map(|caps_str| {
                    caps_str
                        .split(',')
                        .filter_map(|c| match c.trim() {
                            "encrypted" => Some(Capability::Encrypted),
                            "resume" => Some(Capability::Resume),
                            "multicast" => Some(Capability::Multicast),
                            "clipboard" => Some(Capability::Clipboard),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();

            Some(Peer::new(
                PeerId(device_id),
                hostname.to_string(),
                hostname.to_string(),
                ip,
                port,
                os,
                version,
                capabilities,
            ))
        }
        _ => None,
    }
}
