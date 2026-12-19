use crate::player::Player;
use bevy::prelude::*;

const CAMERA_HALF_LIFE: f32 = 0.08;

pub(crate) fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub(crate) fn follow_player(
    time: Res<Time>,
    player: Single<&Transform, With<Player>>,
    mut camera: Single<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
        let alpha = 1.0 - 0.5_f32.powf(time.delta_secs() / CAMERA_HALF_LIFE);

        let current = camera.translation.truncate();
        let target = player.translation.truncate();
        let next = current.lerp(target, alpha);

        camera.translation.x = next.x;
        camera.translation.y = next.y;
    }