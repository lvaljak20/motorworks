//! The messages between client and server.

use std::sync::OnceLock;

use mod_api::{
    IPayloadContext, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, ToClient, ToServer,
};

use crate::{car, fit, ghost, tracer};

/// How the car of the player who sends this moves now, for the others to see.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Drive {
    pub yaw: f32,
    pub steer: f32,
    /// Forward, in blocks a tick.
    pub speed: f32,
    /// How much of it was lost at once against a wall.
    pub lost: f32,
    /// How it hangs: its nose up and left side up, in radians, and how far it is above the player.
    pub pitch: f32,
    pub roll: f32,
    pub up: f32,
    /// Of a plane: how far the throttle is open and its wheels are out, 0 to 1.
    pub throttle: f32,
    pub gear: f32,
    /// What of it ran into something, where it lost speed at once. See `health::Hit`.
    pub hit: u8,
}

/// Where whoever works the gun of a car wants it, in radians. See `gun::Aim`.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Aims {
    pub turn: f32,
    pub rise: f32,
}

/// A key that was pressed: 0 for the lights and 1 for the horn, by the driver; 2 is a click by one
/// who is shown a place; 3 fires, 4 goes to the next free seat, and 5 and 6 pull and let go the trigger of a
/// machine gun; 7 changes what the gun fires; 8 and 9 pull and let go the one of a plane's cannons.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Press {
    pub key: u8,
}

/// The places on a car for what a player holds.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Fits {
    /// False when there is nothing to show any more.
    pub on: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub up: f32,
    pub body: u8,
    pub addon: u8,
    /// A bit for each place that is free.
    pub open: i32,
    /// The place it would go to, or -1.
    pub chosen: i32,
    /// Whether it would come off, and not go on.
    pub take: bool,
    /// Whether this car has any place for it, if only it were free.
    pub knows: bool,
}

impl Fits {
    pub const NONE: Self = Self {
        on: false,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        up: 0.0,
        body: 0,
        addon: 0,
        open: 0,
        chosen: -1,
        take: false,
        knows: false,
    };
}

/// A bullet or a shell that left a gun.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Shot {
    /// The game's number for the one who takes the vehicle along, and where the gun is beside them.
    pub by: i32,
    pub off_x: f32,
    pub off_y: f32,
    pub off_z: f32,
    /// Where the gun was.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Where a bullet ends, or how far a shell goes in a tick.
    pub to_x: f64,
    pub to_y: f64,
    pub to_z: f64,
    /// Of a shell its own number, which is never 0.
    pub id: i32,
    /// See `tracer::KINDS`.
    pub kind: u8,
    /// Whether it is seen on its way, and whether it hits anything.
    pub glows: bool,
    pub hits: bool,
}

/// Where a shell went off.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Gone {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub struct Channels {
    pub shot: ToClient<Shot>,
    pub gone: ToClient<Gone>,
    pub fits: ToClient<Fits>,
    pub press: ToServer<Press>,
    pub drive: ToServer<Drive>,
    pub aims: ToServer<Aims>,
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
    let mut v = payloads.registrar("10");
    let drive = v.play_to_server_typed::<Drive>(id("drive"), |m, cx| {
        on_server(cx, |host, player| car::driven(host, player, &m))
    });
    let aims = v.play_to_server_typed::<Aims>(id("aims"), |m, cx| {
        on_server(cx, |host, player| car::aimed(host, player, &m))
    });
    let press = v.play_to_server_typed::<Press>(id("press"), |m, cx| {
        on_server(cx, |host, player| {
            if m.key == 2 {
                fit::pressed(host, player);
            } else {
                car::pressed(host, player, m.key);
            }
        })
    });
    let fits = v.play_to_client_typed::<Fits>(id("fits"), |m, _| {
        ghost::told(&m);
        Ok(())
    });
    let shot = v.play_to_client_typed::<Shot>(id("shot"), |m, _| {
        tracer::told(m);
        Ok(())
    });
    let gone = v.play_to_client_typed::<Gone>(id("gone"), |m, _| {
        tracer::gone(&m);
        Ok(())
    });
    let _ = CHANNELS.set(Channels {
        shot,
        gone,
        fits,
        press,
        drive,
        aims,
    });
}
