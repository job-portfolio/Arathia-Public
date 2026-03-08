
use bevy::prelude::*;

use crate::PLAYER_THREE_RUNEBOOK;
use crate::ui::ui_constants::*;

use crate::books_logic::build_runebook_slot;

use crate::BookWindow;





// ----------------------------------------------
// Function builds Player 1 Spell Book Window

pub fn build_runebook_window(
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
                        build_runebook_slot(parent, &asset_server, "Lesser Bleed", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_bleed());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Bleed", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_bleed());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Bleed", left, bottom, PLAYER_THREE_RUNEBOOK.get_bleed());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Bleed", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_bleed());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Bleed", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_bleed());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Crush", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_crush());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Crush", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_crush());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Crush", left, bottom, PLAYER_THREE_RUNEBOOK.get_crush());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Crush", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_crush());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Crush", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_crush());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Exhaust", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_exhaust());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Exhaust", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_exhaust());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Exhaust", left, bottom, PLAYER_THREE_RUNEBOOK.get_exhaust());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Exhaust", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_exhaust());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Exhaust", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_exhaust());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Flurry", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_flurry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Flurry", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_flurry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Flurry", left, bottom, PLAYER_THREE_RUNEBOOK.get_flurry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Flurry", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_flurry());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Flurry", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_flurry());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Fury", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_fury());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Fury", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_fury());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Fury", left, bottom, PLAYER_THREE_RUNEBOOK.get_fury());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Fury", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_fury());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Fury", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_fury());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Heavy Blow", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_heavy_blow());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Heavy Blow", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_heavy_blow());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Heavy Blow", left, bottom, PLAYER_THREE_RUNEBOOK.get_heavy_blow());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Heavy Blow", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_heavy_blow());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Heavy Blow", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_heavy_blow());


                        // ----------------------------------------------------
                        // -------- NEW COLUMN
                        // ----------------------------------------------------

                        left = BOOK_WINDOW_COLUMN_2;
                        bottom = BOOK_WINDOW_ROW_1;


                        build_runebook_slot(parent, &asset_server, "Lesser Interrupt", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_interrupt());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Interrupt", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_interrupt());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Interrupt", left, bottom, PLAYER_THREE_RUNEBOOK.get_interrupt());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Interrupt", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_interrupt());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Interrupt", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_interrupt());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Mana Drain", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_mana_drain());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Mana Drain", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_mana_drain());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Mana Drain", left, bottom, PLAYER_THREE_RUNEBOOK.get_mana_drain());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Mana Drain", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_mana_drain());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Mana Drain", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_mana_drain());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Protect", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_protect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Protect", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_protect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Protect", left, bottom, PLAYER_THREE_RUNEBOOK.get_protect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Protect", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_protect());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Protect", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_protect());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Provoke", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_provoke());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Provoke", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_provoke());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Provoke", left, bottom, PLAYER_THREE_RUNEBOOK.get_provoke());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Provoke", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_provoke());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Provoke", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_provoke());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;

                        build_runebook_slot(parent, &asset_server, "Lesser Slash", left, bottom, PLAYER_THREE_RUNEBOOK.get_lesser_slash());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Minor Slash", left, bottom, PLAYER_THREE_RUNEBOOK.get_minor_slash());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Slash", left, bottom, PLAYER_THREE_RUNEBOOK.get_slash());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Major Slash", left, bottom, PLAYER_THREE_RUNEBOOK.get_major_slash());
                        bottom -= BOOK_SLOT_HEIGHT;
                        build_runebook_slot(parent, &asset_server, "Greater Slash", left, bottom, PLAYER_THREE_RUNEBOOK.get_greater_slash());
                        bottom -= BOOK_SLOT_HEIGHT + 7.0;
                    }
                });
        });      
}
