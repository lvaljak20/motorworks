//! The messages between client and server.

use std::sync::OnceLock;

use mod_api::{
    IPayloadContext, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, ToServer,
};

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
    fn on_server(
        cx: &mut dyn IPayloadContext,
        act: impl FnOnce(&mut dyn ServerHost, PlayerRef),
    ) -> Result<(), String> {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        act(host, player);
        Ok(())
    }
    let id = |path: &str| PayloadId(format!("{}:{path}", crate::ID));
    let mut payloads = r.payload_handlers();
    // Raise this when a message changes, so an old client is told instead of misread.
    let mut v = payloads.registrar("3");
    let drive = v.play_to_server_typed::<Drive>(id("drive"), |m, cx| {
        on_server(cx, |host, player| car::driven(host, player, &m))
    });
    let _ = CHANNELS.set(Channels { drive });
}
