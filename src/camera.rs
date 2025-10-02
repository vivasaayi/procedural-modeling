use bevy::prelude::*;
use crate::menu::MenuState;

#[derive(Component)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::Viewing), setup_3d_camera)
            .add_systems(Update, rotate_camera.run_if(in_state(MenuState::Viewing)))
            .add_systems(OnExit(MenuState::Viewing), cleanup_camera);
    }
}

fn setup_3d_camera(mut commands: Commands) {
    // Remove 2D camera and add 3D camera
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(5.0, 5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        MainCamera,
    ));

    // Add a light
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 2_000_000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(4.0, 8.0, 4.0),
        ..default()
    });

    // Add ambient light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 300.0,
    });
}

fn rotate_camera(
    time: Res<Time>,
    mut camera_query: Query<&mut Transform, With<MainCamera>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    for mut transform in &mut camera_query {
        // Rotate camera around the scene
        if keyboard.pressed(KeyCode::ArrowLeft) {
            let rotation = Quat::from_rotation_y(time.delta_seconds());
            let current_position = transform.translation;
            let rotated = rotation * current_position;
            transform.translation = rotated;
            transform.look_at(Vec3::ZERO, Vec3::Y);
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            let rotation = Quat::from_rotation_y(-time.delta_seconds());
            let current_position = transform.translation;
            let rotated = rotation * current_position;
            transform.translation = rotated;
            transform.look_at(Vec3::ZERO, Vec3::Y);
        }
        if keyboard.pressed(KeyCode::ArrowUp) {
            let distance = transform.translation.length();
            if distance > 2.0 {
                transform.translation *= 0.99;
            }
        }
        if keyboard.pressed(KeyCode::ArrowDown) {
            let distance = transform.translation.length();
            if distance < 20.0 {
                transform.translation *= 1.01;
            }
        }
    }
}

fn cleanup_camera(
    mut commands: Commands,
    camera_query: Query<Entity, With<MainCamera>>,
) {
    for entity in &camera_query {
        commands.entity(entity).despawn_recursive();
    }
}
