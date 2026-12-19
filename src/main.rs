mod grid;

use bevy::prelude::*;

const TILE_SIZE: f32 = 32.0;
const PLAYER_SPEED: f32 = 192.0;
#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (start, spawn_grid))
        .add_systems(Update, move_player)
        .run();
}

fn start(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::splat(TILE_SIZE)),
        Player,
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
}

fn move_player(
    key: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let mut direction = Vec2::ZERO;

    if key.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if key.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if key.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    if key.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    let speed = if key.pressed(KeyCode::ShiftLeft) {
        PLAYER_SPEED * 1.8
    } else {
        PLAYER_SPEED
    };
    if direction != Vec2::ZERO {
        let displacement = direction.normalize() * speed * time.delta_secs();
        for mut transform in query.iter_mut() {
            let old_cell = grid::world_to_grid(transform.translation.truncate());

            transform.translation += displacement.extend(0.0);

            let new_cell = grid::world_to_grid(transform.translation.truncate());

            if old_cell != new_cell {
                println!("Entered cell: {:?}", new_cell);
            }
        }
    }
}

fn spawn_grid(mut commands: Commands, windows: Query<&Window>) {
    let window = windows.single().unwrap();
    let x_half = (window.resolution.width() / TILE_SIZE / 2.0).ceil() as i32;
    let y_half = (window.resolution.height() / TILE_SIZE / 2.0).ceil() as i32;
    for x in -x_half..=x_half {
        for y in -y_half..=y_half {
            let world_pos = grid::grid_to_world(IVec2::new(x, y));
            let color = if (x + y) % 2 == 0 {
                Color::srgb(0.2, 0.7, 0.3)
            } else {
                Color::srgb(0.4, 0.8, 0.5)
            };
            commands.spawn((
                Sprite::from_color(color, Vec2::splat(TILE_SIZE)),
                Transform::from_translation(world_pos.extend(0.0)),
            ));
        }
    }
}
