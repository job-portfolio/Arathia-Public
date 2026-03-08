
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::Action;




#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ActionChoice(pub Action);

#[derive(Component)]
pub struct AssignKeyWindow;

#[derive(Component)]
pub struct ConfirmButton;




// ----------------------------------------------
// Function build Assign Key window

pub fn build_assign_key_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    action_choice_state: ResMut<State<ActionChoice>>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(600.0), Val::Px(300.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 100.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + 250.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("AssignKeyWindow"))
        .insert(AssignKeyWindow)


        .with_children(|parent| {

            // Keyboard Panel: Fill background
            parent  
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let font_size = 20.0;
                    
                    let left = 20.0;
                    let mut bottom = 250.0;
                    let width = OPTIONS_HOTBAR_ASSIGN_KEY_BUTTON_WIDTH;
                    let height = OPTIONS_HOTBAR_ASSIGN_KEY_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";

                    let action_to_be_changed = action_choice_state.current().clone().0;
                    let action_name = format!("The action you are changing is: {:?}", action_to_be_changed);

                    parent.spawn_bundle(labels::construct_label(action_name.as_str(), &asset_server, left, bottom, font_size));


                    bottom -= 80.0;

                    parent.spawn_bundle(labels::construct_label("Press the key you want to attribute to the action now...", &asset_server, left, bottom, font_size));


                    bottom -= 40.0;

                    parent.spawn_bundle(labels::construct_label("...then click Confirm", &asset_server, left + 300.0, bottom, font_size));
                    

                    bottom -= 80.0;

                    parent // CONFIRM BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Confirm", &asset_server, font_size));
                        })
                        .insert(ConfirmButton)
                        ;

                });
        });      
}
pub fn close_assign_key_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<AssignKeyWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}