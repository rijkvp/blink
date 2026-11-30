mod actived;
#[cfg(feature = "wayland")]
mod wayland;

use crate::config::{IdleBackend, InputTracking};
use anyhow::Result;
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleState {
    /// The user is active
    Active,
    /// No input since this uptime
    IdleSince(Duration),
}

impl IdleState {
    pub fn idle_for(&self, now_uptime: Duration) -> Duration {
        match self {
            IdleState::Active => Duration::ZERO,
            IdleState::IdleSince(since) => now_uptime.saturating_sub(*since),
        }
    }
}

/// Starts the configured input tracking backend.
pub async fn spawn_backend(tracking: &InputTracking) -> Result<mpsc::UnboundedReceiver<IdleState>> {
    let (tx, rx) = mpsc::unbounded_channel();
    match tracking.backend {
        #[cfg(feature = "wayland")]
        IdleBackend::Wayland => wayland::spawn(tx, tracking)?,
        #[cfg(not(feature = "wayland"))]
        IdleBackend::Wayland => anyhow::bail!("blinkd was built without the `wayland` feature"),
        IdleBackend::Actived => actived::spawn(tx).await?,
    }
    Ok(rx)
}
