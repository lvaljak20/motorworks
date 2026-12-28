//! The messages between client and server.

use std::sync::OnceLock;

use mod_api::{PayloadCodec, PayloadId, Registrar, ToServer};

use crate::car;

/// How the car of the player who sends this moves now, for the others to see.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Drive {
    pub yaw: f32,
    pub steer: f32,
    /// Forward, in blocks a tick.
    pub speed: f32,
}

pub struct Channels {
    pub drive: ToServer<Drive>,
}

static CHANNELS: OnceLock<Channels> = OnceLock::new();

pub fn channels() -> Option<&'static Channels> {
    CHANNELS.get()
}

pub fn register(r: &mut dyn Registrar) {
    let id = |path: &str| PayloadId(format!("{}:{path}", crate::ID));
    let mut payloads = r.payload_handlers();
    let mut v = payloads.registrar("1");
    let drive = v.play_to_server_typed::<Drive>(id("drive"), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        car::driven(host, player, &m);
        Ok(())
    });
    let _ = CHANNELS.set(Channels { drive });
}
