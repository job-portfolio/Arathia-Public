
use bevy::prelude::*;

use crate::PLAYER_THREE_SPELLBOOK;
use crate::ui::ui_constants::*;

use crate::books_logic::build_spellbook_slot;

use crate::BookWindow;


// ----------------------------------------------
// Function builds Player 1 Spell Book Window

pub fn build_spellbook_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = BOOK_WINDOW_COLUMN_1;
    let mut bottom = BOOK_WINDOW_ROW_1;


    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(BOOK_WINDOW_WIDTH), Val::Px(BOOK_WINDOW_HEIGHT)),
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
        .insert(Name::new("BookWindow"))
        .insert(BookWindow)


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

                    unsafe {
                        build_spellbook_slot(parent, &asset_server, "Lesser Anger", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_anger());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Anger", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_anger());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Anger", left, bottom, PLAYER_THREE_SPELLBOOK.get_anger());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Anger", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_anger());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Anger", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_anger());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Calm", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_calm());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Calm", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_calm());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Calm", left, bottom, PLAYER_THREE_SPELLBOOK.get_calm());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Calm", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_calm());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Calm", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_calm());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Clarify", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_clarify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Clarify", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_clarify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Clarify", left, bottom, PLAYER_THREE_SPELLBOOK.get_clarify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Clarify", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_clarify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Clarify", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_clarify());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Confuse", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_confuse());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Confuse", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_confuse());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Confuse", left, bottom, PLAYER_THREE_SPELLBOOK.get_confuse());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Confuse", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_confuse());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Confuse", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_confuse());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Cure", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_cure());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Cure", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_cure());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Cure", left, bottom, PLAYER_THREE_SPELLBOOK.get_cure());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Cure", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_cure());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Cure", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_cure());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Dampen", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_dampen());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Dampen", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_dampen());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Dampen", left, bottom, PLAYER_THREE_SPELLBOOK.get_dampen());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Dampen", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_dampen());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Dampen", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_dampen());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Fire Touch", left, bottom, PLAYER_THREE_SPELLBOOK.get_fire_touch());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Fire Dart", left, bottom, PLAYER_THREE_SPELLBOOK.get_fire_dart());


                        // ----------------------------------------------------
                        // -------- NEW COLUMN
                        // ----------------------------------------------------

                        left = BOOK_WINDOW_COLUMN_2;
                        bottom = BOOK_WINDOW_ROW_1;


                        build_spellbook_slot(parent, &asset_server, "Lesser Dry", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_dry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Dry", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_dry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Dry", left, bottom, PLAYER_THREE_SPELLBOOK.get_dry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Dry", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_dry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Dry", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_dry());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Focus", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_focus());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Focus", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_focus());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Focus", left, bottom, PLAYER_THREE_SPELLBOOK.get_focus());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Focus", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_focus());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Focus", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_focus());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Forget", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_forget());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Forget", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_forget());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Forget", left, bottom, PLAYER_THREE_SPELLBOOK.get_forget());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Forget", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_forget());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Forget", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_forget());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Hate", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_hate());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Hate", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_hate());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Hate", left, bottom, PLAYER_THREE_SPELLBOOK.get_hate());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Hate", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_hate());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Hate", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_hate());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Heal", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_heal());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Heal", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_heal());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Heal", left, bottom, PLAYER_THREE_SPELLBOOK.get_heal());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Heal", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_heal());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Heal", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_heal());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Kindness", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_kindness());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Kindness", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_kindness());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Kindness", left, bottom, PLAYER_THREE_SPELLBOOK.get_kindness());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Kindness", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_kindness());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Kindness", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_kindness());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Fire Channel", left, bottom, PLAYER_THREE_SPELLBOOK.get_fire_channel());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Fireball", left, bottom, PLAYER_THREE_SPELLBOOK.get_fireball());
                        

                        // ----------------------------------------------------
                        // -------- NEW COLUMN
                        // ----------------------------------------------------

                        left = BOOK_WINDOW_COLUMN_3;
                        bottom = BOOK_WINDOW_ROW_1;


                        build_spellbook_slot(parent, &asset_server, "Lesser Mesmerise", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_mesmerise());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Mesmerise", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_mesmerise());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Mesmerise", left, bottom, PLAYER_THREE_SPELLBOOK.get_mesmerise());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Mesmerise", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_mesmerise());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Mesmerise", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_mesmerise());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Pacify", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_pacify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Pacify", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_pacify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Pacify", left, bottom, PLAYER_THREE_SPELLBOOK.get_pacify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Pacify", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_pacify());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Pacify", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_pacify());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Pervade", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_pervade());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Pervade", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_pervade());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Pervade", left, bottom, PLAYER_THREE_SPELLBOOK.get_pervade());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Pervade", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_pervade());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Pervade", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_pervade());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Poison", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_poison());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Poison", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_poison());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Poison", left, bottom, PLAYER_THREE_SPELLBOOK.get_poison());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Poison", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_poison());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Poison", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_poison());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Recover", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_recover());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Recover", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_recover());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Recover", left, bottom, PLAYER_THREE_SPELLBOOK.get_recover());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Recover", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_recover());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Recover", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_recover());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Reflection", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_reflection());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Reflection", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_reflection());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Reflection", left, bottom, PLAYER_THREE_SPELLBOOK.get_reflection());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Reflection", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_reflection());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Reflection", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_reflection());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Meteor", left, bottom, PLAYER_THREE_SPELLBOOK.get_meteor());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Explosion", left, bottom, PLAYER_THREE_SPELLBOOK.get_explosion());
                        
                        // ----------------------------------------------------
                        // -------- NEW COLUMN
                        // ----------------------------------------------------

                        left = BOOK_WINDOW_COLUMN_4;
                        bottom = BOOK_WINDOW_ROW_1;


                        build_spellbook_slot(parent, &asset_server, "Lesser Remember", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_remember());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Remember", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_remember());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Remember", left, bottom, PLAYER_THREE_SPELLBOOK.get_remember());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Remember", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_remember());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Remember", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_remember());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Resurrect", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_resurrect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Resurrect", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_resurrect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Resurrect", left, bottom, PLAYER_THREE_SPELLBOOK.get_resurrect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Resurrect", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_resurrect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Resurrect", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_resurrect());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Root", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_root());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Root", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_root());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Root", left, bottom, PLAYER_THREE_SPELLBOOK.get_root());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Root", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_root());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Root", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_root());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Serum", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_serum());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Serum", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_serum());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Serum", left, bottom, PLAYER_THREE_SPELLBOOK.get_serum());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Serum", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_serum());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Serum", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_serum());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Stun", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_stun());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Stun", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_stun());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Stun", left, bottom, PLAYER_THREE_SPELLBOOK.get_stun());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Stun", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_stun());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Stun", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_stun());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_spellbook_slot(parent, &asset_server, "Lesser Venom", left, bottom, PLAYER_THREE_SPELLBOOK.get_lesser_venom());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Minor Venom", left, bottom, PLAYER_THREE_SPELLBOOK.get_minor_venom());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Venom", left, bottom, PLAYER_THREE_SPELLBOOK.get_venom());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Major Venom", left, bottom, PLAYER_THREE_SPELLBOOK.get_major_venom());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_spellbook_slot(parent, &asset_server, "Greater Venom", left, bottom, PLAYER_THREE_SPELLBOOK.get_greater_venom());
                    }
                });
        });      
}