
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;






#[derive(Component, Inspectable)]
pub struct CharacterCreationWindow;

#[derive(Component, Inspectable)]
pub struct DisplayStatisticsWindow;

#[derive(Component)]
pub struct FinishButton;

#[derive(Component)]
pub struct StatButtons( pub StatButtonType );

#[derive(PartialEq, Copy, Clone)]
pub enum StatButtonType {

    IncrementPlayer1Health,
    IncrementPlayer1Mana,
    IncrementPlayer1Stamina,
    IncrementPlayer1Strength,
    IncrementPlayer1Intellect,
    IncrementPlayer1Dexterity,
    IncrementPlayer1PhysicalAttack,
    IncrementPlayer1PhysicalDefence,
    IncrementPlayer1MagicalAttack,
    IncrementPlayer1MagicalDefence,
    IncrementPlayer1Speed,
    IncrementPlayer1Vitality,
    IncrementPlayer1Wisdom,
    IncrementPlayer1Endurance,

    DecrementPlayer1Health,
    DecrementPlayer1Mana,
    DecrementPlayer1Stamina,
    DecrementPlayer1Strength,
    DecrementPlayer1Intellect,
    DecrementPlayer1Dexterity,
    DecrementPlayer1PhysicalAttack,
    DecrementPlayer1PhysicalDefence,
    DecrementPlayer1MagicalAttack,
    DecrementPlayer1MagicalDefence,
    DecrementPlayer1Speed,
    DecrementPlayer1Vitality,
    DecrementPlayer1Wisdom,
    DecrementPlayer1Endurance,

    IncrementPlayer2Health,
    IncrementPlayer2Mana,
    IncrementPlayer2Stamina,
    IncrementPlayer2Strength,
    IncrementPlayer2Intellect,
    IncrementPlayer2Dexterity,
    IncrementPlayer2PhysicalAttack,
    IncrementPlayer2PhysicalDefence,
    IncrementPlayer2MagicalAttack,
    IncrementPlayer2MagicalDefence,
    IncrementPlayer2Speed,
    IncrementPlayer2Vitality,
    IncrementPlayer2Wisdom,
    IncrementPlayer2Endurance,

    DecrementPlayer2Health,
    DecrementPlayer2Mana,
    DecrementPlayer2Stamina,
    DecrementPlayer2Strength,
    DecrementPlayer2Intellect,
    DecrementPlayer2Dexterity,
    DecrementPlayer2PhysicalAttack,
    DecrementPlayer2PhysicalDefence,
    DecrementPlayer2MagicalAttack,
    DecrementPlayer2MagicalDefence,
    DecrementPlayer2Speed,
    DecrementPlayer2Vitality,
    DecrementPlayer2Wisdom,
    DecrementPlayer2Endurance,

    IncrementPlayer3Health,
    IncrementPlayer3Mana,
    IncrementPlayer3Stamina,
    IncrementPlayer3Strength,
    IncrementPlayer3Intellect,
    IncrementPlayer3Dexterity,
    IncrementPlayer3PhysicalAttack,
    IncrementPlayer3PhysicalDefence,
    IncrementPlayer3MagicalAttack,
    IncrementPlayer3MagicalDefence,
    IncrementPlayer3Speed,
    IncrementPlayer3Vitality,
    IncrementPlayer3Wisdom,
    IncrementPlayer3Endurance,

    DecrementPlayer3Health,
    DecrementPlayer3Mana,
    DecrementPlayer3Stamina,
    DecrementPlayer3Strength,
    DecrementPlayer3Intellect,
    DecrementPlayer3Dexterity,
    DecrementPlayer3PhysicalAttack,
    DecrementPlayer3PhysicalDefence,
    DecrementPlayer3MagicalAttack,
    DecrementPlayer3MagicalDefence,
    DecrementPlayer3Speed,
    DecrementPlayer3Vitality,
    DecrementPlayer3Wisdom,
    DecrementPlayer3Endurance,

}






// ----------------------------------------
// Function builds Character Creation window

