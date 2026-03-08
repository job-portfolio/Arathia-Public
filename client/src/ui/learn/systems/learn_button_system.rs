
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::PlayerSelected;
use crate::ui::learn::windows::learn_buttons_window::LearnButton;

use crate::ui::learn::learn_ui::CraftChoice;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::summons::SummonsBook;
use crate::load;
use crate::items::ItemType;

use crate::ui::general::notification_window;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::PLAYER_ONE_SPELLBOOK;
use crate::PLAYER_TWO_SPELLBOOK;
use crate::PLAYER_THREE_SPELLBOOK;

use crate::PLAYER_ONE_RUNEBOOK;
use crate::PLAYER_TWO_RUNEBOOK;
use crate::PLAYER_THREE_RUNEBOOK;

use crate::NULL_PLAYER;
use crate::NULL_SPELLBOOK;
use crate::NULL_RUNEBOOK;



// ----------------------------------------------
// Function builds Learn Button system

pub fn build_learn_button_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &PlayerSelected),
        (Changed<Interaction>, With<Button>, With<LearnButton>)>,
    craft_choice: ResMut<State<CraftChoice>>
) {
    for (interaction, mut color, player_selected) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_learn_button_system: Clicked!");

                let mut inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
                let mut summonsbook: SummonsBook = load::load_saved_summonsbook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Summons-Book.json");


                let (spellbook, runebook, player, file_name) = match player_selected.clone() {
                    
                    PlayerSelected::Player1 => {

                        unsafe {
                            (&mut PLAYER_ONE_SPELLBOOK, &mut PLAYER_ONE_RUNEBOOK, &PLAYER_ONE, &PLAYER_ONE.name)
                        }
                    }

                    PlayerSelected::Player2 => {
                        
                        unsafe {
                            (&mut PLAYER_TWO_SPELLBOOK, &mut PLAYER_TWO_RUNEBOOK, &PLAYER_TWO, &PLAYER_TWO.name)
                        }
                    }

                    PlayerSelected::Player3 => {
                        
                        unsafe {
                            (&mut PLAYER_THREE_SPELLBOOK, &mut PLAYER_THREE_RUNEBOOK, &PLAYER_THREE, &PLAYER_THREE.name)
                        }
                    }

                    PlayerSelected::None => {

                        unsafe {
                            (&mut NULL_SPELLBOOK, &mut NULL_RUNEBOOK, &NULL_PLAYER, &NULL_PLAYER.name)
                        }
                    }
                };

                
                let item = craft_choice.current().crafting_requirements.clone().get_item();
                
                // check if spell has already been learnt: println! message if spell already learnt and exit
                let already_learnt = match item.item_type {
                    ItemType::Scroll => spellbook.spell_learnt_item_check(item.name.as_str()),
                    ItemType::Rune => runebook.ability_learnt_item_check(item.name.as_str()),
                    ItemType::Tablet => summonsbook.summon_learnt_item_check(item.name.as_str()),
                    
                    _ => {
                        println!("already_learnt not found a match in ui_learn.rs/build_learn_button_system");
                        true
                    }
                };

                println!("Already Learnt stats is: {}", already_learnt);

                // check for already learnt
                if already_learnt {

                    let notification_title = format!("Skill not learnt");
                    let notification_message = format!("{} already learnt", item.name);

                    notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);

                    return
                }

                // check for level requirement
                if item.level > player.level {

                    let notification_title = format!("Skill not learnt");
                    let notification_message = format!("{} does not meet the level requirement to learn this item. Player level is {}. Level requirement is {}", player.name, player.level, item.level);

                    notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);

                    return
                }


                let (scroll_exists, inventory_index) = inventory.check_item_exists(item.name.as_str());

                if scroll_exists {
                            
                    match item.name.as_str() {                     // call the appropriate set_ function contained in spell_list
                        "Lesser Anger" => spellbook.set_lesser_anger(),
                        "Minor Anger" => spellbook.set_minor_anger(),
                        "Anger" => spellbook.set_anger(),
                        "Major Anger" => spellbook.set_major_anger(),
                        "Greater Anger" => spellbook.set_greater_anger(),

                        "Lesser Calm" => spellbook.set_lesser_calm(),
                        "Minor Calm" => spellbook.set_minor_calm(),
                        "Calm" => spellbook.set_calm(),
                        "Major Calm" => spellbook.set_major_calm(),
                        "Greater Calm" => spellbook.set_greater_calm(),

                        "Lesser Clarify" => spellbook.set_lesser_clarify(),
                        "Minor Clarify" => spellbook.set_minor_clarify(),
                        "Clarify" => spellbook.set_clarify(),
                        "Major Clarify" => spellbook.set_major_clarify(),
                        "Greater Clarify" => spellbook.set_greater_clarify(),

                        "Lesser Confuse" => spellbook.set_lesser_confuse(),
                        "Minor Confuse" => spellbook.set_minor_confuse(),
                        "Confuse" => spellbook.set_confuse(),
                        "Major Confuse" => spellbook.set_major_confuse(),
                        "Greater Confuse" => spellbook.set_greater_confuse(),

                        "Lesser Cure" => spellbook.set_lesser_cure(),
                        "Minor Cure" => spellbook.set_minor_cure(),
                        "Cure" => spellbook.set_cure(),
                        "Major Cure" => spellbook.set_major_cure(),
                        "Greater Cure" => spellbook.set_greater_cure(),

                        "Lesser Dampen" => spellbook.set_lesser_dampen(),
                        "Minor Dampen" => spellbook.set_minor_dampen(),
                        "Dampen" => spellbook.set_dampen(),
                        "Major Dampen" => spellbook.set_major_dampen(),
                        "Greater Dampen" => spellbook.set_greater_dampen(),

                        "Lesser Dry" => spellbook.set_lesser_dry(),
                        "Minor Dry" => spellbook.set_minor_dry(),
                        "Dry" => spellbook.set_dry(),
                        "Major Dry" => spellbook.set_major_dry(),
                        "Greater Dry" => spellbook.set_greater_dry(),

                        "Fire Touch" => spellbook.set_fire_touch(),
                        "Fire Dart" => spellbook.set_fire_dart(),
                        "Fire Channel" => spellbook.set_fire_channel(),
                        "Fireball" => spellbook.set_fireball(),
                        "Meteor" => spellbook.set_meteor(),
                        "Explosion" => spellbook.set_explosion(),

                        "Lesser Focus" => spellbook.set_lesser_focus(),
                        "Minor Focus" => spellbook.set_minor_focus(),
                        "Focus" => spellbook.set_focus(),
                        "Major Focus" => spellbook.set_major_focus(),
                        "Greater Focus" => spellbook.set_greater_focus(),

                        "Lesser Forget" => spellbook.set_lesser_forget(),
                        "Minor Forget" => spellbook.set_minor_forget(),
                        "Forget" => spellbook.set_forget(),
                        "Major Forget" => spellbook.set_major_forget(),
                        "Greater Forget" => spellbook.set_greater_forget(),

                        "Lesser Hate" => spellbook.set_lesser_hate(),
                        "Minor Hate" => spellbook.set_minor_hate(),
                        "Hate" => spellbook.set_hate(),
                        "Major Hate" => spellbook.set_major_hate(),
                        "Greater Hate" => spellbook.set_greater_hate(),

                        "Lesser Heal" => spellbook.set_lesser_heal(),
                        "Minor Heal" => spellbook.set_minor_heal(),
                        "Heal" => spellbook.set_heal(),
                        "Major Heal" => spellbook.set_major_heal(),
                        "Greater Heal" => spellbook.set_greater_heal(),

                        "Lesser Kindness" => spellbook.set_lesser_kindness(),
                        "Minor Kindness" => spellbook.set_minor_kindness(),
                        "Kindness" => spellbook.set_kindness(),
                        "Major Kindness" => spellbook.set_major_kindness(),
                        "Greater Kindness" => spellbook.set_greater_kindness(),

                        "Lesser Mesmerise" => spellbook.set_lesser_mesmerise(),
                        "Minor Mesmerise" => spellbook.set_minor_mesmerise(),
                        "Mesmerise" => spellbook.set_mesmerise(),
                        "Major Mesmerise" => spellbook.set_major_mesmerise(),
                        "Greater Mesmerise" => spellbook.set_greater_mesmerise(),

                        "Lesser Pacify" => spellbook.set_lesser_pacify(),
                        "Minor Pacify" => spellbook.set_minor_pacify(),
                        "Pacify" => spellbook.set_pacify(),
                        "Major Pacify" => spellbook.set_major_pacify(),
                        "Greater Pacify" => spellbook.set_greater_pacify(),

                        "Lesser Pervade" => spellbook.set_lesser_pervade(),
                        "Minor Pervade" => spellbook.set_minor_pervade(),
                        "Pervade" => spellbook.set_pervade(),
                        "Major Pervade" => spellbook.set_major_pervade(),
                        "Greater Pervade" => spellbook.set_greater_pervade(),

                        "Lesser Poison" => spellbook.set_lesser_poison(),
                        "Minor Poison" => spellbook.set_minor_poison(),
                        "Poison" => spellbook.set_poison(),
                        "Major Poison" => spellbook.set_major_poison(),
                        "Greater Poison" => spellbook.set_greater_poison(),

                        "Lesser Recover" => spellbook.set_lesser_recover(),
                        "Minor Recover" => spellbook.set_minor_recover(),
                        "Recover" => spellbook.set_recover(),
                        "Major Recover" => spellbook.set_major_recover(),
                        "Greater Recover" => spellbook.set_greater_recover(),

                        "Lesser Reflection" => spellbook.set_lesser_reflection(),
                        "Minor Reflection" => spellbook.set_minor_reflection(),
                        "Reflection" => spellbook.set_reflection(),
                        "Major Reflection" => spellbook.set_major_reflection(),
                        "Greater Reflection" => spellbook.set_greater_reflection(),

                        "Lesser Remember" => spellbook.set_lesser_remember(),
                        "Minor Remember" => spellbook.set_minor_remember(),
                        "Remember" => spellbook.set_remember(),
                        "Major Remember" => spellbook.set_major_remember(),
                        "Greater Remember" => spellbook.set_greater_remember(),

                        "Lesser Resurrect" => spellbook.set_lesser_resurrect(),
                        "Minor Resurrect" => spellbook.set_minor_resurrect(),
                        "Resurrect" => spellbook.set_resurrect(),
                        "Major Resurrect" => spellbook.set_major_resurrect(),
                        "Greater Resurrect" => spellbook.set_greater_resurrect(),

                        "Lesser Root" => spellbook.set_lesser_root(),
                        "Minor Root" => spellbook.set_minor_root(),
                        "Root" => spellbook.set_root(),
                        "Major Root" => spellbook.set_major_root(),
                        "Greater Root" => spellbook.set_greater_root(),

                        "Lesser Serum" => spellbook.set_lesser_serum(),
                        "Minor Serum" => spellbook.set_minor_serum(),
                        "Serum" => spellbook.set_serum(),
                        "Major Serum" => spellbook.set_major_serum(),
                        "Greater Serum" => spellbook.set_greater_serum(),

                        "Lesser Stun" => spellbook.set_lesser_stun(),
                        "Minor Stun" => spellbook.set_minor_stun(),
                        "Stun" => spellbook.set_stun(),
                        "Major Stun" => spellbook.set_major_stun(),
                        "Greater Stun" => spellbook.set_greater_stun(),

                        "Lesser Venom" => spellbook.set_lesser_venom(),
                        "Minor Venom" => spellbook.set_minor_venom(),
                        "Venom" => spellbook.set_venom(),
                        "Major Venom" => spellbook.set_major_venom(),
                        "Greater Venom" => spellbook.set_greater_venom(),

                        // ability
                        "Lesser Fury" => runebook.set_lesser_fury(),
                        "Minor Fury" => runebook.set_minor_fury(),
                        "Fury" => runebook.set_fury(),
                        "Majr Fury" => runebook.set_major_fury(),
                        "Greater Fury" => runebook.set_greater_fury(),

                        "Lesser Crush" => runebook.set_lesser_crush(),            
                        "Minor Crush" => runebook.set_minor_crush(),
                        "Crush" => runebook.set_crush(),
                        "Majr Crush" => runebook.set_major_crush(),
                        "Greater Crush" => runebook.set_greater_crush(),

                        "Lesser Bleed" => runebook.set_lesser_bleed(),
                        "Minor Bleed" => runebook.set_minor_bleed(),
                        "Bleed" => runebook.set_bleed(),
                        "Majr Bleed" => runebook.set_major_bleed(),
                        "Greater Bleed" => runebook.set_greater_bleed(),

                        "Lesser Flurry" => runebook.set_lesser_flurry(),
                        "Minor Flurry" => runebook.set_minor_flurry(),
                        "Flurry" => runebook.set_flurry(),
                        "Majr Flurry" => runebook.set_major_flurry(),
                        "Greater Flurry" => runebook.set_greater_flurry(),

                        "Lesser Exhaust" => runebook.set_lesser_exhaust(),
                        "Minor Exhaust" => runebook.set_minor_exhaust(),
                        "Exhaust" => runebook.set_exhaust(),
                        "Majr Exhaust" => runebook.set_major_exhaust(),
                        "Greater Exhaust" => runebook.set_greater_exhaust(),

                        "Lesser Heavy Blow" => runebook.set_lesser_heavy_blow(),
                        "Minor Heavy Blow" => runebook.set_minor_heavy_blow(),
                        "Heavy Blow" => runebook.set_heavy_blow(),
                        "Major Heavy Blow" => runebook.set_major_heavy_blow(),
                        "Greater Heavy Blow" => runebook.set_greater_heavy_blow(),

                        "Lesser Interrupt" => runebook.set_lesser_interrupt(),            
                        "Minor Interrupt" => runebook.set_minor_interrupt(),
                        "Interrupt" => runebook.set_interrupt(),
                        "Majr Interrupt" => runebook.set_major_interrupt(),
                        "Greater Interrupt" => runebook.set_greater_interrupt(),

                        "Lesser Mana Drain" => runebook.set_lesser_mana_drain(),
                        "Minor Mana Drain" => runebook.set_minor_mana_drain(),
                        "Mana Drain" => runebook.set_mana_drain(),
                        "Major Mana Drain" => runebook.set_major_mana_drain(),
                        "Greater Mana Drain" => runebook.set_greater_mana_drain(),

                        "Lesser Protect" => runebook.set_lesser_protect(),
                        "Minor Protect" => runebook.set_minor_protect(),
                        "Protect" => runebook.set_protect(),
                        "Majr Protect" => runebook.set_major_protect(),
                        "Greater Protect" => runebook.set_greater_protect(),

                        "Lesser Provoke" => runebook.set_lesser_provoke(),
                        "Minor Provoke" => runebook.set_minor_provoke(),
                        "Provoke" => runebook.set_provoke(),
                        "Majr Provoke" => runebook.set_major_provoke(),
                        "Greater Provoke" => runebook.set_greater_provoke(),

                        "Lesser Slash" => runebook.set_lesser_slash(),
                        "Minor Slash" => runebook.set_minor_slash(),
                        "Slash" => runebook.set_slash(),
                        "Majr Slash" => runebook.set_major_slash(),
                        "Greater Slash" => runebook.set_greater_slash(),

                        // summon
                        "001" => summonsbook.set_enemy001(),
                        "002" => summonsbook.set_enemy002(),
                        "003" => summonsbook.set_enemy003(),
                        "004" => summonsbook.set_enemy004(),
                        "005" => summonsbook.set_enemy005(),
                        "006" => summonsbook.set_enemy006(),
                        "007" => summonsbook.set_enemy007(),
                        "008" => summonsbook.set_enemy008(),

                        _ => {}
                    };

                    inventory.remove_item(inventory_index);
                    inventory.save_inventory();

                    summonsbook.save_summonsbook();

                    spellbook.save_spellbook(file_name.as_str());
                    runebook.save_runebook(file_name.as_str());
                    

                    // notification window
                    let notification_title = format!("Skill has been learned!");

                    let notification_message = match item.item_type {
                        ItemType::Scroll => format!("{} has been added to your spell book", item.name),
                        ItemType::Rune => format!("{} has been added to your rune book", item.name),
                        ItemType::Tablet => format!("{} has been added to your summons book", item.name),
                        _ => format!("No match was found for item type")
                    };

                    notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);

                } else {

                    // notification window
                    let notification_title = format!("Skill has been learned!");

                    let notification_message = match item.item_type {
                        ItemType::Scroll => format!("You do not possess the {} scroll in your inventory", item.name),
                        ItemType::Rune => format!("You do not possess the {} rune in your inventory", item.name),
                        ItemType::Tablet => format!("You do not possess the {} summon in your inventory", item.name),
                        _ => format!("No match was found for item type")
                    };

                    notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);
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