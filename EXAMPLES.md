# Customization Examples

This file shows how to customize the procedural objects by modifying parameters.

## Customizing TV Remote

To customize the TV remote, modify the `TVRemoteParams` in `src/menu.rs`:

### Example 1: Full TV Remote
```rust
impl Default for TVRemoteParams {
    fn default() -> Self {
        Self {
            buttons: vec![
                "Power".to_string(),
                "Source".to_string(),
                "Mute".to_string(),
                "Vol+".to_string(),
                "Vol-".to_string(),
                "Ch+".to_string(),
                "Ch-".to_string(),
                "1".to_string(),
                "2".to_string(),
                "3".to_string(),
                "4".to_string(),
                "5".to_string(),
                "6".to_string(),
                "7".to_string(),
                "8".to_string(),
                "9".to_string(),
                "0".to_string(),
                "Menu".to_string(),
                "Back".to_string(),
                "OK".to_string(),
            ],
            buttons_per_row: 3,
            style: RemoteStyle::Modern,
        }
    }
}
```

### Example 2: Minimal Remote
```rust
impl Default for TVRemoteParams {
    fn default() -> Self {
        Self {
            buttons: vec![
                "Power".to_string(),
                "Vol+".to_string(),
                "Vol-".to_string(),
            ],
            buttons_per_row: 1,
            style: RemoteStyle::Minimal,
        }
    }
}
```

### Example 3: Gaming Remote
```rust
impl Default for TVRemoteParams {
    fn default() -> Self {
        Self {
            buttons: vec![
                "Power".to_string(),
                "A".to_string(),
                "B".to_string(),
                "X".to_string(),
                "Y".to_string(),
                "L".to_string(),
                "R".to_string(),
                "Start".to_string(),
                "Select".to_string(),
            ],
            buttons_per_row: 3,
            style: RemoteStyle::Classic,
        }
    }
}
```

## Customizing Building

To customize the building, modify the default values in `src/menu.rs`:

### Example: Skyscraper
```rust
#[derive(Clone, Debug, Default)]
pub struct BuildingParams {
    pub floors: usize,
    pub windows_per_floor: usize,
}

impl Default for BuildingParams {
    fn default() -> Self {
        Self {
            floors: 15,        // Tall building
            windows_per_floor: 6,
        }
    }
}
```

### Example: Small House
```rust
impl Default for BuildingParams {
    fn default() -> Self {
        Self {
            floors: 2,         // Two-story house
            windows_per_floor: 3,
        }
    }
}
```

## Customizing Tree

To customize the tree, modify the default values in `src/menu.rs`:

### Example: Large Tree
```rust
impl Default for TreeParams {
    fn default() -> Self {
        Self {
            branches: 12,
            height: 5.0,
        }
    }
}
```

### Example: Small Bush
```rust
impl Default for TreeParams {
    fn default() -> Self {
        Self {
            branches: 3,
            height: 1.0,
        }
    }
}
```

## Adding Parameter Input UI (Future Feature)

To make parameters editable at runtime, you would:

1. Create a UI in the `ParameterInput` state in `menu.rs`
2. Add text input fields or sliders for each parameter
3. Transition from `Main` → `ParameterInput` → `Viewing`

Example structure:
```rust
fn setup_parameter_input(mut commands: Commands, selected: Res<SelectedObject>) {
    match &selected.object_type {
        Some(ObjectType::TVRemote) => {
            // Show UI for TV remote parameters
            // - Number of buttons input
            // - Buttons per row slider
            // - Style dropdown
        }
        Some(ObjectType::Building) => {
            // Show UI for building parameters
            // - Floors slider
            // - Windows per floor slider
        }
        // ... other objects
        _ => {}
    }
}
```

## Dynamic Parameter Passing

To pass parameters from command line or config file:

### From Config File
Create a `config.toml`:
```toml
[tv_remote]
buttons = ["Power", "Vol+", "Vol-", "Ch+", "Ch-"]
buttons_per_row = 2
style = "Modern"

[building]
floors = 10
windows_per_floor = 5

[tree]
branches = 8
height = 3.5
```

Then load it in `main.rs`:
```rust
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Config {
    tv_remote: Option<TVRemoteParams>,
    building: Option<BuildingParams>,
    tree: Option<TreeParams>,
}

fn main() {
    let config: Config = toml::from_str(&fs::read_to_string("config.toml").unwrap()).unwrap();
    
    App::new()
        // ... plugins
        .insert_resource(config)
        .run();
}
```

## Color Customization

To change colors of objects, modify the material creation in `procedural.rs`:

### Example: Blue Cube
```rust
fn spawn_cube(...) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(2.0, 2.0, 2.0)),
            material: materials.add(Color::srgb(0.2, 0.3, 0.8)), // Blue instead of red
            ..default()
        },
        ProceduralObject,
    ));
}
```

### Example: Colorful Building
```rust
// Use random colors for each floor
use rand::Rng;
let mut rng = rand::thread_rng();

for floor in 0..floors {
    let r = rng.gen::<f32>() * 0.3 + 0.5;
    let g = rng.gen::<f32>() * 0.3 + 0.5;
    let b = rng.gen::<f32>() * 0.3 + 0.5;
    let floor_material = materials.add(Color::srgb(r, g, b));
    // ... spawn floor
}
```
