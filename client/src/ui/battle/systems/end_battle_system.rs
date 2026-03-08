
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::END_OF_BATTLE;





// ----------------------------------------------
// Function sets GameState to reward when the battle ends

pub fn activate_end_battle_system(
    mut game_state: ResMut<State<GameState>>,
) {
    unsafe {
        if END_OF_BATTLE {

            // set GameState to Reward
            if game_state.current().clone() != GameState::Reward {
                game_state.set(GameState::Reward).expect("end_battle failed to change GameState to Reward");
            }
        }
    }
}