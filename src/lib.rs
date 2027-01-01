//! Motorworks: cars for Horizon. This file connects the mod to the game. `drive` has the rules of
//! driving and `specs` the cars and their parts, `car` is the server's side and `client` drives and draws.
//! `lift` has the rules of the lift that cars are built on, and `garage` connects them to its block.
//! `show` draws the cars and `engine` makes their sound.

mod addons;
mod ammo;
mod car;
mod client;
mod dash;
mod drive;
mod engine;
mod fit;
mod fly;
mod garage;
mod ghost;
mod gun;
mod health;
mod items;
mod lift;
mod light;
mod link;
mod models;
mod net;
mod ride;
mod shell;
mod show;
mod solid;
mod specs;
mod struck;
mod tips;
mod tracer;
mod tracks;

use mod_api::{
    self, AttackEntityEvent, BakeModelLoaderEvent, CalculatePlayerTurnEvent, CameraDistanceEvent,
    CameraPoseEvent, CameraRollEvent, ClientHost, ClientTickPostEvent, ComputeFovEvent,
    EntityFootstepEvent, EntityInteractEvent, EntitySizeEvent, ExplosionDetonateEvent, Flow,
    GuiRenderPostEvent, Hand, Hooks, HostSide, InteractionAttempt, InteractionKey,
    InteractionKeyMappingTriggeredEvent, InteractionResult, ItemTooltipEvent, LevelRandomHost,
    LivingIncomingDamageEvent, MovementInputEvent, PlayerLoggedOutEvent, PlayerTickPreEvent,
    RegisterModelLoadersEvent, RegisterRenderPipelinesEvent, Registrar, RegistrationContext,
    RenderFirstPersonBodyEvent, RenderFramePreEvent, RenderHandEvent, RenderLevelStage,
    RenderLevelStageEvent, RenderPlayerPreEvent, ServerHost, ServerStoppingEvent, ServerTickEvent,
    ServerTickPhase, SetPlayerPoseEvent, SubmitCustomGeometryEvent,
};

pub const ID: &str = "motorworks";
const MESH_LOADER: &str = "motorworks:mesh";

#[derive(Default)]
struct Mod;

/// A click on a player who is in a car: the one who clicked gets in too.
fn board(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let id = event.entity as u32;
    match host {
        HostSide::Client(host) => client::in_car(host, id).then_some(InteractionResult::Success),
        HostSide::Server(host) => {
            let all = host.players().server_players();
            let other = all.into_iter().find(|p| p.entity().id() == id)?;
            let in_car =
                car::of(host, other.uuid()).is_some() || car::seat_of(host, other.uuid()).is_some();
            if !in_car {
                return None;
            }
            let player = host.players().acting_player()?;
            if event.hand == Hand::Main {
                car::board(host, player, other);
            }
            Some(InteractionResult::Success)
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        items::register(r);
        car::register(r);
        struck::register(r);
        solid::register(r);
        light::register(r);
        shell::register(r);
        client::register(r);
        garage::register(r);
        net::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            car::tick(host);
        }
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        car::logged_out(host, event.player);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        car::stop(host);
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let part = solid::is(event.kind);
        if event.kind == "minecraft:player" {
            return board(host, event);
        }
        if event.kind != car::CAR && event.kind != garage::RAISED && !part {
            return None;
        }
        if let HostSide::Server(host) = host {
            let player = host.players().acting_player()?;
            let car = if part {
                solid::owner(event.entity as u32)?
            } else {
                host.entity(event.entity as u32)?
            };
            if car::is_raised(host, car) {
                garage::used(host, player, car, event.hand);
            } else {
                if event.hand == Hand::Off {
                    return None;
                }
                car::used(host, player, car);
            }
        }
        Some(InteractionResult::Success)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let part = solid::is(event.kind);
        if event.kind == garage::RAISED {
            event.cancelled = true;
            return Flow::Cancel;
        }
        if event.kind != car::CAR && !part {
            return Flow::Continue;
        }
        let player = host.players().acting_player();
        let car = if part {
            solid::owner(event.entity as u32)
        } else {
            host.entity(event.entity as u32)
        };
        if let (Some(player), Some(car)) = (player, car.filter(|c| car::is_car(host, *c))) {
            car::hit(host, player, car);
        }
        event.cancelled = true;
        Flow::Cancel
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if struck::shields(event.entity, event.source) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        struck::explosion(host, event);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host {
            client::drive(host, event.player);
        }
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        client::walk(event);
    }

    fn entity_size(&self, _: &dyn mod_api::Host, event: &mut EntitySizeEvent<'_>) {
        client::size(event);
    }

    fn register_model_loaders(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterModelLoadersEvent<'_>,
    ) {
        event.loaders.push(MESH_LOADER.to_owned());
    }

    fn bake_model_loader(&self, _: &RegistrationContext, event: &mut BakeModelLoaderEvent<'_>) {
        if event.loader == MESH_LOADER {
            event.quads.extend(models::quads(event.config));
        }
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        tracer::pipelines(event.pipelines);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage == RenderLevelStage::AfterLevel {
            tracer::draw(host, event);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client::tick(host);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        client::frame(host, event.world_partial_tick);
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        client::look(host, event);
    }

    fn camera_roll(&self, _: &dyn ClientHost, event: &mut CameraRollEvent) {
        client::lean(event);
    }

    /// A driver does not walk.
    fn entity_footstep(&self, _: &dyn ClientHost, event: &mut EntityFootstepEvent<'_>) -> Flow {
        if client::drives() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn camera_distance(&self, _: &dyn ClientHost, event: &mut CameraDistanceEvent) {
        client::camera(event);
    }

    fn render_first_person_body(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderFirstPersonBodyEvent<'_>,
    ) {
        client::own_body(event);
    }

    fn set_player_pose(&self, _: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        client::pose(event);
    }

    fn render_player_pre(&self, _: &dyn ClientHost, event: &mut RenderPlayerPreEvent<'_>) -> Flow {
        client::draw(event);
        Flow::Continue
    }

    fn render_hand(&self, _: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if client::busy() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        event.degrees /= client::zoom() as f32;
    }

    fn calculate_player_turn(&self, _: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        event.mouse_sensitivity /= client::zoom();
    }

    /// Both hands are on the wheel.
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.key == InteractionKey::Use && ghost::click(host, event.hand) {
            event.swing_hand = event.hand == Hand::Main;
            event.cancelled = true;
            return Flow::Cancel;
        }
        if client::busy() {
            if event.key == InteractionKey::Attack && event.attempt == InteractionAttempt::Press {
                client::fire(host);
            }
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn item_tooltip(&self, _: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tips::tooltip(event.stack, event.lines);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !event.gui_hidden {
            client::hud(host, event.batch);
            ghost::hud(host, event.batch);
        }
    }

    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        client::beams(host, event);
        ghost::draw(event);
    }
}
