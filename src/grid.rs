use bevy::prelude::*;

pub(crate) const TILE_SIZE: f32 = 32.0;

pub(crate) fn spawn_grid(mut commands: Commands, windows: Query<&Window>) {
    let window = windows.single().unwrap();
    let x_half = (window.resolution.width() / TILE_SIZE / 2.0).ceil() as i32;
    let y_half = (window.resolution.height() / TILE_SIZE / 2.0).ceil() as i32;
    for x in -x_half..=x_half {
        for y in -y_half..=y_half {
            let world_pos = grid_to_world(IVec2::new(x, y));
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

pub(crate) fn grid_to_world(cell: IVec2) -> Vec2 {
    cell.as_vec2() * TILE_SIZE
}

pub(crate) fn world_to_grid(world_pos: Vec2) -> IVec2 {
    ((world_pos + TILE_SIZE / 2.0) / TILE_SIZE)
        .floor()
        .as_ivec2()
}
