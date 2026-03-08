
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::character_creation::windows::creation::StatButtons;
use crate::ui::character_creation::windows::creation::StatButtonType;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::CHARACTER_ONE_UNSPENT_POINTS;
use crate::CHARACTER_TWO_UNSPENT_POINTS;
use crate::CHARACTER_THREE_UNSPENT_POINTS;



pub fn stat_alteration_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &StatButtons),
        (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, mut color, splash_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {

                *color = PRESSED_BUTTON.into();

                match splash_button.0 {

                    // ------------------------------------
                    // CHARACTER 1
                    // ------------------------------------

                    StatButtonType::IncrementPlayer1Health => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.health += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Health => {
                        unsafe {
                            if PLAYER_ONE.base_stats.health != 25 {

                                PLAYER_ONE.base_stats.health -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Mana => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.mana += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Mana => {
                        unsafe {
                            if PLAYER_ONE.base_stats.mana != 25 {
                                
                                PLAYER_ONE.base_stats.mana -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Stamina => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.stamina += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Stamina => {
                        unsafe {
                            if PLAYER_ONE.base_stats.stamina != 25 {
                                
                                PLAYER_ONE.base_stats.stamina -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Strength => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.strength += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Strength => {
                        unsafe {
                            if PLAYER_ONE.base_stats.strength != 10 {
                                
                                PLAYER_ONE.base_stats.strength -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Intellect => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.intellect += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Intellect => {
                        unsafe {
                            if PLAYER_ONE.base_stats.intellect != 10 {
                                
                                PLAYER_ONE.base_stats.intellect -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Dexterity => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.dexterity += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Dexterity => {
                        unsafe {
                            if PLAYER_ONE.base_stats.dexterity != 10 {
                                
                                PLAYER_ONE.base_stats.dexterity -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1PhysicalAttack => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.physical_attack += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1PhysicalAttack => {
                        unsafe {
                            if PLAYER_ONE.base_stats.physical_attack != 1 {
                                
                                PLAYER_ONE.base_stats.physical_attack -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1PhysicalDefence => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.physical_defence += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1PhysicalDefence => {
                        unsafe {
                            if PLAYER_ONE.base_stats.physical_defence != 1 {
                                
                                PLAYER_ONE.base_stats.physical_defence -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1MagicalAttack => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.magical_attack += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1MagicalAttack => {
                        unsafe {
                            if PLAYER_ONE.base_stats.magical_attack != 1 {
                                
                                PLAYER_ONE.base_stats.magical_attack -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1MagicalDefence => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.magical_defence += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1MagicalDefence => {
                        unsafe {
                            if PLAYER_ONE.base_stats.magical_defence != 1 {
                                
                                PLAYER_ONE.base_stats.magical_defence -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Speed => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.speed += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Speed => {
                        unsafe {
                            if PLAYER_ONE.base_stats.speed != 1 {
                                
                                PLAYER_ONE.base_stats.speed -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Vitality => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.vitality += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Vitality => {
                        unsafe {
                            if PLAYER_ONE.base_stats.vitality != 1 {
                                
                                PLAYER_ONE.base_stats.vitality -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Wisdom => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.wisdom += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Wisdom => {
                        unsafe {
                            if PLAYER_ONE.base_stats.wisdom != 1 {
                                
                                PLAYER_ONE.base_stats.wisdom -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer1Endurance => {
                        unsafe {
                            if CHARACTER_ONE_UNSPENT_POINTS != 0 {

                                PLAYER_ONE.base_stats.endurance += 1;
                                CHARACTER_ONE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer1Endurance => {
                        unsafe {
                            if PLAYER_ONE.base_stats.endurance != 1 {
                                
                                PLAYER_ONE.base_stats.endurance -= 1;
                                CHARACTER_ONE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },

                    // ------------------------------------
                    // CHARACTER 2
                    // ------------------------------------

                    StatButtonType::IncrementPlayer2Health => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.health += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Health => {
                        unsafe {
                            if PLAYER_TWO.base_stats.health != 25 {

                                PLAYER_TWO.base_stats.health -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Mana => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.mana += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Mana => {
                        unsafe {
                            if PLAYER_TWO.base_stats.mana != 25 {
                                
                                PLAYER_TWO.base_stats.mana -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Stamina => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.stamina += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Stamina => {
                        unsafe {
                            if PLAYER_TWO.base_stats.stamina != 25 {
                                
                                PLAYER_TWO.base_stats.stamina -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Strength => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.strength += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Strength => {
                        unsafe {
                            if PLAYER_TWO.base_stats.strength != 10 {
                                
                                PLAYER_TWO.base_stats.strength -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Intellect => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.intellect += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Intellect => {
                        unsafe {
                            if PLAYER_TWO.base_stats.intellect != 10 {
                                
                                PLAYER_TWO.base_stats.intellect -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Dexterity => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.dexterity += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Dexterity => {
                        unsafe {
                            if PLAYER_TWO.base_stats.dexterity != 10 {
                                
                                PLAYER_TWO.base_stats.dexterity -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2PhysicalAttack => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.physical_attack += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2PhysicalAttack => {
                        unsafe {
                            if PLAYER_TWO.base_stats.physical_attack != 1 {
                                
                                PLAYER_TWO.base_stats.physical_attack -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2PhysicalDefence => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.physical_defence += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2PhysicalDefence => {
                        unsafe {
                            if PLAYER_TWO.base_stats.physical_defence != 1 {
                                
                                PLAYER_TWO.base_stats.physical_defence -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2MagicalAttack => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.magical_attack += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2MagicalAttack => {
                        unsafe {
                            if PLAYER_TWO.base_stats.magical_attack != 1 {
                                
                                PLAYER_TWO.base_stats.magical_attack -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2MagicalDefence => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.magical_defence += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2MagicalDefence => {
                        unsafe {
                            if PLAYER_TWO.base_stats.magical_defence != 1 {
                                
                                PLAYER_TWO.base_stats.magical_defence -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Speed => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.speed += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Speed => {
                        unsafe {
                            if PLAYER_TWO.base_stats.speed != 1 {
                                
                                PLAYER_TWO.base_stats.speed -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Vitality => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.vitality += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Vitality => {
                        unsafe {
                            if PLAYER_TWO.base_stats.vitality != 1 {
                                
                                PLAYER_TWO.base_stats.vitality -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Wisdom => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.wisdom += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Wisdom => {
                        unsafe {
                            if PLAYER_TWO.base_stats.wisdom != 1 {
                                
                                PLAYER_TWO.base_stats.wisdom -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer2Endurance => {
                        unsafe {
                            if CHARACTER_TWO_UNSPENT_POINTS != 0 {

                                PLAYER_TWO.base_stats.endurance += 1;
                                CHARACTER_TWO_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer2Endurance => {
                        unsafe {
                            if PLAYER_TWO.base_stats.endurance != 1 {
                                
                                PLAYER_TWO.base_stats.endurance -= 1;
                                CHARACTER_TWO_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },

                    // ------------------------------------
                    // CHARACTER 3
                    // ------------------------------------

                    StatButtonType::IncrementPlayer3Health => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.health += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Health => {
                        unsafe {
                            if PLAYER_THREE.base_stats.health != 25 {

                                PLAYER_THREE.base_stats.health -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Mana => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.mana += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Mana => {
                        unsafe {
                            if PLAYER_THREE.base_stats.mana != 25 {
                                
                                PLAYER_THREE.base_stats.mana -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Stamina => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.stamina += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Stamina => {
                        unsafe {
                            if PLAYER_THREE.base_stats.stamina != 25 {
                                
                                PLAYER_THREE.base_stats.stamina -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Strength => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.strength += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Strength => {
                        unsafe {
                            if PLAYER_THREE.base_stats.strength != 10 {
                                
                                PLAYER_THREE.base_stats.strength -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Intellect => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.intellect += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Intellect => {
                        unsafe {
                            if PLAYER_THREE.base_stats.intellect != 10 {
                                
                                PLAYER_THREE.base_stats.intellect -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Dexterity => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.dexterity += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Dexterity => {
                        unsafe {
                            if PLAYER_THREE.base_stats.dexterity != 10 {
                                
                                PLAYER_THREE.base_stats.dexterity -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3PhysicalAttack => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.physical_attack += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3PhysicalAttack => {
                        unsafe {
                            if PLAYER_THREE.base_stats.physical_attack != 1 {
                                
                                PLAYER_THREE.base_stats.physical_attack -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3PhysicalDefence => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.physical_defence += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3PhysicalDefence => {
                        unsafe {
                            if PLAYER_THREE.base_stats.physical_defence != 1 {
                                
                                PLAYER_THREE.base_stats.physical_defence -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3MagicalAttack => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.magical_attack += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3MagicalAttack => {
                        unsafe {
                            if PLAYER_THREE.base_stats.magical_attack != 1 {
                                
                                PLAYER_THREE.base_stats.magical_attack -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3MagicalDefence => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.magical_defence += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3MagicalDefence => {
                        unsafe {
                            if PLAYER_THREE.base_stats.magical_defence != 1 {
                                
                                PLAYER_THREE.base_stats.magical_defence -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Speed => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.speed += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Speed => {
                        unsafe {
                            if PLAYER_THREE.base_stats.speed != 1 {
                                
                                PLAYER_THREE.base_stats.speed -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Vitality => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.vitality += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Vitality => {
                        unsafe {
                            if PLAYER_THREE.base_stats.vitality != 1 {
                                
                                PLAYER_THREE.base_stats.vitality -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Wisdom => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.wisdom += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Wisdom => {
                        unsafe {
                            if PLAYER_THREE.base_stats.wisdom != 1 {
                                
                                PLAYER_THREE.base_stats.wisdom -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },
                    StatButtonType::IncrementPlayer3Endurance => {
                        unsafe {
                            if CHARACTER_THREE_UNSPENT_POINTS != 0 {

                                PLAYER_THREE.base_stats.endurance += 1;
                                CHARACTER_THREE_UNSPENT_POINTS -= 1;
                            }
                            
                        }
                    },
                    StatButtonType::DecrementPlayer3Endurance => {
                        unsafe {
                            if PLAYER_THREE.base_stats.endurance != 1 {
                                
                                PLAYER_THREE.base_stats.endurance -= 1;
                                CHARACTER_THREE_UNSPENT_POINTS += 1;
                            }
                            
                        }
                    },

                }
            }
            Interaction::Hovered => {
                *color = HOVERED_BUTTON.into();
            }
            Interaction::None => {
                *color = NORMAL_BUTTON.into();
            }
        }
    }
}