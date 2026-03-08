use rand::Rng;

use crate::Action;

use crate::battle::battle_system::Target;
use crate::battle::battle_system::TargetType;

use crate::battle::battle_feed;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::ui::rewards::rewards_logic;

use crate::ui::battle::windows::player_sprites::CharacterType;



use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::PLAYER_ONE_ACTION;
use crate::PLAYER_TWO_ACTION;
use crate::PLAYER_THREE_ACTION;
use crate::CREATURE_ONE_ACTION;
use crate::CREATURE_TWO_ACTION;
use crate::CREATURE_THREE_ACTION;

use crate::PLAYER_ONE_TARGET;
use crate::PLAYER_TWO_TARGET;
use crate::PLAYER_THREE_TARGET;
use crate::CREATURE_ONE_TARGET;
use crate::CREATURE_TWO_TARGET;
use crate::CREATURE_THREE_TARGET;

use crate::ACTIVE_ACTION_SPRITES;

use crate::FEED;

use crate::END_OF_BATTLE;

use crate::WARLORD_HAS_SPAWNED;
use crate::CREATURE_ONE_IS_A_WARLORD;
use crate::CREATURE_TWO_IS_A_WARLORD;
use crate::CREATURE_THREE_IS_A_WARLORD;





// ----------------------------------------------
// Function reset all variables used in battle

