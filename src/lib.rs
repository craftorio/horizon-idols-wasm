//! Craftorio Idols: stone idols with a glowing core that teleport, paid with experience or emeralds. The plan is the
//! OpenSpec change `idols-core`, and `idols-experience` in horizon-vanillaworld.
//!
//! Without the game, and tested in `tests`: `style`, `charge`, `fuel`, `points`, `experience`, `config`, `cost`, `name`,
//! `registry`, `list`, `taker`, `land`, `arrive`, `menu`. `game` is the hooks' way to them; the hooks here only call it.

pub mod arrive;
pub mod card;
pub mod charge;
pub mod charging;
pub mod command;
pub mod config;
pub mod cost;
pub mod experience;
pub mod fit;
pub mod fuel;
pub mod game;
pub mod land;
pub mod list;
pub mod look;
pub mod made_name;
pub mod menu;
pub mod name;
pub mod particles;
pub mod place_name;
pub mod points;
pub mod pour;
pub mod registry;
pub mod style;
pub mod swap;
pub mod taker;
pub mod tall;
#[cfg(test)]
mod tests;
pub mod tint;
pub mod wild;
pub mod world;

use mod_api::{
    BakeModelLoaderEvent, BlockBreakProgressUpdateEvent, BlockDropsEvent, BreakBlockEvent,
    BuildCreativeModeTabContentsEvent, ClientHost, ClientInformationUpdatedEvent, ClientPlayerLoggingOutEvent, Config,
    ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, ContainerClickEvent, EntityPlaceEvent,
    ExplosionDetonateEvent, Flow, Hooks, HostSide, LeftClickBlockEvent, LevelHost, LevelTickPostEvent, MenuClosedEvent,
    PlayerBreakSpeedEvent, PlayerContainerCloseEvent, PlayerContainerOpenEvent, PlayerLoggedOutEvent,
    RegisterBlockTintSourcesEvent, RegisterCommandsEvent, RegisterConfigsEvent, RegisterModelLoadersEvent, Registrar,
    RegistrationContext, RightClickBlockEvent, RunModCommandEvent, ScreenRenderBackgroundEvent, ServerHost,
    ServerStartedEvent, ServerStoppedEvent, ServerTickEvent, ServerTickPhase, UseItemOnBlockEvent,
};

pub const NAMESPACE: &str = "craftorio_idols";

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        game::register(registrar);
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new(NAMESPACE, ConfigKind::Server, config::DEFAULT).file(config::FILE));
    }

    fn config_loading(&self, host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        game::state::take_config(host, event.config);
    }

    fn config_reloading(&self, host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        game::state::take_config(host, event.config);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend(game::command::usages());
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        game::command::run(host, event)
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        game::guard::start(host, event);
        Flow::Continue
    }

    fn block_break_progress_update(&self, host: &mut dyn ServerHost, event: &mut BlockBreakProgressUpdateEvent<'_>) {
        game::guard::progress(host, event);
    }

    /// An idol that is not the player's own is destroyed.
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        game::guard::break_block(host, event)
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        game::bare::click(host, event);
        Flow::Continue
    }

    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        game::place::wait(host, event)
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        game::bare::place(host, event)
    }

    fn explosion_detonate(&self, _: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
        game::blast::detonate(event);
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        game::solid::drops(level, event)
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        game::solid::speed(host, event)
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        game::state::load(host);
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppedEvent) {
        game::state::forget_world();
    }

    fn player_container_open(&self, host: &mut dyn ServerHost, event: &mut PlayerContainerOpenEvent<'_>) {
        game::ui::opened(host, event);
    }

    fn player_container_close(&self, host: &mut dyn ServerHost, event: &mut PlayerContainerCloseEvent<'_>) {
        if event.menu == menu::FUEL {
            game::ui::closed(host, event.player, None);
        }
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        game::ui::closed(host, event.uuid, Some(event.window));
    }

    fn register_model_loaders(&self, _context: &RegistrationContext, event: &mut RegisterModelLoadersEvent<'_>) {
        event.loaders.push(tall::LOADER.into());
    }

    /// The plants on an idol in the colours of the biome.
    fn register_block_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        event.sources.register(tint::layers(), vec![tint::BLOCK.into()]);
    }

    /// The ears and horns over two blocks.
    fn bake_model_loader(&self, _context: &RegistrationContext, event: &mut BakeModelLoaderEvent<'_>) {
        if event.loader == tall::LOADER {
            event.quads.extend(tall::quads(event.config));
        }
    }

    /// The idols of the other styles, after those of the tab's own file.
    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        game::creative::fill(&*host, event);
    }

    /// The panel of the list; the fuel's is drawn by its block's part.
    fn screen_render_background(&self, _host: &dyn ClientHost, event: &mut ScreenRenderBackgroundEvent<'_>) {
        if event.screen.menu == Some(menu::LIST) {
            let [x, y, ..] = event.screen.rect;
            menu::list_layout().draw_background(&mut *event.draw, [x, y]);
        }
    }

    fn container_click(&self, host: &mut dyn ServerHost, event: &mut ContainerClickEvent<'_>) -> Flow {
        game::ui::click(host, event)
    }

    fn client_information_updated(&self, _host: &mut dyn ServerHost, event: &mut ClientInformationUpdatedEvent<'_>) {
        let lang = fit::Language::of(&event.new.language);
        game::state::with(|state| state.langs.insert(event.player, lang));
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        game::state::with(|state| {
            state.langs.remove(&event.player);
            state.digs.remove(&event.player);
        });
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            game::level_tick(host, event.level);
        }
    }

    fn client_player_logging_out(&self, _host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingOutEvent) {
        game::glow::forget();
        game::mode::forget();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            game::wither::tick(host);
            game::state::save(host);
        }
    }
}