pub fn build_character_creation_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {

    let character_1_image_file_path: &str = "character_creation/character-warrior.png";
    let character_2_image_file_path: &str = "character_creation/character-wizard.png";
    let character_3_image_file_path: &str = "character_creation/character-healer.png";


    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_WIDTH), Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_HEIGHT)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_LEFT),
                    bottom: Val::Px(CHARACTER_CREATION_SCREEN_WINDOW_BOTTOM),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("CharacterCreationWindow"))
        .insert(CharacterCreationWindow)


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

                    

                    
                    // ------------------------------------
                    // WINDOW TITLE
                    // ------------------------------------

                    parent // TITLE
                        .spawn_bundle(labels::construct_label(
                            "Character Creation Screen", 
                            &asset_server, 
                            CHARACTER_CREATION_SCREEN_SECTION_1_WIDTH + 5.0, 
                            CHARACTER_CREATION_SCREEN_WINDOW_HEIGHT - 35.0, 
                            CHARACTER_CREATION_SCREEN_FONT_SIZE))
                    ;


                    // ------------------------------------
                    // PORTRAITS
                    // ------------------------------------

                    parent // CHARACTER 1 PORTRAIT
                        .spawn_bundle(buttons::construct_button(
                            &asset_server,
                            CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH, 
                            CHARACTER_CREATION_SCREEN_WINDOW_HEIGHT - 200.0, 
                            CHARACTER_CREATION_PORTRAIT_WIDTH, 
                            CHARACTER_CREATION_PORTRAIT_HEIGHT,
                            character_1_image_file_path))
                    ;

                    parent // CHARACTER 2 PORTRAIT
                        .spawn_bundle(buttons::construct_button(
                            &asset_server, 
                            CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH, 
                            CHARACTER_CREATION_SCREEN_WINDOW_HEIGHT - 200.0, 
                            CHARACTER_CREATION_PORTRAIT_WIDTH, 
                            CHARACTER_CREATION_PORTRAIT_HEIGHT, 
                            character_2_image_file_path))
                    ;

                    parent // CHARACTER 3 PORTRAIT
                        .spawn_bundle(buttons::construct_button(
                            &asset_server, 
                            CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH, 
                            CHARACTER_CREATION_SCREEN_WINDOW_HEIGHT - 200.0, 
                            CHARACTER_CREATION_PORTRAIT_WIDTH, 
                            CHARACTER_CREATION_PORTRAIT_HEIGHT, 
                            character_3_image_file_path))
                    ;


                    
                    // ------------------------------------
                    // STAT HEADINGS
                    // ------------------------------------

                    let mut left = CHARACTER_CREATION_SCREEN_SECTION_1_WIDTH + 50.0;
                    let mut bottom = CHARACTER_CREATION_LABEL_ROW_1;
                    let font_size = CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Health:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Mana:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Stamina:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    
                    parent.spawn_bundle(labels::construct_label("Stength:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Intellect:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Dexterity:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Physical Attack:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Physical Defence:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Magic Attack:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Magic Defence:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Speed:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Vitality:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Wisdom:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;

                    parent.spawn_bundle(labels::construct_label("Endurance:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                    parent.spawn_bundle(labels::construct_label("Available Points:", &asset_server, left, bottom, font_size));
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                    parent.spawn_bundle(labels::construct_label("Starting Skill:", &asset_server, left, bottom, font_size));


                    // ------------------------------------
                    // CHARACTER 1 STAT BUTTONS
                    // ------------------------------------

                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;
                    bottom = CHARACTER_CREATION_LABEL_ROW_1;

                    
                    // health
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Health, StatButtonType::DecrementPlayer1Health, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // mana
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Mana, StatButtonType::DecrementPlayer1Mana, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // stamina
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Stamina, StatButtonType::DecrementPlayer1Stamina, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // strength
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Strength, StatButtonType::DecrementPlayer1Strength, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // intelligence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Intellect, StatButtonType::DecrementPlayer1Intellect, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // dexterity
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Dexterity, StatButtonType::DecrementPlayer1Dexterity, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // physical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1PhysicalAttack, StatButtonType::DecrementPlayer1PhysicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // physical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1PhysicalDefence, StatButtonType::DecrementPlayer1PhysicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // magical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1MagicalAttack, StatButtonType::DecrementPlayer1MagicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // magical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1MagicalDefence, StatButtonType::DecrementPlayer1MagicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // speed
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Speed, StatButtonType::DecrementPlayer1Speed, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // vitality
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Vitality, StatButtonType::DecrementPlayer1Vitality, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // wisdom
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Wisdom, StatButtonType::DecrementPlayer1Wisdom, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 120.0;


                    // endurance
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer1Endurance, StatButtonType::DecrementPlayer1Endurance, left, bottom, font_size);
                    left = CHARACTER_CREATION_SCREEN_SECTION_2_WIDTH + 80.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                    parent.spawn_bundle(labels::construct_label("Heavy Blow", &asset_server, left, bottom, font_size));


                    // ------------------------------------
                    // CHARACTER 2 STAT BUTTONS
                    // ------------------------------------

                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;
                    bottom = CHARACTER_CREATION_LABEL_ROW_1;

                    
                    // health
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Health, StatButtonType::DecrementPlayer2Health, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // mana
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Mana, StatButtonType::DecrementPlayer2Mana, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // stamina
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Stamina, StatButtonType::DecrementPlayer2Stamina, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // strength
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Strength, StatButtonType::DecrementPlayer2Strength, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // intelligence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Intellect, StatButtonType::DecrementPlayer2Intellect, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // dexterity
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Dexterity, StatButtonType::DecrementPlayer2Dexterity, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // physical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2PhysicalAttack, StatButtonType::DecrementPlayer2PhysicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // physical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2PhysicalDefence, StatButtonType::DecrementPlayer2PhysicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // magical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2MagicalAttack, StatButtonType::DecrementPlayer2MagicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // magical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2MagicalDefence, StatButtonType::DecrementPlayer2MagicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // speed
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Speed, StatButtonType::DecrementPlayer2Speed, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // vitality
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Vitality, StatButtonType::DecrementPlayer2Vitality, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // wisdom
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Wisdom, StatButtonType::DecrementPlayer2Wisdom, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 120.0;


                    // endurance
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer2Endurance, StatButtonType::DecrementPlayer2Endurance, left, bottom, font_size);
                    left = CHARACTER_CREATION_SCREEN_SECTION_3_WIDTH + 80.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;

                    parent.spawn_bundle(labels::construct_label("Fire Touch", &asset_server, left, bottom, font_size));
                    

                    // ------------------------------------
                    // CHARACTER 3 STAT BUTTONS
                    // ------------------------------------

                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;
                    bottom = CHARACTER_CREATION_LABEL_ROW_1;

                    
                    // health
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Health, StatButtonType::DecrementPlayer3Health, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // mana
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Mana, StatButtonType::DecrementPlayer3Mana, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // stamina
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Stamina, StatButtonType::DecrementPlayer3Stamina, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // strength
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Strength, StatButtonType::DecrementPlayer3Strength, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // intelligence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Intellect, StatButtonType::DecrementPlayer3Intellect, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // dexterity
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Dexterity, StatButtonType::DecrementPlayer3Dexterity, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // physical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3PhysicalAttack, StatButtonType::DecrementPlayer3PhysicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // physical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3PhysicalDefence, StatButtonType::DecrementPlayer3PhysicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // magical attack
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3MagicalAttack, StatButtonType::DecrementPlayer3MagicalAttack, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // magical defence
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3MagicalDefence, StatButtonType::DecrementPlayer3MagicalDefence, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // speed
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Speed, StatButtonType::DecrementPlayer3Speed, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // vitality
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Vitality, StatButtonType::DecrementPlayer3Vitality, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // wisdom
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Wisdom, StatButtonType::DecrementPlayer3Wisdom, left, bottom, font_size);
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE;
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 120.0;


                    // endurance
                    create_entry(parent, &asset_server, StatButtonType::IncrementPlayer3Endurance, StatButtonType::DecrementPlayer3Endurance, left, bottom, font_size);
                    left = CHARACTER_CREATION_SCREEN_SECTION_4_WIDTH + 80.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 10.0;
                    
                    parent.spawn_bundle(labels::construct_label("Poison", &asset_server, left, bottom, font_size));


                    // ------------------------------------
                    // COMPLETE CHARACTER CREATION BUTTON
                    // ------------------------------------

                    left = (CHARACTER_CREATION_SCREEN_WINDOW_WIDTH - CHARACTER_CREATION_SCREEN_BUTTON_WIDTH) / 2.0;
                    bottom -= CHARACTER_CREATION_SCREEN_FONT_SIZE + 32.0;
                    
                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, CHARACTER_CREATION_SCREEN_BUTTON_WIDTH, CHARACTER_CREATION_SCREEN_BUTTON_HEIGHT, "sprites/button.png"))
                    .with_children(|parent| {
                        parent
                            .spawn_bundle(buttons::construct_button_text("FINISH", &asset_server, font_size))
                            
                            ;
                    })
                    .insert(FinishButton)
                    ;

                })
                ;
        });   
}

pub fn despawn_character_creation_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<CharacterCreationWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    increment_type: StatButtonType,
    decrement_type: StatButtonType,
    left: f32,
    bottom: f32,
    font_size: f32,
) {
    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, CHARACTER_CREATION_SCREEN_TOGGLE_BUTTON_WIDTH, CHARACTER_CREATION_SCREEN_TOGGLE_BUTTON_HEIGHT, "sprites/button.png"))
        .with_children(|parent| {
            parent
                .spawn_bundle(buttons::construct_button_text("+", &asset_server, font_size))
                ;
        })
        .insert(StatButtons(increment_type))
    ;

    parent.spawn_bundle(buttons::construct_button( &asset_server, left + CHARACTER_CREATION_SCREEN_TOGGLE_BUTTON_WIDTH, bottom, CHARACTER_CREATION_SCREEN_TOGGLE_BUTTON_WIDTH, CHARACTER_CREATION_SCREEN_TOGGLE_BUTTON_HEIGHT, "sprites/button.png"))
        .with_children(|parent| {
            parent
                .spawn_bundle(buttons::construct_button_text("-", &asset_server, font_size))
                
                ;
        })
        .insert(StatButtons(decrement_type))
    ;
}