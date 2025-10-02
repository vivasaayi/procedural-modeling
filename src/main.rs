use bevy::prelude::*;

mod menu;
mod procedural;
mod camera;

use menu::MenuPlugin;
use procedural::ProceduralPlugin;
use camera::CameraPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MenuPlugin)
        .add_plugins(ProceduralPlugin)
        .add_plugins(CameraPlugin)
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.15)))
        .run();
}
