use bevy::prelude::*;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum MenuState {
    #[default]
    Main,
    ParameterInput,
    Viewing,
}

#[derive(Resource, Default)]
pub struct SelectedObject {
    pub object_type: Option<ObjectType>,
    pub parameters: ObjectParameters,
}

#[derive(Clone, Debug)]
pub enum ObjectType {
    Cube,
    Sphere,
    TVRemote,
    Building,
    Tree,
}

#[derive(Clone, Debug, Default)]
pub struct ObjectParameters {
    pub tv_remote: TVRemoteParams,
    pub building: BuildingParams,
    pub tree: TreeParams,
}

#[derive(Clone, Debug)]
pub struct TVRemoteParams {
    pub buttons: Vec<String>,
    pub buttons_per_row: usize,
    pub style: RemoteStyle,
}

impl Default for TVRemoteParams {
    fn default() -> Self {
        Self {
            buttons: vec![
                "Power".to_string(),
                "Vol+".to_string(),
                "Vol-".to_string(),
                "Ch+".to_string(),
                "Ch-".to_string(),
            ],
            buttons_per_row: 3,
            style: RemoteStyle::Modern,
        }
    }
}

#[derive(Clone, Debug)]
pub enum RemoteStyle {
    Modern,
    Classic,
    Minimal,
}

#[derive(Clone, Debug, Default)]
pub struct BuildingParams {
    pub floors: usize,
    pub windows_per_floor: usize,
}

#[derive(Clone, Debug, Default)]
pub struct TreeParams {
    pub branches: usize,
    pub height: f32,
}

#[derive(Component)]
struct MenuUI;

#[derive(Component)]
struct ObjectButton(ObjectType);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .init_resource::<SelectedObject>()
            .add_systems(OnEnter(MenuState::Main), setup_menu)
            .add_systems(Update, handle_button_interaction.run_if(in_state(MenuState::Main)))
            .add_systems(OnExit(MenuState::Main), cleanup_menu);
    }
}

fn setup_menu(mut commands: Commands) {
    // UI Camera
    commands.spawn(Camera2dBundle::default());

    // Root node
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: BackgroundColor(Color::srgba(0.15, 0.15, 0.2, 0.9)),
                ..default()
            },
            MenuUI,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn(TextBundle::from_section(
                "Procedural Modeling Menu",
                TextStyle {
                    font_size: 40.0,
                    color: Color::WHITE,
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(20.0)),
                ..default()
            }));

            // Buttons container
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|parent| {
                    create_button(parent, "Cube", ObjectType::Cube);
                    create_button(parent, "Sphere", ObjectType::Sphere);
                    create_button(parent, "TV Remote", ObjectType::TVRemote);
                    create_button(parent, "Building", ObjectType::Building);
                    create_button(parent, "Tree", ObjectType::Tree);
                });
        });
}

fn create_button(parent: &mut ChildBuilder, text: &str, object_type: ObjectType) {
    parent
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(250.0),
                    height: Val::Px(65.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(0.2, 0.2, 0.3)),
                ..default()
            },
            ObjectButton(object_type),
        ))
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                text,
                TextStyle {
                    font_size: 30.0,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        });
}

fn handle_button_interaction(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &ObjectButton),
        Changed<Interaction>,
    >,
    mut selected_object: ResMut<SelectedObject>,
    mut next_state: ResMut<NextState<MenuState>>,
) {
    for (interaction, mut color, button) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.1, 0.5, 0.1));
                selected_object.object_type = Some(button.0.clone());
                next_state.set(MenuState::Viewing);
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.3, 0.3, 0.4));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.2, 0.3));
            }
        }
    }
}

fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuUI>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}
