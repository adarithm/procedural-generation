mod camera;
mod grid;
mod player;
mod ui;

use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub(crate) enum GameState {
    #[default]
    Menu,
    Playing,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .add_systems(Startup, camera::spawn_camera)
        .add_systems(OnEnter(GameState::Menu), ui::setup_ui)
        .add_systems(
            OnEnter(GameState::Playing),
            (grid::spawn_grid, player::spawn_player),
        )
        .add_systems(
            Update,
            ui::update_button_appearance.run_if(in_state(GameState::Menu)),
        )
        .add_systems(
            Update,
            (player::move_player, camera::follow_player).chain().run_if(in_state(GameState::Playing)),
        )
        .run();
}