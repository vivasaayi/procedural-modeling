use bevy::prelude::*;
use crate::menu::{MenuState, ObjectType, SelectedObject, TVRemoteParams, RemoteStyle};

#[derive(Component)]
pub struct ProceduralObject;

pub struct ProceduralPlugin;

impl Plugin for ProceduralPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::Viewing), spawn_selected_object)
            .add_systems(OnExit(MenuState::Viewing), cleanup_objects)
            .add_systems(
                Update,
                handle_back_to_menu.run_if(in_state(MenuState::Viewing)),
            );
    }
}

fn spawn_selected_object(
    mut commands: Commands,
    selected: Res<SelectedObject>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if let Some(object_type) = &selected.object_type {
        match object_type {
            ObjectType::Cube => spawn_cube(&mut commands, &mut meshes, &mut materials),
            ObjectType::Sphere => spawn_sphere(&mut commands, &mut meshes, &mut materials),
            ObjectType::TVRemote => {
                spawn_tv_remote(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &selected.parameters.tv_remote,
                )
            }
            ObjectType::Building => {
                spawn_building(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    selected.parameters.building.floors.max(3),
                    selected.parameters.building.windows_per_floor.max(4),
                )
            }
            ObjectType::Tree => {
                spawn_tree(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    selected.parameters.tree.branches.max(5),
                    selected.parameters.tree.height.max(2.0),
                )
            }
        }
    }

    // Instructions text
    commands.spawn((
        TextBundle::from_section(
            "Arrow Keys: Rotate/Zoom | ESC: Back to Menu",
            TextStyle {
                font_size: 20.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        }),
        ProceduralObject,
    ));
}

fn spawn_cube(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(2.0, 2.0, 2.0)),
            material: materials.add(Color::srgb(0.8, 0.3, 0.3)),
            ..default()
        },
        ProceduralObject,
    ));
}

fn spawn_sphere(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Sphere::new(1.5).mesh().ico(5).unwrap()),
            material: materials.add(Color::srgb(0.3, 0.8, 0.3)),
            ..default()
        },
        ProceduralObject,
    ));
}

fn spawn_tv_remote(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    params: &TVRemoteParams,
) {
    let body_material = materials.add(StandardMaterial {
        base_color: match params.style {
            RemoteStyle::Modern => Color::srgb(0.1, 0.1, 0.1),
            RemoteStyle::Classic => Color::srgb(0.3, 0.3, 0.35),
            RemoteStyle::Minimal => Color::srgb(0.95, 0.95, 0.95),
        },
        metallic: 0.1,
        perceptual_roughness: 0.5,
        ..default()
    });

    let button_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.2, 0.25),
        metallic: 0.0,
        perceptual_roughness: 0.8,
        ..default()
    });

    // Remote body
    let body_width = (params.buttons_per_row as f32 * 0.4).max(1.5);
    let button_rows = (params.buttons.len() as f32 / params.buttons_per_row as f32).ceil();
    let body_height = (button_rows * 0.4 + 1.0).max(3.0);

    commands.spawn((
        PbrBundle {
            mesh: meshes.add(create_rounded_box(body_width, body_height, 0.3, 0.1)),
            material: body_material.clone(),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
        ProceduralObject,
    ));

    // Buttons
    let button_size = 0.3;
    let button_spacing = 0.4;
    let start_x = -(params.buttons_per_row as f32 - 1.0) * button_spacing / 2.0;
    let start_y = body_height / 2.0 - 0.5;

    for (i, _button_name) in params.buttons.iter().enumerate() {
        let row = i / params.buttons_per_row;
        let col = i % params.buttons_per_row;
        
        let x = start_x + col as f32 * button_spacing;
        let y = start_y - row as f32 * button_spacing;

        commands.spawn((
            PbrBundle {
                mesh: meshes.add(Cuboid::new(button_size, button_size, 0.1)),
                material: button_material.clone(),
                transform: Transform::from_xyz(x, y, 0.16),
                ..default()
            },
            ProceduralObject,
        ));
    }
}

fn spawn_building(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    floors: usize,
    windows_per_floor: usize,
) {
    let building_material = materials.add(Color::srgb(0.7, 0.7, 0.75));
    let window_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.5, 0.8),
        emissive: bevy::color::LinearRgba::new(0.1, 0.2, 0.3, 1.0),
        ..default()
    });

    let floor_height = 0.8;
    let building_width = (windows_per_floor as f32 * 0.5).max(2.0);
    let building_height = floors as f32 * floor_height;

    // Main building structure
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(building_width, building_height, building_width * 0.6)),
            material: building_material,
            transform: Transform::from_xyz(0.0, building_height / 2.0, 0.0),
            ..default()
        },
        ProceduralObject,
    ));

    // Windows
    let window_size = 0.3;
    let window_spacing = building_width / (windows_per_floor as f32 + 1.0);

    for floor in 0..floors {
        for window in 0..windows_per_floor {
            let x = -building_width / 2.0 + window_spacing * (window as f32 + 1.0);
            let y = floor as f32 * floor_height + floor_height / 2.0;
            let z = building_width * 0.3 + 0.05;

            commands.spawn((
                PbrBundle {
                    mesh: meshes.add(Cuboid::new(window_size, window_size * 0.8, 0.05)),
                    material: window_material.clone(),
                    transform: Transform::from_xyz(x, y, z),
                    ..default()
                },
                ProceduralObject,
            ));
        }
    }
}

fn spawn_tree(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    branches: usize,
    height: f32,
) {
    let trunk_material = materials.add(Color::srgb(0.4, 0.25, 0.1));
    let leaves_material = materials.add(Color::srgb(0.2, 0.6, 0.2));

    // Trunk
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cylinder::new(0.2, height)),
            material: trunk_material.clone(),
            transform: Transform::from_xyz(0.0, height / 2.0, 0.0),
            ..default()
        },
        ProceduralObject,
    ));

    // Branches
    let branch_start_height = height * 0.4;
    let branch_length = height * 0.4;

    for i in 0..branches {
        let angle = (i as f32 / branches as f32) * std::f32::consts::TAU;
        let branch_height = branch_start_height + (i as f32 / branches as f32) * height * 0.4;
        
        let direction = Vec3::new(angle.cos(), 0.5, angle.sin()).normalize();
        let branch_end = Vec3::new(0.0, branch_height, 0.0) + direction * branch_length;
        let branch_mid = (Vec3::new(0.0, branch_height, 0.0) + branch_end) / 2.0;
        
        commands.spawn((
            PbrBundle {
                mesh: meshes.add(Cylinder::new(0.08, branch_length)),
                material: trunk_material.clone(),
                transform: Transform::from_translation(branch_mid)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction)),
                ..default()
            },
            ProceduralObject,
        ));

        // Leaves at branch end
        commands.spawn((
            PbrBundle {
                mesh: meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap()),
                material: leaves_material.clone(),
                transform: Transform::from_translation(branch_end),
                ..default()
            },
            ProceduralObject,
        ));
    }

    // Top leaves
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Sphere::new(0.8).mesh().ico(3).unwrap()),
            material: leaves_material,
            transform: Transform::from_xyz(0.0, height + 0.3, 0.0),
            ..default()
        },
        ProceduralObject,
    ));
}

fn create_rounded_box(width: f32, height: f32, depth: f32, _radius: f32) -> Mesh {
    // For simplicity, creating a regular box. A true rounded box would need more vertices.
    Cuboid::new(width, height, depth).into()
}

fn cleanup_objects(mut commands: Commands, query: Query<Entity, With<ProceduralObject>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}

fn handle_back_to_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<MenuState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(MenuState::Main);
    }
}
