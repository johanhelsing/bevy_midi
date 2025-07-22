use bevy::{
    log::{Level, LogPlugin},
    prelude::*,
};
use bevy_midi::prelude::*;

const KEY_PORT_MAP: [(KeyCode, usize); 10] = [
    (KeyCode::Digit0, 0),
    (KeyCode::Digit1, 1),
    (KeyCode::Digit2, 2),
    (KeyCode::Digit3, 3),
    (KeyCode::Digit4, 4),
    (KeyCode::Digit5, 5),
    (KeyCode::Digit6, 6),
    (KeyCode::Digit7, 7),
    (KeyCode::Digit8, 8),
    (KeyCode::Digit9, 9),
];

fn main() {
    App::new()
        .insert_resource(MidiInputSettings {
            port_name: "input",
            client_name: "input",
            ..default()
        })
        .init_resource::<UiState>()
        .add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::WARN,
            filter: "bevy_midi=debug".to_string(),
            ..default()
        }))
        .add_plugins(MidiInputPlugin)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                refresh_ports,
                connect,
                disconnect,
                show_ports,
                show_connection,
                show_last_message,
                update_ui_text,
            ),
        )
        .run();
}

fn refresh_ports(keys: Res<ButtonInput<KeyCode>>, input: Res<MidiInput>) {
    if keys.just_pressed(KeyCode::KeyR) {
        input.refresh_ports();
    }
}

fn connect(keys: Res<ButtonInput<KeyCode>>, input: Res<MidiInput>) {
    for (keycode, index) in &KEY_PORT_MAP {
        if keys.just_pressed(*keycode) {
            if let Some((_, port)) = input.ports().get(*index) {
                input.connect(port.clone());
            }
        }
    }
}

fn disconnect(keys: Res<ButtonInput<KeyCode>>, input: Res<MidiInput>) {
    if keys.just_pressed(KeyCode::Escape) {
        input.disconnect();
    }
}

#[derive(Component)]
pub struct Instructions;

// Add a resource to track the UI state
#[derive(Resource, Default)]
struct UiState {
    ports: String,
    connection_status: String,
    last_message: String,
    is_connected: bool,
}

fn update_ui_text(ui_state: Res<UiState>, mut instructions: Query<&mut Text, With<Instructions>>) {
    if ui_state.is_changed() {
        if let Ok(mut text) = instructions.single_mut() {
            let content = format!(
                "INSTRUCTIONS \n\
                R - Refresh ports \n\
                0 to 9 - Connect to port \n\
                Escape - Disconnect from current port \n\
                \n\
                {}\n\
                {}\n\
                {}",
                ui_state.ports, ui_state.connection_status, ui_state.last_message
            );
            **text = content;
        }
    }
}

fn show_ports(input: Res<MidiInput>, mut ui_state: ResMut<UiState>) {
    if input.is_changed() {
        let mut ports_content = "Available input ports:\n\n".to_string();
        for (i, (name, _)) in input.ports().iter().enumerate() {
            ports_content.push_str(&format!("Port {:?}: {:?}\n", i, name));
        }
        ui_state.ports = ports_content;
    }
}

fn show_connection(connection: Res<MidiInputConnection>, mut ui_state: ResMut<UiState>) {
    if connection.is_changed() {
        if connection.is_connected() {
            ui_state.connection_status = "Connected".to_string();
            ui_state.is_connected = true;
        } else {
            ui_state.connection_status = "Disconnected".to_string();
            ui_state.is_connected = false;
        }
    }
}

fn show_last_message(mut midi_data: EventReader<MidiData>, mut ui_state: ResMut<UiState>) {
    for data in midi_data.read() {
        ui_state.last_message = format!(
            "Last Message: {} - {:?}",
            if data.message.is_note_on() {
                "NoteOn"
            } else if data.message.is_note_off() {
                "NoteOff"
            } else {
                "Other"
            },
            data.message.msg
        );
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    commands.spawn((
        Text::new(
            "INSTRUCTIONS \n\
            R - Refresh ports \n\
            0 to 9 - Connect to port \n\
            Escape - Disconnect from current port \n\
            \n\
            Available input ports:\n\n\
            \n\
            Disconnected\n\
            \n\
            Last Message:",
        ),
        TextFont {
            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
            font_size: 30.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Instructions,
    ));
}
