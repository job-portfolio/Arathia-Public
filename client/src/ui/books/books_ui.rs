
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::arathia::GameState;

use crate::book_menu_window;
use crate::book_menu_button_system;
use crate::book_menu_button_system::BookWindowState;

use crate::player_1_spellbook_window;
use crate::player_2_spellbook_window;
use crate::player_3_spellbook_window;

use crate::player_1_runebook_window;
use crate::player_2_runebook_window;
use crate::player_3_runebook_window;



#[derive(Component, Inspectable)]
pub struct BookWindow;




pub struct BooksPlugin;

impl Plugin for BooksPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(BookWindowState::None)

            .add_system_set(
                SystemSet::on_enter(GameState::Books)
                    .with_system(book_menu_window::build_book_menu_window)
            )

            .add_system_set(
                SystemSet::on_update(GameState::Books)
                    .with_system(book_menu_button_system::build_book_menu_button_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Books)
                    .with_system(book_menu_window::despawn_book_menu_window)
                    .with_system(set_book_window_state_to_none)
            )


            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player1SpellBook)
                    .with_system(player_1_spellbook_window::build_spellbook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player1SpellBook)
                    .with_system(close_book_window)
            )

            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player2SpellBook)
                    .with_system(player_2_spellbook_window::build_spellbook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player2SpellBook)
                    .with_system(close_book_window)
            )

            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player3SpellBook)
                    .with_system(player_3_spellbook_window::build_spellbook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player3SpellBook)
                    .with_system(close_book_window)
            )


            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player1RuneBook)
                    .with_system(player_1_runebook_window::build_runebook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player1RuneBook)
                    .with_system(close_book_window)
            )

            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player2RuneBook)
                    .with_system(player_2_runebook_window::build_runebook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player2RuneBook)
                    .with_system(close_book_window)
            )

            .add_system_set(
                SystemSet::on_enter(BookWindowState::Player3RuneBook)
                    .with_system(player_3_runebook_window::build_runebook_window)
            )
            .add_system_set(
                SystemSet::on_exit(BookWindowState::Player3RuneBook)
                    .with_system(close_book_window)
            )
            ;
    }
}

fn set_book_window_state_to_none(
    mut book_window_state: ResMut<State<BookWindowState>>
) {
    // set GameState to Player1SpellBook
    if book_window_state.current().clone() != BookWindowState::None {
        book_window_state.set(BookWindowState::None).expect("Main_Learn_Button_System failed to change BookWindowState state to None");
    }
}

pub fn close_book_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<BookWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}



