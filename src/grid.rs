use crate::TILE_SIZE;
use bevy::prelude::*;

pub(crate) fn grid_to_world(cell: IVec2) -> Vec2 {
    cell.as_vec2() * TILE_SIZE
}

pub(crate) fn world_to_grid(world_pos: Vec2) -> IVec2 {
    ((world_pos + TILE_SIZE / 2.0) / TILE_SIZE).floor().as_ivec2()
}