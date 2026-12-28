//! Motorworks: cars for Horizon. This file connects the mod to the game. `drive` has the rules of
//! driving and `specs` the cars and their parts, `car` is the server's side and `client` drives and draws.
//! `garage` is the bench that builds cars, and `screen` what the player sees of it.

mod car;
mod client;
mod drive;
mod garage;
mod items;
mod models;
mod net;
mod screen;
mod specs;

use mod_api::{
    self, AttackEntityEvent, BakeModelLoaderEvent, CameraDistanceEvent, CameraPoseEvent,
    ClientHost, ClientTickPostEvent, EntityInteractEvent, EntitySizeEvent, Flow,
    GuiRenderPostEvent, Hooks, HostSide, InteractionKeyMappingTriggeredEvent, InteractionResult,
    ItemTooltipEvent, MovementInputEvent, PlayerLoggedOutEvent, PlayerTickPreEvent,
    RegisterModelLoadersEvent, Registrar, RegistrationContext, RenderFirstPersonBodyEvent,
    RenderFramePreEvent, RenderHandEvent, RenderPlayerPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, ServerStoppingEvent,
    ServerTickEvent, ServerTickPhase, SetPlayerPoseEvent,
};

pub const ID: &str = "motorworks";
const MESH_LOADER: &str = "motorworks:mesh";

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        items::register(r);
        car::register(r);
        garage::register(r);
        net::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            car::tick(host);
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        car::logged_out(event.player);
    }

    fn server_stopping(&self, _: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        car::stop();
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind != car::CAR {
            return None;
        }
        if let HostSide::Server(host) = host {
            let player = host.players().acting_player()?;
            let car = host.entity(event.entity as u32)?;
            car::used(host, player, car);
        }
        Some(InteractionResult::Success)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if event.kind != car::CAR {
            return Flow::Continue;
        }
        let player = host.players().acting_player();
        if let (Some(player), Some(car)) = (player, host.entity(event.entity as u32)) {
            car::hit(host, player, car);
        }
        event.cancelled = true;
        Flow::Cancel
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

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client::tick(host);
        screen::tick(host);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        client::frame(host, event.world_partial_tick);
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        client::look(host, event);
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
        if client::drives() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Both hands are on the wheel.
    fn interaction_key_mapping_triggered(
        &self,
        _: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if client::drives() {
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn item_tooltip(&self, _: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        screen::tooltip(event.stack, event.lines);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some(ID) {
            screen::draw(host, event);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        screen::click(event.screen.mouse, event.button);
        event.cancelled = true;
        Flow::Cancel
    }

    /// The inventory key closes the screen, as it does a vanilla one's.
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID) && screen::closes(host, event.key) {
            screen::ask_close();
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !event.gui_hidden {
            client::hud(host, event.batch);
        }
    }
}