pub fn initialise_battle_state(
) {
    //! It is important to reset the stats at the beginning of game:
    //! If stats are reset at the end of the game, this reseting phase is skipped when the player crashes out of the battle early (i.e. for end_of_game)

    unsafe {

        // -- Players
        // Reset Player stats:

        // ----------------------------------------------------
        // -------- PLAYER 1
        // ----------------------------------------------------
        
        PLAYER_ONE.enhanced_stats.health = PLAYER_ONE.max_health;
        PLAYER_ONE.enhanced_stats.mana = PLAYER_ONE.max_mana;
        PLAYER_ONE.enhanced_stats.stamina = PLAYER_ONE.max_stamina;
        
        // effects
        PLAYER_ONE.root = (Action::None, 0, 0, 0);
        PLAYER_ONE.stun = (Action::None, 0, 0, 0);
        PLAYER_ONE.mesmerise = (Action::None, 0, 0, 0);
        
        PLAYER_ONE.reflection = (Action::None, 0, 0, 0);

        PLAYER_ONE.dampen = (Action::None, 0, 0, 0);
        PLAYER_ONE.anger = (Action::None, 0, 0, 0);
        PLAYER_ONE.serum = (Action::None, 0, 0, 0);
        PLAYER_ONE.hate = (Action::None, 0, 0, 0);
        PLAYER_ONE.forget = (Action::None, 0, 0, 0);
        PLAYER_ONE.confuse = (Action::None, 0, 0, 0);

        PLAYER_ONE.poison = (Action::None, 0, 0);
        PLAYER_ONE.recover = (Action::None, 0, 0);

        PLAYER_ONE.crush = (Action::None, 0, 0, 0);
        PLAYER_ONE.interrupt = (Action::None, 0, 0, 0);
        PLAYER_ONE.fury = (Action::None, 0, 0, 0 ,0);
        PLAYER_ONE.protect = (Action::None, 0, CharacterType::None, 0);

        PLAYER_ONE.bleed = (Action::None, 0, 0);
        PLAYER_ONE.exhaust = (Action::None, 0, 0);
        PLAYER_ONE.mana_drain = (Action::None, 0, 0);

        PLAYER_ONE.flurry = 0;
        PLAYER_ONE.heavy_blow = 0;
        PLAYER_ONE.resurrect = 0;

        // potions
        PLAYER_ONE.damage_potion = (Action::None, 0, 0, 0);
        PLAYER_ONE.defence_potion = (Action::None, 0, 0, 0);
        PLAYER_ONE.magic_defence_potion = (Action::None, 0, 0, 0);

        // action
        PLAYER_ONE.action = Action::None;


        // ----------------------------------------------------
        // -------- PLAYER 2
        // ----------------------------------------------------

        PLAYER_TWO.enhanced_stats.health = PLAYER_TWO.max_health;
        PLAYER_TWO.enhanced_stats.mana = PLAYER_TWO.max_mana;
        PLAYER_TWO.enhanced_stats.stamina = PLAYER_TWO.max_stamina;

        // effects
        PLAYER_TWO.root = (Action::None, 0, 0, 0);
        PLAYER_TWO.stun = (Action::None, 0, 0, 0);
        PLAYER_TWO.mesmerise = (Action::None, 0, 0, 0);
        
        PLAYER_TWO.reflection = (Action::None, 0, 0, 0);

        PLAYER_TWO.dampen = (Action::None, 0, 0, 0);
        PLAYER_TWO.anger = (Action::None, 0, 0, 0);
        PLAYER_TWO.serum = (Action::None, 0, 0, 0);
        PLAYER_TWO.hate = (Action::None, 0, 0, 0);
        PLAYER_TWO.forget = (Action::None, 0, 0, 0);
        PLAYER_TWO.confuse = (Action::None, 0, 0, 0);

        PLAYER_TWO.poison = (Action::None, 0, 0);
        PLAYER_TWO.recover = (Action::None, 0, 0);

        PLAYER_TWO.crush = (Action::None, 0, 0, 0);
        PLAYER_TWO.interrupt = (Action::None, 0, 0, 0);
        PLAYER_TWO.fury = (Action::None, 0, 0, 0 ,0);
        PLAYER_TWO.protect = (Action::None, 0, CharacterType::None, 0);

        PLAYER_TWO.bleed = (Action::None, 0, 0);
        PLAYER_TWO.exhaust = (Action::None, 0, 0);
        PLAYER_TWO.mana_drain = (Action::None, 0, 0);

        PLAYER_TWO.flurry = 0;
        PLAYER_TWO.heavy_blow = 0;
        PLAYER_TWO.resurrect = 0;

        // potions
        PLAYER_TWO.damage_potion = (Action::None, 0, 0, 0);
        PLAYER_TWO.defence_potion = (Action::None, 0, 0, 0);
        PLAYER_TWO.magic_defence_potion = (Action::None, 0, 0, 0);

        // action
        PLAYER_TWO.action = Action::None;


        // ----------------------------------------------------
        // -------- PLAYER 3
        // ----------------------------------------------------

        PLAYER_THREE.enhanced_stats.health = PLAYER_THREE.max_health;
        PLAYER_THREE.enhanced_stats.mana = PLAYER_THREE.max_mana;
        PLAYER_THREE.enhanced_stats.stamina = PLAYER_THREE.max_stamina;

        // effects
        PLAYER_THREE.root = (Action::None, 0, 0, 0);
        PLAYER_THREE.stun = (Action::None, 0, 0, 0);
        PLAYER_THREE.mesmerise = (Action::None, 0, 0, 0);
        
        PLAYER_THREE.reflection = (Action::None, 0, 0, 0);

        PLAYER_THREE.dampen = (Action::None, 0, 0, 0);
        PLAYER_THREE.anger = (Action::None, 0, 0, 0);
        PLAYER_THREE.serum = (Action::None, 0, 0, 0);
        PLAYER_THREE.hate = (Action::None, 0, 0, 0);
        PLAYER_THREE.forget = (Action::None, 0, 0, 0);
        PLAYER_THREE.confuse = (Action::None, 0, 0, 0);

        PLAYER_THREE.poison = (Action::None, 0, 0);
        PLAYER_THREE.recover = (Action::None, 0, 0);

        PLAYER_THREE.crush = (Action::None, 0, 0, 0);
        PLAYER_THREE.interrupt = (Action::None, 0, 0, 0);
        PLAYER_THREE.fury = (Action::None, 0, 0, 0 ,0);
        PLAYER_THREE.protect = (Action::None, 0, CharacterType::None, 0);

        PLAYER_THREE.bleed = (Action::None, 0, 0);
        PLAYER_THREE.exhaust = (Action::None, 0, 0);
        PLAYER_THREE.mana_drain = (Action::None, 0, 0);

        PLAYER_THREE.flurry = 0;
        PLAYER_THREE.heavy_blow = 0;
        PLAYER_THREE.resurrect = 0;

        // potions
        PLAYER_THREE.damage_potion = (Action::None, 0, 0, 0);
        PLAYER_THREE.defence_potion = (Action::None, 0, 0, 0);
        PLAYER_THREE.magic_defence_potion = (Action::None, 0, 0, 0);

        // action
        PLAYER_THREE.action = Action::None;
        

        // Reset Player Action
        PLAYER_ONE_ACTION= Action::None;
        PLAYER_TWO_ACTION= Action::None;
        PLAYER_THREE_ACTION= Action::None;


        // Reset Player Target
        PLAYER_ONE_TARGET= Target { chosen_target: TargetType::None };
        PLAYER_TWO_TARGET= Target { chosen_target: TargetType::None };
        PLAYER_THREE_TARGET= Target { chosen_target: TargetType::None };
        

        // ---------------------------------------------

        // -- Creatures
        // // Reset creature states

        // Reset creature actions
        CREATURE_ONE_ACTION= Action::None;
        CREATURE_TWO_ACTION= Action::None;
        CREATURE_THREE_ACTION= Action::None;

        // Reset creature targets
        CREATURE_ONE_TARGET= Target { chosen_target: TargetType::None };
        CREATURE_TWO_TARGET= Target { chosen_target: TargetType::None };
        CREATURE_THREE_TARGET= Target { chosen_target: TargetType::None };
        // ---------------------------------------------

        // -- Effects
        // Reset effect sprites vector 
        ACTIVE_ACTION_SPRITES = Vec::new();
        // ---------------------------------------------

        // -- Feed
        // Reset feed elements
        FEED = battle_feed::new_feed();
        // ---------------------------------------------

        // -- End of Battle
        // Reset End of Battle
        END_OF_BATTLE = false;
        // ---------------------------------------------


        // -- Warlord
        // Roll for Warlord spawns on creature 1, 2 and 3
        // NOTE: I had to put this here because the battleground was printing before "WARLORD_HAS_SPAWNED = true" would be set within creature_spawner.rs/spawn_creature()
        WARLORD_HAS_SPAWNED = false;
        CREATURE_ONE_IS_A_WARLORD = false;
        CREATURE_TWO_IS_A_WARLORD = false;
        CREATURE_THREE_IS_A_WARLORD = false;

        if rand::thread_rng().gen_range(1..=25) == 1{
            WARLORD_HAS_SPAWNED = true;
            CREATURE_ONE_IS_A_WARLORD = true;
        }
        if rand::thread_rng().gen_range(1..=25) == 1{
            WARLORD_HAS_SPAWNED = true;
            CREATURE_TWO_IS_A_WARLORD = false;
        }
        if rand::thread_rng().gen_range(1..=25) == 1{
            WARLORD_HAS_SPAWNED = true;
            CREATURE_THREE_IS_A_WARLORD = false;
        }
        // ---------------------------------------------
    }


    let drops = Inventory::default();
    drops.save_drops();

    let experience = rewards_logic::Experience::default();
    experience.save_experience();

}