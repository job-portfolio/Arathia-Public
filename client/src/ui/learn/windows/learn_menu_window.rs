
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;





#[derive(Component, Inspectable)]
pub struct LearnMenuWindow;

#[derive(Component)]
pub struct MainLearnButtons( pub LearnType );

#[derive(PartialEq, Copy, Clone)]
pub enum LearnType {
    Spell,
    Spell2,
    Spell3,
    Ability,
    Ability2,
    Summon
}


// ----------------------------------------------
// Function build Learn Menu window

pub fn build_learning_menu_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(CRAFTING_BUTTON_HEIGHT + 20.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + INVENTORY_PANEL_HEIGHT_NEW - 60.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("LearningListWindow"))
        .insert(LearnMenuWindow)


        .with_children(|parent| {
            parent // top window: BG fill 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let mut left = 5.0;
                    let bottom = 0.0 + 5.0;
                    let width = LEARN_MENU_BUTTON_WIDTH;
                    let height = LEARN_MENU_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;


                    
                    parent // SPELL BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SPELL", &asset_server, font_size));
                        })
                        .insert(MainLearnButtons(LearnType::Spell))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITY BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("ABILITY", &asset_server, font_size));
                        })
                        .insert(MainLearnButtons(LearnType::Ability))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // SUMMON BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SUMMON", &asset_server, font_size));
                        })
                        .insert(MainLearnButtons(LearnType::Summon))
                        ;
                })
                ;
        });    
}

pub fn despawn_learning_menu_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<LearnMenuWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}