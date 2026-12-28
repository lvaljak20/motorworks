//! The messages between client and server.

use std::sync::OnceLock;

use mod_api::{
    IPayloadContext, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, ToClient, ToServer,
};

use crate::{car, garage, screen};

/// How the car of the player who sends this moves now, for the others to see.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Drive {
    pub yaw: f32,
    pub steer: f32,
    /// Forward, in blocks a tick.
    pub speed: f32,
}

/// Where a block is.
#[derive(Debug, Clone, Copy, PartialEq, PayloadCodec)]
pub struct BlockAt {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl From<[i32; 3]> for BlockAt {
    fn from([x, y, z]: [i32; 3]) -> Self {
        Self { x, y, z }
    }
}

impl From<BlockAt> for [i32; 3] {
    fn from(b: BlockAt) -> Self {
        [b.x, b.y, b.z]
    }
}

/// This player opened a Garage Bench.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Open {
    pub at: BlockAt,
}

/// Build a car. The parts are their places in the lists of `specs`.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Assemble {
    pub at: BlockAt,
    pub body: u8,
    pub engine: u8,
    pub wheels: u8,
}

/// Change the parts of the car in the hotbar slot that is held.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Refit {
    pub at: BlockAt,
    pub slot: u8,
    pub engine: u8,
    pub wheels: u8,
}

pub struct Channels {
    pub drive: ToServer<Drive>,
    pub assemble: ToServer<Assemble>,
    pub refit: ToServer<Refit>,
    pub open: ToClient<Open>,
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
    let mut v = payloads.registrar("2");
    let drive = v.play_to_server_typed::<Drive>(id("drive"), |m, cx| {
        on_server(cx, |host, player| car::driven(host, player, &m))
    });
    let assemble = v.play_to_server_typed::<Assemble>(id("assemble"), |m, cx| {
        on_server(cx, |host, player| garage::assemble(host, player, &m))
    });
    let refit = v.play_to_server_typed::<Refit>(id("refit"), |m, cx| {
        on_server(cx, |host, player| garage::refit(host, player, &m))
    });
    let open = v.play_to_client_typed::<Open>(id("open"), |m, _| {
        screen::ask_open(m.at);
        Ok(())
    });
    let _ = CHANNELS.set(Channels {
        drive,
        assemble,
        refit,
        open,
    });
}
