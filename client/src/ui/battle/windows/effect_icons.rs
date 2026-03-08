
use bevy::prelude::*;

use crate::Action;

use crate::ui::ui_constants::*;

use crate::ui::components::slots;

use crate::constants::images;




use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;





#[derive(Component)]
pub struct EffectIcon;

#[derive(Component)]
pub struct EffectsWindow;






pub fn build_effect_icons_window(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
) {
    // set the locations for each players effect icons    
    let players_effects_bottom = PLAYER_ANIMATION_PLACEMENT_BOTTOM - 25.0;
    
    let mut player_1_effects_left = PLAYER_ANIMATION_PLACEMENT_LEFT;
    let mut player_2_effects_left = PLAYER_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;


    let creature_effects_bottom = CREATURE_ANIMATION_PLACEMENT_BOTTOM - 25.0;
    
    let mut creature_1_effects_left = CREATURE_ANIMATION_PLACEMENT_LEFT;
    let mut creature_2_effects_left = CREATURE_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;
    let mut creature_3_effects_left = CREATURE_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;


    unsafe {

        // Load Player 1
        let is_bandaging = PLAYER_ONE.check_bandage();
        let is_meditating = PLAYER_ONE.check_meditate();
        let is_resting = PLAYER_ONE.check_rest();

        let is_stunned = PLAYER_ONE.check_stun();
        let is_mesmerised = PLAYER_ONE.check_mesmerise();
        let is_rooted = PLAYER_ONE.check_root();
        let is_reflection = PLAYER_ONE.check_reflection();
        let is_confused = PLAYER_ONE.check_confuse();
        let is_dampened = PLAYER_ONE.check_dampen();
        let is_angered = PLAYER_ONE.check_anger();
        let is_serum = PLAYER_ONE.check_serum();
        let is_hateful = PLAYER_ONE.check_hate();
        let is_forgetful = PLAYER_ONE.check_forget();

        let is_bleeding = PLAYER_ONE.check_bleed();
        let is_exhausted = PLAYER_ONE.check_exhaust();
        let is_mana_draining = PLAYER_ONE.check_mana_drain();

        let is_crushed = PLAYER_ONE.check_crush();
        let is_interrupted = PLAYER_ONE.check_interrupt();
        let is_fury = PLAYER_ONE.check_fury();

        let is_poisoned = PLAYER_ONE.check_poison();
        let is_recovering = PLAYER_ONE.check_recover();

        let is_damage_potion_active = PLAYER_ONE.check_damage_potion();
        let is_defence_potion_active = PLAYER_ONE.check_defence_potion();
        let is_magic_defence_potion_active = PLAYER_ONE.check_magic_defence_potion();

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_bandaging, PLAYER_ONE.action, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_meditating, PLAYER_ONE.action, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_resting, PLAYER_ONE.action, player_1_effects_left, players_effects_bottom);

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_stunned, PLAYER_ONE.stun.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_mesmerised, PLAYER_ONE.mesmerise.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_rooted, PLAYER_ONE.root.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_reflection, PLAYER_ONE.reflection.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_confused, PLAYER_ONE.confuse.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_dampened, PLAYER_ONE.dampen.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_angered, PLAYER_ONE.anger.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_serum, PLAYER_ONE.serum.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_hateful, PLAYER_ONE.hate.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_forgetful, PLAYER_ONE.forget.0, player_1_effects_left, players_effects_bottom);

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_poisoned, PLAYER_ONE.poison.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_recovering, PLAYER_ONE.recover.0, player_1_effects_left, players_effects_bottom);

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_bleeding, PLAYER_ONE.bleed.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_exhausted, PLAYER_ONE.exhaust.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_mana_draining, PLAYER_ONE.mana_drain.0, player_1_effects_left, players_effects_bottom);

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_crushed, PLAYER_ONE.crush.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_interrupted, PLAYER_ONE.interrupt.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_fury, PLAYER_ONE.fury.0, player_1_effects_left, players_effects_bottom);

        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_damage_potion_active, PLAYER_ONE.damage_potion.0, player_1_effects_left, players_effects_bottom);
        player_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_defence_potion_active, PLAYER_ONE.defence_potion.0, player_1_effects_left, players_effects_bottom);
        _ = display_effects_icon(&mut commands, &asset_server, is_magic_defence_potion_active, PLAYER_ONE.magic_defence_potion.0, player_1_effects_left, players_effects_bottom);


        // Load Player 2
        let is_bandaging = PLAYER_TWO.check_bandage();
        let is_meditating = PLAYER_TWO.check_meditate();
        let is_resting = PLAYER_TWO.check_rest();

        let is_stunned = PLAYER_TWO.check_stun();
        let is_mesmerised = PLAYER_TWO.check_mesmerise();
        let is_rooted = PLAYER_TWO.check_root();
        let is_reflection = PLAYER_TWO.check_reflection();
        let is_confused = PLAYER_TWO.check_confuse();
        let is_dampened = PLAYER_TWO.check_dampen();
        let is_angered = PLAYER_TWO.check_anger();
        let is_serum = PLAYER_TWO.check_serum();
        let is_hateful = PLAYER_TWO.check_hate();
        let is_forgetful = PLAYER_TWO.check_forget();

        let is_crushed = PLAYER_TWO.check_crush();
        let is_interrupted = PLAYER_TWO.check_interrupt();
        let is_fury = PLAYER_TWO.check_fury();

        let is_poisoned = PLAYER_TWO.check_poison();
        let is_recovering = PLAYER_TWO.check_recover();

        let is_damage_potion_active = PLAYER_TWO.check_damage_potion();
        let is_defence_potion_active = PLAYER_TWO.check_defence_potion();
        let is_magic_defence_potion_active = PLAYER_TWO.check_magic_defence_potion();

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_bandaging, PLAYER_TWO.action, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_meditating, PLAYER_TWO.action, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_resting, PLAYER_TWO.action, player_2_effects_left, players_effects_bottom);

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_stunned, PLAYER_TWO.stun.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_mesmerised, PLAYER_TWO.mesmerise.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_rooted, PLAYER_TWO.root.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_reflection, PLAYER_TWO.reflection.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_confused, PLAYER_TWO.confuse.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_dampened, PLAYER_TWO.dampen.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_angered, PLAYER_TWO.anger.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_serum, PLAYER_TWO.serum.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_hateful, PLAYER_TWO.hate.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_forgetful, PLAYER_TWO.forget.0, player_2_effects_left, players_effects_bottom);

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_poisoned, PLAYER_TWO.poison.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_recovering, PLAYER_TWO.recover.0, player_2_effects_left, players_effects_bottom);

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_bleeding, PLAYER_TWO.bleed.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_exhausted, PLAYER_TWO.exhaust.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_mana_draining, PLAYER_TWO.mana_drain.0, player_2_effects_left, players_effects_bottom);

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_crushed, PLAYER_TWO.crush.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_interrupted, PLAYER_TWO.interrupt.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_fury, PLAYER_TWO.fury.0, player_2_effects_left, players_effects_bottom);

        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_damage_potion_active, PLAYER_TWO.damage_potion.0, player_2_effects_left, players_effects_bottom);
        player_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_defence_potion_active, PLAYER_TWO.defence_potion.0, player_2_effects_left, players_effects_bottom);
        _ = display_effects_icon(&mut commands, &asset_server, is_magic_defence_potion_active, PLAYER_TWO.magic_defence_potion.0, player_2_effects_left, players_effects_bottom);

        

        // Load Creature 1
        let is_bandaging = CREATURE_ONE.check_bandage();
        let is_meditating = CREATURE_ONE.check_meditate();
        let is_resting = CREATURE_ONE.check_rest();

        let is_stunned = CREATURE_ONE.check_stun();
        let is_mesmerised = CREATURE_ONE.check_mesmerise();
        let is_rooted = CREATURE_ONE.check_root();
        let is_reflection = CREATURE_ONE.check_reflection();
        let is_confused = CREATURE_ONE.check_confuse();
        let is_dampened = CREATURE_ONE.check_dampen();
        let is_angered = CREATURE_ONE.check_anger();
        let is_serum = CREATURE_ONE.check_serum();
        let is_hateful = CREATURE_ONE.check_hate();
        let is_forgetful = CREATURE_ONE.check_forget();

        let is_crushed = CREATURE_ONE.check_crush();
        let is_interrupted = CREATURE_ONE.check_interrupt();
        let is_fury = CREATURE_ONE.check_fury();

        let is_poisoned = CREATURE_ONE.check_poison();
        let is_recovering = CREATURE_ONE.check_recover();

        let is_damage_potion_active = CREATURE_ONE.check_damage_potion();
        let is_defence_potion_active = CREATURE_ONE.check_defence_potion();
        let is_magic_defence_potion_active = CREATURE_ONE.check_magic_defence_potion();

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_bandaging, CREATURE_ONE.action, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_meditating, CREATURE_ONE.action, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_resting, CREATURE_ONE.action, creature_1_effects_left, creature_effects_bottom);

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_stunned, CREATURE_ONE.stun.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_mesmerised, CREATURE_ONE.mesmerise.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_rooted, CREATURE_ONE.root.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_reflection, CREATURE_ONE.reflection.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_confused, CREATURE_ONE.confuse.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_dampened, CREATURE_ONE.dampen.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_angered, CREATURE_ONE.anger.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_serum, CREATURE_ONE.serum.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_hateful, CREATURE_ONE.hate.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_forgetful, CREATURE_ONE.forget.0, creature_1_effects_left, creature_effects_bottom);

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_poisoned, CREATURE_ONE.poison.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_recovering, CREATURE_ONE.recover.0, creature_1_effects_left, creature_effects_bottom);

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_bleeding, CREATURE_ONE.bleed.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_exhausted, CREATURE_ONE.exhaust.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_mana_draining, CREATURE_ONE.mana_drain.0, creature_1_effects_left, creature_effects_bottom);

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_crushed, CREATURE_ONE.crush.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_interrupted, CREATURE_ONE.interrupt.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_fury, CREATURE_ONE.fury.0, creature_1_effects_left, creature_effects_bottom);

        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_damage_potion_active, CREATURE_ONE.damage_potion.0, creature_1_effects_left, creature_effects_bottom);
        creature_1_effects_left = display_effects_icon(&mut commands, &asset_server, is_defence_potion_active, CREATURE_ONE.defence_potion.0, creature_1_effects_left, creature_effects_bottom);
        _ = display_effects_icon(&mut commands, &asset_server, is_magic_defence_potion_active, CREATURE_ONE.magic_defence_potion.0, creature_1_effects_left, creature_effects_bottom);

        
        
        // Load Creature 2
        let is_bandaging = CREATURE_TWO.check_bandage();
        let is_meditating = CREATURE_TWO.check_meditate();
        let is_resting = CREATURE_TWO.check_rest();

        let is_stunned = CREATURE_TWO.check_stun();
        let is_mesmerised = CREATURE_TWO.check_mesmerise();
        let is_rooted = CREATURE_TWO.check_root();
        let is_reflection = CREATURE_TWO.check_reflection();
        let is_confused = CREATURE_TWO.check_confuse();
        let is_dampened = CREATURE_TWO.check_dampen();
        let is_angered = CREATURE_TWO.check_anger();
        let is_serum = CREATURE_TWO.check_serum();
        let is_hateful = CREATURE_TWO.check_hate();
        let is_forgetful = CREATURE_TWO.check_forget();

        let is_crushed = CREATURE_TWO.check_crush();
        let is_interrupted = CREATURE_TWO.check_interrupt();
        let is_fury = CREATURE_TWO.check_fury();

        let is_poisoned = CREATURE_TWO.check_poison();
        let is_recovering = CREATURE_TWO.check_recover();

        let is_damage_potion_active = CREATURE_TWO.check_damage_potion();
        let is_defence_potion_active = CREATURE_TWO.check_defence_potion();
        let is_magic_defence_potion_active = CREATURE_TWO.check_magic_defence_potion();

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_bandaging, CREATURE_TWO.action, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_meditating, CREATURE_TWO.action, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_resting, CREATURE_TWO.action, creature_2_effects_left, creature_effects_bottom);

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_stunned, CREATURE_TWO.stun.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_mesmerised, CREATURE_TWO.mesmerise.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_rooted, CREATURE_TWO.root.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_reflection, CREATURE_TWO.reflection.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_confused, CREATURE_TWO.confuse.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_dampened, CREATURE_TWO.dampen.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_angered, CREATURE_TWO.anger.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_serum, CREATURE_TWO.serum.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_hateful, CREATURE_TWO.hate.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_forgetful, CREATURE_TWO.forget.0, creature_2_effects_left, creature_effects_bottom);

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_poisoned, CREATURE_TWO.poison.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_recovering, CREATURE_TWO.recover.0, creature_2_effects_left, creature_effects_bottom);

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_bleeding, CREATURE_TWO.bleed.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_exhausted, CREATURE_TWO.exhaust.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_mana_draining, CREATURE_TWO.mana_drain.0, creature_2_effects_left, creature_effects_bottom);

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_crushed, CREATURE_TWO.crush.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_interrupted, CREATURE_TWO.interrupt.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_fury, CREATURE_TWO.fury.0, creature_2_effects_left, creature_effects_bottom);

        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_damage_potion_active, CREATURE_TWO.damage_potion.0, creature_2_effects_left, creature_effects_bottom);
        creature_2_effects_left = display_effects_icon(&mut commands, &asset_server, is_defence_potion_active, CREATURE_TWO.defence_potion.0, creature_2_effects_left, creature_effects_bottom);
        _ = display_effects_icon(&mut commands, &asset_server, is_magic_defence_potion_active, CREATURE_TWO.magic_defence_potion.0, creature_2_effects_left, creature_effects_bottom);

        
        
        // Load Creature 3
        let is_bandaging = CREATURE_THREE.check_bandage();
        let is_meditating = CREATURE_THREE.check_meditate();
        let is_resting = CREATURE_THREE.check_rest();

        let is_stunned = CREATURE_THREE.check_stun();
        let is_mesmerised = CREATURE_THREE.check_mesmerise();
        let is_rooted = CREATURE_THREE.check_root();
        let is_reflection = CREATURE_THREE.check_reflection();
        let is_confused = CREATURE_THREE.check_confuse();
        let is_dampened = CREATURE_THREE.check_dampen();
        let is_angered = CREATURE_THREE.check_anger();
        let is_serum = CREATURE_THREE.check_serum();
        let is_hateful = CREATURE_THREE.check_hate();
        let is_forgetful = CREATURE_THREE.check_forget();

        let is_crushed = CREATURE_THREE.check_crush();
        let is_interrupted = CREATURE_THREE.check_interrupt();
        let is_fury = CREATURE_THREE.check_fury();

        let is_poisoned = CREATURE_THREE.check_poison();
        let is_recovering = CREATURE_THREE.check_recover();

        let is_damage_potion_active = CREATURE_THREE.check_damage_potion();
        let is_defence_potion_active = CREATURE_THREE.check_defence_potion();
        let is_magic_defence_potion_active = CREATURE_THREE.check_magic_defence_potion();

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_bandaging, CREATURE_THREE.action, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_meditating, CREATURE_THREE.action, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_resting, CREATURE_THREE.action, creature_3_effects_left, creature_effects_bottom);

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_stunned, CREATURE_THREE.stun.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_mesmerised, CREATURE_THREE.mesmerise.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_rooted, CREATURE_THREE.root.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_reflection, CREATURE_THREE.reflection.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_confused, CREATURE_THREE.confuse.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_dampened, CREATURE_THREE.dampen.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_angered, CREATURE_THREE.anger.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_serum, CREATURE_THREE.serum.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_hateful, CREATURE_THREE.hate.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_forgetful, CREATURE_THREE.forget.0, creature_3_effects_left, creature_effects_bottom);

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_poisoned, CREATURE_THREE.poison.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_recovering, CREATURE_THREE.recover.0, creature_3_effects_left, creature_effects_bottom);

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_bleeding, CREATURE_THREE.bleed.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_exhausted, CREATURE_THREE.exhaust.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_mana_draining, CREATURE_THREE.mana_drain.0, creature_3_effects_left, creature_effects_bottom);

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_crushed, CREATURE_THREE.crush.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_interrupted, CREATURE_THREE.interrupt.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_fury, CREATURE_THREE.fury.0, creature_3_effects_left, creature_effects_bottom);

        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_damage_potion_active, CREATURE_THREE.damage_potion.0, creature_3_effects_left, creature_effects_bottom);
        creature_3_effects_left = display_effects_icon(&mut commands, &asset_server, is_defence_potion_active, CREATURE_THREE.defence_potion.0, creature_3_effects_left, creature_effects_bottom);
        _ = display_effects_icon(&mut commands, &asset_server, is_magic_defence_potion_active, CREATURE_THREE.magic_defence_potion.0, creature_3_effects_left, creature_effects_bottom);
    }
}
    
    

pub fn despawn_effect_icons_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<EffectIcon>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


// ----------------------------------------------
// Function builds a slot on the battle window representing an active effect on a player

fn display_effects_icon(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    effect_is_active: bool, 
    action: Action,
    mut left: f32,
    bottom: f32
) -> f32 {

    if effect_is_active {

        let image_file_path = images::get_image_from_action(action.clone());
        
        commands 
            .spawn_bundle(NodeBundle {
                style: Style {
                    size: Size::new(Val::Px(0.0), Val::Px(0.0)),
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
            .insert(Name::new("EffectIcon"))
            .insert(EffectIcon)

            .with_children(|parent| {

                parent // SPELL_SLOT
                    .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, BATTLE_EFFECT_SLOT_WIDTH, BATTLE_EFFECT_SLOT_HEIGHT, &image_file_path ))
                    ;
            })
            ;

        left += 27.0;
        left
    } else {
        left
    }
}