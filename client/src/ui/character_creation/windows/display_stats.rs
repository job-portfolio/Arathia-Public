
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::labels;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::CHARACTER_ONE_UNSPENT_POINTS;
use crate::CHARACTER_TWO_UNSPENT_POINTS;
use crate::CHARACTER_THREE_UNSPENT_POINTS;




#[derive(Component, Inspectable)]
pub struct DisplayStatisticsWindow;





// ---------------------------------------------------
// Function builds Character Stats list window

pub fn build_display_statistics_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {

    unsafe {
        // character 1 stats
        let character_1_health = format!("{}", PLAYER_ONE.base_stats.health);
        let character_1_mana = format!("{}", PLAYER_ONE.base_stats.mana);
        let character_1_stamina = format!("{}", PLAYER_ONE.base_stats.stamina);
        let character_1_strength = format!("{}", PLAYER_ONE.base_stats.strength);
        let character_1_intellect = format!("{}", PLAYER_ONE.base_stats.intellect);
        let character_1_dexterity = format!("{}", PLAYER_ONE.base_stats.dexterity);
        let character_1_physical_attack = format!("{}", PLAYER_ONE.base_stats.physical_attack);
        let character_1_physical_defence = format!("{}", PLAYER_ONE.base_stats.physical_defence);
        let character_1_magical_attack = format!("{}", PLAYER_ONE.base_stats.magical_attack);
        let character_1_magical_defence = format!("{}", PLAYER_ONE.base_stats.magical_defence);
        let character_1_speed = format!("{}", PLAYER_ONE.base_stats.speed);
        let character_1_vitality = format!("{}", PLAYER_ONE.base_stats.vitality);
        let character_1_wisdom = format!("{}", PLAYER_ONE.base_stats.wisdom);
        let character_1_endurance = format!("{}", PLAYER_ONE.base_stats.endurance);

        // character 2 stats
        let character_2_health = format!("{}", PLAYER_TWO.base_stats.health);
        let character_2_mana = format!("{}", PLAYER_TWO.base_stats.mana);
        let character_2_stamina = format!("{}", PLAYER_TWO.base_stats.stamina);
        let character_2_strength = format!("{}", PLAYER_TWO.base_stats.strength);
        let character_2_intellect = format!("{}", PLAYER_TWO.base_stats.intellect);
        let character_2_dexterity = format!("{}", PLAYER_TWO.base_stats.dexterity);
        let character_2_physical_attack = format!("{}", PLAYER_TWO.base_stats.physical_attack);
        let character_2_physical_defence = format!("{}", PLAYER_TWO.base_stats.physical_defence);
        let character_2_magical_attack = format!("{}", PLAYER_TWO.base_stats.magical_attack);
        let character_2_magical_defence = format!("{}", PLAYER_TWO.base_stats.magical_defence);
        let character_2_speed = format!("{}", PLAYER_TWO.base_stats.speed);
        let character_2_vitality = format!("{}", PLAYER_TWO.base_stats.vitality);
        let character_2_wisdom = format!("{}", PLAYER_TWO.base_stats.wisdom);
        let character_2_endurance = format!("{}", PLAYER_TWO.base_stats.endurance);

        // character 3 stats
        let character_3_health = format!("{}", PLAYER_THREE.base_stats.health);
        let character_3_mana = format!("{}", PLAYER_THREE.base_stats.mana);
        let character_3_stamina = format!("{}", PLAYER_THREE.base_stats.stamina);
        let character_3_strength = format!("{}", PLAYER_THREE.base_stats.strength);
        let character_3_intellect = format!("{}", PLAYER_THREE.base_stats.intellect);
        let character_3_dexterity = format!("{}", PLAYER_THREE.base_stats.dexterity);
        let character_3_physical_attack = format!("{}", PLAYER_THREE.base_stats.physical_attack);
        let character_3_physical_defence = format!("{}", PLAYER_THREE.base_stats.physical_defence);
        let character_3_magical_attack = format!("{}", PLAYER_THREE.base_stats.magical_attack);
        let character_3_magical_defence = format!("{}", PLAYER_THREE.base_stats.magical_defence);
        let character_3_speed = format!("{}", PLAYER_THREE.base_stats.speed);
        let character_3_vitality = format!("{}", PLAYER_THREE.base_stats.vitality);
        let character_3_wisdom = format!("{}", PLAYER_THREE.base_stats.wisdom);
        let character_3_endurance = format!("{}", PLAYER_THREE.base_stats.endurance);


        commands 
            .spawn_bundle(NodeBundle {
                style: Style {
                    size: Size::new(Val::Px(0.0), Val::Px(0.0)),
                    position_type: PositionType::Absolute,
                    position: UiRect {
                        left: Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_LEFT),
                        bottom: Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_BOTTOM),
                        ..default()
                    },
                    ..default()
                },
                // color: Color::CLEAR,
                ..Default::default()
            })
            .insert(Name::new("DisplayStatisticsWindow"))
            .insert(DisplayStatisticsWindow)


            .with_children(|parent| {

                // Fill background of Options menu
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

                        let mut left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 80.0;
                        let mut bottom = CHARACTER_CREATION_LABEL_ROW_1_FOR_DISPLAY_STATS;
                        let font_size = CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        // ------------------------------------
                        // CHARACTER 1 STATS
                        // ------------------------------------

                        parent.spawn_bundle(labels::construct_label(&character_1_health, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_mana, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_stamina, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_strength, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_intellect, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_dexterity, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_physical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_physical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_magical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_magical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_speed, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_vitality, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_wisdom, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_1_endurance, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                        parent.spawn_bundle(labels::construct_label(&CHARACTER_ONE_UNSPENT_POINTS.to_string().as_str(), &asset_server, left, bottom, font_size));


                        // ------------------------------------
                        // CHARACTER 2 STATS
                        // ------------------------------------

                        left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 80.0;
                        bottom = CHARACTER_CREATION_LABEL_ROW_1_FOR_DISPLAY_STATS;

                        parent.spawn_bundle(labels::construct_label(&character_2_health, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_mana, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_stamina, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_strength, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_intellect, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_dexterity, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_physical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_physical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_magical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_magical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_speed, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_vitality, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_wisdom, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_2_endurance, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                        parent.spawn_bundle(labels::construct_label(&CHARACTER_TWO_UNSPENT_POINTS.to_string().as_str(), &asset_server, left, bottom, font_size));

                        // ------------------------------------
                        // CHARACTER 3 STATS
                        // ------------------------------------

                        left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 80.0;
                        bottom = CHARACTER_CREATION_LABEL_ROW_1_FOR_DISPLAY_STATS;
                        
                        
                        parent.spawn_bundle(labels::construct_label(&character_3_health, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_mana, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_stamina, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_strength, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_intellect, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_dexterity, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_physical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_physical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_magical_attack, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_magical_defence, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_speed, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_vitality, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_wisdom, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                        parent.spawn_bundle(labels::construct_label(&character_3_endurance, &asset_server, left, bottom, font_size));
                        bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                        parent.spawn_bundle(labels::construct_label(&CHARACTER_THREE_UNSPENT_POINTS.to_string().as_str(), &asset_server, left, bottom, font_size));
                    })
                    ;
            }); 
    } // close unsafe block
}

pub fn despawn_display_statistics_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<DisplayStatisticsWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}