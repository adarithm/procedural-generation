use crate::grid::{self, TILE_SIZE};
use bevy::prelude::*;

const PLAYER_SPEED: f32 = 192.0;

#[derive(Component)]
pub(crate) struct Player;

pub(crate) fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::splat(TILE_SIZE)),
        Player,
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
}

pub(crate) fn move_player(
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
