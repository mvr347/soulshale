//! Hybrid authentication: which names go through the session server.

use std::sync::Arc;

use tokio::time::Instant;

use super::{Conn, End, Result, kick};
use soulshale_protocol::text::Component;
use soulshale_protocol::types::GameProfile;

use crate::Shared;

impl Conn {
    /// Whether the name goes through encryption and the session server: always in online mode;
    /// in hybrid mode (`online-mode=false`, `hybrid-auth=true`) only for names registered with
    /// Mojang, the others join offline. The lookup runs off the I/O threads, bounded in number
    /// and by the login deadline.
    pub(super) async fn verifies_name(
        shared: Arc<Shared>,
        deadline: Option<Instant>,
        name: String,
    ) -> Result<bool> {
        if shared.config.online_mode {
            return Ok(true);
        }
        let auth = Arc::clone(&shared.authenticator);
        let acquire = shared.auth_permits.acquire();
        let _permit = match deadline {
            Some(deadline) => tokio::time::timeout_at(deadline, acquire)
                .await
                .map_err(|_| End::Timeout(super::Late::State))?,
            None => acquire.await,
        }
        .map_err(|_| End::Closed(None))?;
        // No answer from the account service refuses the login: letting the name in offline
        // would hand an account's name to whoever asks during an outage.
        tokio::task::spawn_blocking(move || auth.is_premium_username(&name))
            .await
            .ok()
            .flatten()
            .ok_or_else(|| {
                kick(Component::translatable(
                    "multiplayer.disconnect.authservers_down",
                    vec![],
                ))
            })
    }

    /// The encrypted login of a name that goes through the session server: the legacy one for
    /// a client before key exchange, the current one otherwise.
    pub(super) async fn online_login(
        &mut self,
        name: String,
        before_key_exchange: bool,
    ) -> Result<GameProfile> {
        if before_key_exchange {
            self.legacy_encrypted_login(name).await
        } else {
            self.encrypted_login(name).await
        }
    }
}
