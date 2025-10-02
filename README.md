# Procedural Modelling with Bevy

A Rust application using the Bevy game engine to create and render procedurally generated 3D objects.

## Features

- **Interactive Menu System**: Select from various procedural objects
- **Multiple Object Types**:
  - Simple shapes (Cube, Sphere)
  - TV Remote (with customizable buttons, layout, and style)
  - Building (with configurable floors and windows)
  - Tree (with customizable branches and height)
- **3D Camera Controls**: Rotate and zoom around objects
- **Procedural Generation**: Objects are generated programmatically with parameters

## Controls

### Menu
- Click on any object button to view it in 3D

### 3D View
- **Arrow Left/Right**: Rotate camera around the object
- **Arrow Up/Down**: Zoom in/out
- **ESC**: Return to menu

## Building and Running

```bash
# Build the project
cargo build --release

# Run the project
cargo run --release
```

Note: The first build may take a while as Bevy and its dependencies are compiled.

## Project Structure

- `src/main.rs` - Application entry point
- `src/menu.rs` - Menu system and object selection
- `src/procedural.rs` - Procedural object generation
- `src/camera.rs` - 3D camera controls

## Extending the Project

### Adding New Objects

1. Add a new variant to `ObjectType` enum in `menu.rs`
2. Add parameters for the object in `ObjectParameters` struct
3. Create a button in the menu (`setup_menu` function)
4. Implement the generation logic in `procedural.rs`

### Customizing TV Remote

The TV Remote supports various parameters:
- `buttons`: List of button names
- `buttons_per_row`: Number of buttons in each row
- `style`: Modern, Classic, or Minimal appearance

To customize, modify the `TVRemoteParams` default in `menu.rs` or create a parameter input system.

### Future Enhancements

- [ ] Add parameter input UI before rendering
- [ ] Export generated meshes to file
- [ ] Add more procedural objects (furniture, vehicles, etc.)
- [ ] Add texture and material customization
- [ ] Add animation support
- [ ] Save/load object configurations

## License

MIT
# procedural-modeling
