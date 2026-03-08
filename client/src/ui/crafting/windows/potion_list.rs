

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::crafting::crafting_ui;

use crate::ui::ui_constants::*;




#[derive(Component, Inspectable)]
pub struct PotionWindow;





// ----------------------------------------------
// Function builds a list of potions that can be crafted

pub fn build_potion_list(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 0.0),
                    bottom: Val::Px(100.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("PotionWindow"))
        .insert(PotionWindow)


        .with_children(|parent| {

            // Equipment Panel: Fill background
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


                    let mut left = 5.0;
                    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    let width: f32 = 40.0;
                    let height: f32 = 40.0;
                    let font_size = 20.0;

                    
                    // HEALTH
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Health", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Health", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Health", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Health", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Health", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    // MANA
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Mana", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Mana", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Mana", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Mana", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Mana", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // STAMINA
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Stamina", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Stamina", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Stamina", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Stamina", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Stamina", left, bottom,  width, height, font_size);

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

                    // DAMAGE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Damage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Damage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Damage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Damage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Damage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // DEFENCE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MAGIC DEFENCE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Magic Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Magic Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Magic Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Magic Defence", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Magic Defence", left, bottom,  width, height, font_size);

                });
        });      
}
pub fn close_potion_list(
    mut commands: Commands,
    mut window_query: Query<Entity, With<PotionWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}