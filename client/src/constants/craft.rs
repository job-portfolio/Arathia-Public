
use rand::Rng;

use crate::items::Item;

// enum CraftType {
//     Blacksmithing,
//     Alchemy,
//     Spellcrafting,
//     Runecarving,
//     None
// }

pub fn check_for_minimum_skill_requirement(crafting_skill: u32, crafting_skill_requirement: u32) -> bool {
    
    if crafting_skill < crafting_skill_requirement {
        return false
    } else {
        return true
    }
}

pub fn check_craft_successful(crafting_skill: u32, crafting_skill_requirement: u32) -> bool {

    // check for assured success
    if crafting_skill >= crafting_skill_requirement + 200 {
        return true
    } else {
        
        let roll: u32 = rand::thread_rng().gen_range(1..=200);
        
        let success_chance: u32 = crafting_skill - crafting_skill_requirement;
        println!("SKILL: {}  ||  REQUIREMENT: {}  |  ROLL: {}  |  CHANCE: {}", crafting_skill, crafting_skill_requirement, roll, success_chance);
        if roll <= success_chance {
            println!("SUCCESS");
            return true
        } else {
            return false
        }
    }
}

// fn check_craft_type(item: &Item) -> CraftType {

//     match item.name.as_str() {

//         // spells
//         "Lesser Anger" => CraftType::Spellcrafting,
//         "Minor Anger" => CraftType::Spellcrafting,
//         "Anger" => CraftType::Spellcrafting,
//         "Major Anger" => CraftType::Spellcrafting,
//         "Greater Anger" => CraftType::Spellcrafting,
        
//         "Lesser Calm" => CraftType::Spellcrafting,
//         "Minor Calm" => CraftType::Spellcrafting,
//         "Calm" => CraftType::Spellcrafting,
//         "Major Calm" => CraftType::Spellcrafting,
//         "Greater Calm" => CraftType::Spellcrafting,
        
//         "Lesser Clarify" => CraftType::Spellcrafting,
//         "Minor Clarify" => CraftType::Spellcrafting,
//         "Clarify" => CraftType::Spellcrafting,
//         "Major Clarify" => CraftType::Spellcrafting,
//         "Greater Clarify" => CraftType::Spellcrafting,

//         "Lesser Confuse" => CraftType::Spellcrafting,
//         "Minor Confuse" => CraftType::Spellcrafting,
//         "Confuse" => CraftType::Spellcrafting,
//         "Major Confuse" => CraftType::Spellcrafting,
//         "Greater Confuse" => CraftType::Spellcrafting,
        
//         "Lesser Cure" => CraftType::Spellcrafting,
//         "Minor Cure" => CraftType::Spellcrafting,
//         "Cure" => CraftType::Spellcrafting,
//         "Major Cure" => CraftType::Spellcrafting,
//         "Greater Cure" => CraftType::Spellcrafting,
        
//         "Lesser Dampen" => CraftType::Spellcrafting,
//         "Minor Dampen" => CraftType::Spellcrafting,
//         "Dampen" => CraftType::Spellcrafting,
//         "Major Dampen" => CraftType::Spellcrafting,
//         "Greater Dampen" => CraftType::Spellcrafting,

//         "Lesser Dry" => CraftType::Spellcrafting,
//         "Minor Dry" => CraftType::Spellcrafting,
//         "Dry" => CraftType::Spellcrafting,
//         "Major Dry" => CraftType::Spellcrafting,
//         "Greater Dry" => CraftType::Spellcrafting,
        
//         "Fire Touch" => CraftType::Spellcrafting,
//         "Fire Dart" => CraftType::Spellcrafting,
//         "Fire Channel" => CraftType::Spellcrafting,
//         "Fireball" => CraftType::Spellcrafting,
//         "Meteor" => CraftType::Spellcrafting,
//         "Explosion" => CraftType::Spellcrafting,

//         "Lesser Focus" => CraftType::Spellcrafting,
//         "Minor Focus" => CraftType::Spellcrafting,
//         "Focus" => CraftType::Spellcrafting,
//         "Major Focus" => CraftType::Spellcrafting,
//         "Greater Focus" => CraftType::Spellcrafting,
        
//         "Lesser Forget" => CraftType::Spellcrafting,
//         "Minor Forget" => CraftType::Spellcrafting,
//         "Forget" => CraftType::Spellcrafting,
//         "Major Forget" => CraftType::Spellcrafting,
//         "Greater Forget" => CraftType::Spellcrafting,
        
//         "Lesser Hate" => CraftType::Spellcrafting,
//         "Minor Hate" => CraftType::Spellcrafting,
//         "Hate" => CraftType::Spellcrafting,
//         "Major Hate" => CraftType::Spellcrafting,
//         "Greater Hate" => CraftType::Spellcrafting,

//         "Lesser Heal" => CraftType::Spellcrafting,
//         "Minor Heal" => CraftType::Spellcrafting,
//         "Heal" => CraftType::Spellcrafting,
//         "Major Heal" => CraftType::Spellcrafting,
//         "Greater Heal" => CraftType::Spellcrafting,

//         "Lesser Kindness" => CraftType::Spellcrafting,
//         "Minor Kindness" => CraftType::Spellcrafting,
//         "Kindness" => CraftType::Spellcrafting,
//         "Major Kindness" => CraftType::Spellcrafting,
//         "Greater Kindness" => CraftType::Spellcrafting,
        
//         "Lesser Mesmerise" => CraftType::Spellcrafting,
//         "Minor Mesmerise" => CraftType::Spellcrafting,
//         "Mesmerise" => CraftType::Spellcrafting,
//         "Major Mesmerise" => CraftType::Spellcrafting,
//         "Greater Mesmerise" => CraftType::Spellcrafting,
        
//         "Lesser Pacify" => CraftType::Spellcrafting,
//         "Minor Pacify" => CraftType::Spellcrafting,
//         "Pacify" => CraftType::Spellcrafting,
//         "Major Pacify" => CraftType::Spellcrafting,
//         "Greater Pacify" => CraftType::Spellcrafting,
        
//         "Lesser Poison" => CraftType::Spellcrafting,
//         "Minor Poison" => CraftType::Spellcrafting,
//         "Poison" => CraftType::Spellcrafting,
//         "Major Poison" => CraftType::Spellcrafting,
//         "Greater Poison" => CraftType::Spellcrafting,
        
//         "Lesser Recover" => CraftType::Spellcrafting,
//         "Minor Recover" => CraftType::Spellcrafting,
//         "Recover" => CraftType::Spellcrafting,
//         "Major Recover" => CraftType::Spellcrafting,
//         "Greater Recover" => CraftType::Spellcrafting,
        
//         "Lesser Reflection" => CraftType::Spellcrafting,
//         "Minor Reflection" => CraftType::Spellcrafting,
//         "Reflection" => CraftType::Spellcrafting,
//         "Major Reflection" => CraftType::Spellcrafting,
//         "Greater Reflection" => CraftType::Spellcrafting,
        
//         "Lesser Remember" => CraftType::Spellcrafting,
//         "Minor Remember" => CraftType::Spellcrafting,
//         "Remember" => CraftType::Spellcrafting,
//         "Major Remember" => CraftType::Spellcrafting,
//         "Greater Remember" => CraftType::Spellcrafting,

//         "Lesser Resurrect" => CraftType::Spellcrafting,
//         "Minor Resurrect" => CraftType::Spellcrafting,
//         "Resurrect" => CraftType::Spellcrafting,
//         "Major Resurrect" => CraftType::Spellcrafting,
//         "Greater Resurrect" => CraftType::Spellcrafting,
        
//         "Lesser Root" => CraftType::Spellcrafting,
//         "Minor Root" => CraftType::Spellcrafting,
//         "Root" => CraftType::Spellcrafting,
//         "Major Root" => CraftType::Spellcrafting,
//         "Greater Root" => CraftType::Spellcrafting,
        
//         "Lesser Serum" => CraftType::Spellcrafting,
//         "Minor Serum" => CraftType::Spellcrafting,
//         "Serum" => CraftType::Spellcrafting,
//         "Major Serum" => CraftType::Spellcrafting,
//         "Greater Serum" => CraftType::Spellcrafting,
        
//         "Lesser Stun" => CraftType::Spellcrafting,
//         "Minor Stun" => CraftType::Spellcrafting,
//         "Stun" => CraftType::Spellcrafting,
//         "Major Stun" => CraftType::Spellcrafting,
//         "Greater Stun" => CraftType::Spellcrafting,

//         "Lesser Pervade" => CraftType::Spellcrafting,
//         "Minor Pervade" => CraftType::Spellcrafting,
//         "Pervade" => CraftType::Spellcrafting,
//         "Major Pervade" => CraftType::Spellcrafting,
//         "Greater Pervade" => CraftType::Spellcrafting,

//         "Lesser Venom" => CraftType::Spellcrafting,
//         "Minor Venom" => CraftType::Spellcrafting,
//         "Venom" => CraftType::Spellcrafting,
//         "Major Venom" => CraftType::Spellcrafting,
//         "Greater Venom" => CraftType::Spellcrafting,

//         // abilties
//         "Lesser Bleed" => CraftType::Runecarving,
//         "Minor Bleed" => CraftType::Runecarving,
//         "Bleed" => CraftType::Runecarving,
//         "Major Bleed" => CraftType::Runecarving,
//         "Greater Bleed" => CraftType::Runecarving,

//         "Lesser Crush" => CraftType::Runecarving,
//         "Minor Crush" => CraftType::Runecarving,
//         "Crush" => CraftType::Runecarving,
//         "Major Crush" => CraftType::Runecarving,
//         "Greater Crush" => CraftType::Runecarving,

//         "Lesser Exhaust" => CraftType::Runecarving,
//         "Minor Exhaust" => CraftType::Runecarving,
//         "Exhaust" => CraftType::Runecarving,
//         "Major Exhaust" => CraftType::Runecarving,
//         "Greater Exhaust" => CraftType::Runecarving,

//         "Lesser Flurry" => CraftType::Runecarving,
//         "Minor Flurry" => CraftType::Runecarving,
//         "Flurry" => CraftType::Runecarving,
//         "Major Flurry" => CraftType::Runecarving,
//         "Greater Flurry" => CraftType::Runecarving,

//         "Lesser Fury" => CraftType::Runecarving,
//         "Minor Fury" => CraftType::Runecarving,
//         "Fury" => CraftType::Runecarving,
//         "Major Fury" => CraftType::Runecarving,
//         "Greater Fury" => CraftType::Runecarving,

//         "Lesser Heavy Blow" => CraftType::Runecarving,
//         "Minor Heavy Blow" => CraftType::Runecarving,
//         "Heavy Blow" => CraftType::Runecarving,
//         "Major Heavy Blow" => CraftType::Runecarving,
//         "Greater Heavy Blow" => CraftType::Runecarving,

//         "Lesser Interrupt" => CraftType::Runecarving,
//         "Minor Interrupt" => CraftType::Runecarving,
//         "Interrupt" => CraftType::Runecarving,
//         "Major Interrupt" => CraftType::Runecarving,
//         "Greater Interrupt" => CraftType::Runecarving,

//         "Lesser Mana Drain" => CraftType::Runecarving,
//         "Minor Mana Drain" => CraftType::Runecarving,
//         "Mana Drain" => CraftType::Runecarving,
//         "Major Mana Drain" => CraftType::Runecarving,
//         "Greater Mana Drain" => CraftType::Runecarving,

//         "Lesser Protect" => CraftType::Runecarving,
//         "Minor Protect" => CraftType::Runecarving,
//         "Protect" => CraftType::Runecarving,
//         "Major Protect" => CraftType::Runecarving,
//         "Greater Protect" => CraftType::Runecarving,

//         "Lesser Provoke" => CraftType::Runecarving,
//         "Minor Provoke" => CraftType::Runecarving,
//         "Provoke" => CraftType::Runecarving,
//         "Major Provoke" => CraftType::Runecarving,
//         "Greater Provoke" => CraftType::Runecarving,

//         "Lesser Slash" => CraftType::Runecarving,
//         "Minor Slash" => CraftType::Runecarving,
//         "Slash" => CraftType::Runecarving,
//         "Major Slash" => CraftType::Runecarving,
//         "Greater Slash" => CraftType::Runecarving,

//         // swords
//         "Wooden Sword" => CraftType::Blacksmithing,
//         "Bronze Sword" => CraftType::Blacksmithing,
//         "Iron Sword" => CraftType::Blacksmithing,
//         "Gold Sword" => CraftType::Blacksmithing,
//         "Dragonscale Sword" => CraftType::Blacksmithing,
        
//         // staffs
//         "Wooden Staff" => CraftType::Blacksmithing,
//         "Bronze Staff" => CraftType::Blacksmithing,
//         "Iron Staff" => CraftType::Blacksmithing,
//         "Gold Staff" => CraftType::Blacksmithing,
//         "Dragonscale Staff" => CraftType::Blacksmithing,
        
//         // shields
//         "Wooden Shield" => CraftType::Blacksmithing,
//         "Bronze Shield" => CraftType::Blacksmithing,
//         "Iron Shield" => CraftType::Blacksmithing,
//         "Gold Shield" => CraftType::Blacksmithing,
//         "Dragonscale Shield" => CraftType::Blacksmithing,
        
//         // totems
//         "Wooden Totem" => CraftType::Blacksmithing,
//         "Bronze Totem" => CraftType::Blacksmithing,
//         "Iron Totem" => CraftType::Blacksmithing,
//         "Gold Totem" => CraftType::Blacksmithing,
//         "Dragonscale Totem" => CraftType::Blacksmithing,
        
//         // axes
//         "Wooden Axe" => CraftType::Blacksmithing,
//         "Bronze Axe" => CraftType::Blacksmithing,
//         "Iron Axe" => CraftType::Blacksmithing,
//         "Gold Axe" => CraftType::Blacksmithing,
//         "Dragonscale Axe" => CraftType::Blacksmithing,

//         // warrior armour
//         "Ripped Belt" => CraftType::Blacksmithing,
//         "Ripped Gloves" => CraftType::Blacksmithing,
//         "Ripped Helmet" => CraftType::Blacksmithing,
//         "Ripped Leggings" => CraftType::Blacksmithing,
//         "Ripped Necklace" => CraftType::Blacksmithing,
//         "Ripped Ring" => CraftType::Blacksmithing,
//         "Ripped Boots" => CraftType::Blacksmithing,
//         "Ripped Trinket" => CraftType::Blacksmithing,
//         "Ripped Tunic" => CraftType::Blacksmithing,
        
//         "Leather Belt" => CraftType::Blacksmithing,
//         "Leather Gloves" => CraftType::Blacksmithing,
//         "Leather Helmet" => CraftType::Blacksmithing,
//         "Leather Leggings" => CraftType::Blacksmithing,
//         "Leather Necklace" => CraftType::Blacksmithing,
//         "Leather Ring" => CraftType::Blacksmithing,
//         "Leather Boots" => CraftType::Blacksmithing,
//         "Leather Trinket" => CraftType::Blacksmithing,
//         "Leather Tunic" => CraftType::Blacksmithing,
        
//         "Chainmail Belt" => CraftType::Blacksmithing,
//         "Chainmail Gloves" => CraftType::Blacksmithing,
//         "Chainmail Helmet" => CraftType::Blacksmithing,
//         "Chainmail Leggings" => CraftType::Blacksmithing,
//         "Chainmail Necklace" => CraftType::Blacksmithing,
//         "Chainmail Ring" => CraftType::Blacksmithing,
//         "Chainmail Boots" => CraftType::Blacksmithing,
//         "Chainmail Trinket" => CraftType::Blacksmithing,
//         "Chainmail Tunic" => CraftType::Blacksmithing,
        
//         "Plate Belt" => CraftType::Blacksmithing,
//         "Plate Gloves" => CraftType::Blacksmithing,
//         "Plate Helmet" => CraftType::Blacksmithing,
//         "Plate Leggings" => CraftType::Blacksmithing,
//         "Plate Necklace" => CraftType::Blacksmithing,
//         "Plate Ring" => CraftType::Blacksmithing,
//         "Plate Boots" => CraftType::Blacksmithing,
//         "Plate Trinket" => CraftType::Blacksmithing,
//         "Plate Tunic" => CraftType::Blacksmithing,
        
//         "Dragonscale Belt" => CraftType::Blacksmithing,
//         "Dragonscale Gloves" => CraftType::Blacksmithing,
//         "Dragonscale Helmet" => CraftType::Blacksmithing,
//         "Dragonscale Leggings" => CraftType::Blacksmithing,
//         "Dragonscale Necklace" => CraftType::Blacksmithing,
//         "Dragonscale Ring" => CraftType::Blacksmithing,
//         "Dragonscale Boots" => CraftType::Blacksmithing,
//         "Dragonscale Trinket" => CraftType::Blacksmithing,
//         "Dragonscale Tunic" => CraftType::Blacksmithing,
        
//         // caster armour
//         "Cloth Belt" => CraftType::Blacksmithing,
//         "Cloth Gloves" => CraftType::Blacksmithing,
//         "Cloth Helmet" => CraftType::Blacksmithing,
//         "Cloth Leggings" => CraftType::Blacksmithing,
//         "Cloth Necklace" => CraftType::Blacksmithing,
//         "Cloth Ring" => CraftType::Blacksmithing,
//         "Cloth Boots" => CraftType::Blacksmithing,
//         "Cloth Trinket" => CraftType::Blacksmithing,
//         "Cloth Tunic" => CraftType::Blacksmithing,
        
//         "Satin Belt" => CraftType::Blacksmithing,
//         "Satin Gloves" => CraftType::Blacksmithing,
//         "Satin Helmet" => CraftType::Blacksmithing,
//         "Satin Leggings" => CraftType::Blacksmithing,
//         "Satin Necklace" => CraftType::Blacksmithing,
//         "Satin Ring" => CraftType::Blacksmithing,
//         "Satin Boots" => CraftType::Blacksmithing,
//         "Satin Trinket" => CraftType::Blacksmithing,
//         "Satin Tunic" => CraftType::Blacksmithing,
        
//         "Silk Belt" => CraftType::Blacksmithing,
//         "Silk Gloves" => CraftType::Blacksmithing,
//         "Silk Helmet" => CraftType::Blacksmithing,
//         "Silk Leggings" => CraftType::Blacksmithing,
//         "Silk Necklace" => CraftType::Blacksmithing,
//         "Silk Ring" => CraftType::Blacksmithing,
//         "Silk Boots" => CraftType::Blacksmithing,
//         "Silk Trinket" => CraftType::Blacksmithing,
//         "Silk Tunic" => CraftType::Blacksmithing,
        
//         "Feather Belt" => CraftType::Blacksmithing,
//         "Feather Gloves" => CraftType::Blacksmithing,
//         "Feather Helmet" => CraftType::Blacksmithing,
//         "Feather Leggings" => CraftType::Blacksmithing,
//         "Feather Necklace" => CraftType::Blacksmithing,
//         "Feather Ring" => CraftType::Blacksmithing,
//         "Feather Boots" => CraftType::Blacksmithing,
//         "Feather Trinket" => CraftType::Blacksmithing,
//         "Feather Tunic" => CraftType::Blacksmithing,
        
//         "Dragonskin Belt" => CraftType::Blacksmithing,
//         "Dragonskin Gloves" => CraftType::Blacksmithing,
//         "Dragonskin Helmet" => CraftType::Blacksmithing,
//         "Dragonskin Leggings" => CraftType::Blacksmithing,
//         "Dragonskin Necklace" => CraftType::Blacksmithing,
//         "Dragonskin Ring" => CraftType::Blacksmithing,
//         "Dragonskin Boots" => CraftType::Blacksmithing,
//         "Dragonskin Trinket" => CraftType::Blacksmithing,
//         "Dragonskin Tunic" => CraftType::Blacksmithing,

//         // potions
//         "Lesser Damage" => CraftType::Alchemy,
//         "Minor Damage" => CraftType::Alchemy,
//         "Damage" => CraftType::Alchemy,
//         "Major Damage" => CraftType::Alchemy,
//         "Greater Damage" => CraftType::Alchemy,
        
//         "Lesser Defence" => CraftType::Alchemy,
//         "Minor Defence" => CraftType::Alchemy,
//         "Defence" => CraftType::Alchemy,
//         "Major Defence" => CraftType::Alchemy,
//         "Greater Defence" => CraftType::Alchemy,
        
//         "Lesser Health" => CraftType::Alchemy,
//         "Minor Health" => CraftType::Alchemy,
//         "Health" => CraftType::Alchemy,
//         "Major Health" => CraftType::Alchemy,
//         "Greater Health" => CraftType::Alchemy,
        
//         "Lesser Magic Defence" => CraftType::Alchemy,
//         "Minor Magic Defence" => CraftType::Alchemy,
//         "Magic Defence" => CraftType::Alchemy,
//         "Major Magic Defence" => CraftType::Alchemy,
//         "Greater Magic Defence" => CraftType::Alchemy,
        
//         "Lesser Mana" => CraftType::Alchemy,
//         "Minor Mana" => CraftType::Alchemy,
//         "Mana" => CraftType::Alchemy,
//         "Major Mana" => CraftType::Alchemy,
//         "Greater Mana" => CraftType::Alchemy,
        
//         "Lesser Stamina" => CraftType::Alchemy,
//         "Minor Stamina" => CraftType::Alchemy,
//         "Stamina" => CraftType::Alchemy,
//         "Major Stamina" => CraftType::Alchemy,
//         "Greater Stamina" => CraftType::Alchemy,

//         _ => {
//             println!("check_craft_type() unable to match {} with a CraftType", item.name.as_str());
//             CraftType::None
//         }
//     }
// }

pub fn get_crafting_skill_requirement(item: &Item) -> u32 {

    let crafting_skill_requirement = match item.name.as_str() {

        // spells
        "Lesser Anger" => 0,
        "Minor Anger" => 200,
        "Anger" => 400,
        "Major Anger" => 600,
        "Greater Anger" => 800,
        
        "Lesser Calm" => 0,
        "Minor Calm" => 200,
        "Calm" => 400,
        "Major Calm" => 600,
        "Greater Calm" => 800,
        
        "Lesser Clarify" => 0,
        "Minor Clarify" => 200,
        "Clarify" => 400,
        "Major Clarify" => 600,
        "Greater Clarify" => 800,

        "Lesser Confuse" => 0,
        "Minor Confuse" => 200,
        "Confuse" => 400,
        "Major Confuse" => 600,
        "Greater Confuse" => 800,
        
        "Lesser Cure" => 0,
        "Minor Cure" => 200,
        "Cure" => 400,
        "Major Cure" => 600,
        "Greater Cure" => 800,
        
        "Lesser Dampen" => 0,
        "Minor Dampen" => 200,
        "Dampen" => 400,
        "Major Dampen" => 600,
        "Greater Dampen" => 800,

        "Lesser Dry" => 0,
        "Minor Dry" => 200,
        "Dry" => 400,
        "Major Dry" => 600,
        "Greater Dry" => 800,
        
        "Fire Touch" => 0,
        "Fire Dart" => 100,
        "Fire Channel" => 200,
        "Fireball" => 400,
        "Meteor" => 600,
        "Explosion" => 800,

        "Lesser Focus" => 0,
        "Minor Focus" => 200,
        "Focus" => 400,
        "Major Focus" => 600,
        "Greater Focus" => 800,
        
        "Lesser Forget" => 0,
        "Minor Forget" => 200,
        "Forget" => 400,
        "Major Forget" => 600,
        "Greater Forget" => 800,
        
        "Lesser Hate" => 0,
        "Minor Hate" => 200,
        "Hate" => 400,
        "Major Hate" => 600,
        "Greater Hate" => 800,

        "Lesser Heal" => 0,
        "Minor Heal" => 200,
        "Heal" => 400,
        "Major Heal" => 600,
        "Greater Heal" => 800,

        "Lesser Kindness" => 0,
        "Minor Kindness" => 200,
        "Kindness" => 400,
        "Major Kindness" => 600,
        "Greater Kindness" => 800,
        
        "Lesser Mesmerise" => 0,
        "Minor Mesmerise" => 200,
        "Mesmerise" => 400,
        "Major Mesmerise" => 600,
        "Greater Mesmerise" => 800,
        
        "Lesser Pacify" => 0,
        "Minor Pacify" => 200,
        "Pacify" => 400,
        "Major Pacify" => 600,
        "Greater Pacify" => 800,
        
        "Lesser Poison" => 0,
        "Minor Poison" => 200,
        "Poison" => 400,
        "Major Poison" => 600,
        "Greater Poison" => 800,
        
        "Lesser Recover" => 0,
        "Minor Recover" => 200,
        "Recover" => 400,
        "Major Recover" => 600,
        "Greater Recover" => 800,
        
        "Lesser Reflection" => 0,
        "Minor Reflection" => 200,
        "Reflection" => 400,
        "Major Reflection" => 600,
        "Greater Reflection" => 800,
        
        "Lesser Remember" => 0,
        "Minor Remember" => 200,
        "Remember" => 400,
        "Major Remember" => 600,
        "Greater Remember" => 800,

        "Lesser Resurrect" => 0,
        "Minor Resurrect" => 200,
        "Resurrect" => 400,
        "Major Resurrect" => 600,
        "Greater Resurrect" => 800,
        
        "Lesser Root" => 0,
        "Minor Root" => 200,
        "Root" => 400,
        "Major Root" => 600,
        "Greater Root" => 800,
        
        "Lesser Serum" => 0,
        "Minor Serum" => 200,
        "Serum" => 400,
        "Major Serum" => 600,
        "Greater Serum" => 800,
        
        "Lesser Stun" => 0,
        "Minor Stun" => 200,
        "Stun" => 400,
        "Major Stun" => 600,
        "Greater Stun" => 800,

        "Lesser Pervade" => 0,
        "Minor Pervade" => 200,
        "Pervade" => 400,
        "Major Pervade" => 600,
        "Greater Pervade" => 800,

        "Lesser Venom" => 0,
        "Minor Venom" => 200,
        "Venom" => 400,
        "Major Venom" => 600,
        "Greater Venom" => 800,

        // abilties
        "Lesser Bleed" => 0,
        "Minor Bleed" => 200,
        "Bleed" => 400,
        "Major Bleed" => 600,
        "Greater Bleed" => 800,

        "Lesser Crush" => 0,
        "Minor Crush" => 200,
        "Crush" => 400,
        "Major Crush" => 600,
        "Greater Crush" => 800,

        "Lesser Exhaust" => 0,
        "Minor Exhaust" => 200,
        "Exhaust" => 400,
        "Major Exhaust" => 600,
        "Greater Exhaust" => 800,

        "Lesser Flurry" => 0,
        "Minor Flurry" => 200,
        "Flurry" => 400,
        "Major Flurry" => 600,
        "Greater Flurry" => 800,

        "Lesser Fury" => 0,
        "Minor Fury" => 200,
        "Fury" => 400,
        "Major Fury" => 600,
        "Greater Fury" => 800,

        "Lesser Heavy Blow" => 0,
        "Minor Heavy Blow" => 200,
        "Heavy Blow" => 400,
        "Major Heavy Blow" => 600,
        "Greater Heavy Blow" => 800,

        "Lesser Interrupt" => 0,
        "Minor Interrupt" => 200,
        "Interrupt" => 400,
        "Major Interrupt" => 600,
        "Greater Interrupt" => 800,

        "Lesser Mana Drain" => 0,
        "Minor Mana Drain" => 200,
        "Mana Drain" => 400,
        "Major Mana Drain" => 600,
        "Greater Mana Drain" => 800,

        "Lesser Protect" => 0,
        "Minor Protect" => 200,
        "Protect" => 400,
        "Major Protect" => 600,
        "Greater Protect" => 800,

        "Lesser Provoke" => 0,
        "Minor Provoke" => 200,
        "Provoke" => 400,
        "Major Provoke" => 600,
        "Greater Provoke" => 800,

        "Lesser Slash" => 0,
        "Minor Slash" => 200,
        "Slash" => 400,
        "Major Slash" => 600,
        "Greater Slash" => 800,

        // swords
        "Wooden Sword" => 0,
        "Bronze Sword" => 200,
        "Iron Sword" => 400,
        "Gold Sword" => 600,
        "Dragonscale Sword" => 800,
        
        // staffs
        "Wooden Staff" => 0,
        "Bronze Staff" => 200,
        "Iron Staff" => 400,
        "Gold Staff" => 600,
        "Dragonscale Staff" => 800,
        
        // shields
        "Wooden Shield" => 0,
        "Bronze Shield" => 200,
        "Iron Shield" => 400,
        "Gold Shield" => 600,
        "Dragonscale Shield" => 800,
        
        // totems
        "Wooden Totem" => 0,
        "Bronze Totem" => 200,
        "Iron Totem" => 400,
        "Gold Totem" => 600,
        "Dragonscale Totem" => 800,
        
        // axes
        "Wooden Axe" => 0,
        "Bronze Axe" => 200,
        "Iron Axe" => 400,
        "Gold Axe" => 600,
        "Dragonscale Axe" => 800,

        // warrior armour
        "Ripped Belt" => 0,
        "Ripped Gloves" => 0,
        "Ripped Helmet" => 0,
        "Ripped Leggings" => 0,
        "Ripped Necklace" => 0,
        "Ripped Ring" => 0,
        "Ripped Boots" => 0,
        "Ripped Trinket" => 0,
        "Ripped Tunic" => 0,
        
        "Leather Belt" => 200,
        "Leather Gloves" => 200,
        "Leather Helmet" => 200,
        "Leather Leggings" => 200,
        "Leather Necklace" => 200,
        "Leather Ring" => 200,
        "Leather Boots" => 200,
        "Leather Trinket" => 200,
        "Leather Tunic" => 200,
        
        "Chainmail Belt" => 400,
        "Chainmail Gloves" => 400,
        "Chainmail Helmet" => 400,
        "Chainmail Leggings" => 400,
        "Chainmail Necklace" => 400,
        "Chainmail Ring" => 400,
        "Chainmail Boots" => 400,
        "Chainmail Trinket" => 400,
        "Chainmail Tunic" => 400,
        
        "Plate Belt" => 600,
        "Plate Gloves" => 600,
        "Plate Helmet" => 600,
        "Plate Leggings" => 600,
        "Plate Necklace" => 600,
        "Plate Ring" => 600,
        "Plate Boots" => 600,
        "Plate Trinket" => 600,
        "Plate Tunic" => 600,
        
        "Dragonscale Belt" => 800,
        "Dragonscale Gloves" => 800,
        "Dragonscale Helmet" => 800,
        "Dragonscale Leggings" => 800,
        "Dragonscale Necklace" => 800,
        "Dragonscale Ring" => 800,
        "Dragonscale Boots" => 800,
        "Dragonscale Trinket" => 800,
        "Dragonscale Tunic" => 800,
        
        // caster armour
        "Cloth Belt" => 0,
        "Cloth Gloves" => 0,
        "Cloth Helmet" => 0,
        "Cloth Leggings" => 0,
        "Cloth Necklace" => 0,
        "Cloth Ring" => 0,
        "Cloth Boots" => 0,
        "Cloth Trinket" => 0,
        "Cloth Tunic" => 0,
        
        "Satin Belt" => 200,
        "Satin Gloves" => 200,
        "Satin Helmet" => 200,
        "Satin Leggings" => 200,
        "Satin Necklace" => 200,
        "Satin Ring" => 200,
        "Satin Boots" => 200,
        "Satin Trinket" => 200,
        "Satin Tunic" => 200,
        
        "Silk Belt" => 400,
        "Silk Gloves" => 400,
        "Silk Helmet" => 400,
        "Silk Leggings" => 400,
        "Silk Necklace" => 400,
        "Silk Ring" => 400,
        "Silk Boots" => 400,
        "Silk Trinket" => 400,
        "Silk Tunic" => 400,
        
        "Feather Belt" => 600,
        "Feather Gloves" => 600,
        "Feather Helmet" => 600,
        "Feather Leggings" => 600,
        "Feather Necklace" => 600,
        "Feather Ring" => 600,
        "Feather Boots" => 600,
        "Feather Trinket" => 600,
        "Feather Tunic" => 600,
        
        "Dragonskin Belt" => 800,
        "Dragonskin Gloves" => 800,
        "Dragonskin Helmet" => 800,
        "Dragonskin Leggings" => 800,
        "Dragonskin Necklace" => 800,
        "Dragonskin Ring" => 800,
        "Dragonskin Boots" => 800,
        "Dragonskin Trinket" => 800,
        "Dragonskin Tunic" => 800,

        // tablets
        "001 Tablet" => 0,
        "002 Tablet" => 200,
        "003 Tablet" => 300,
        "004 Tablet" => 400,
        "005 Tablet" => 500,
        "006 Tablet" => 600,
        "007 Tablet" => 700,
        "008 Tablet" => 800,


        // potions
        "Lesser Damage" => 0,
        "Minor Damage" => 200,
        "Damage" => 400,
        "Major Damage" => 600,
        "Greater Damage" => 800,
        
        "Lesser Defence" => 0,
        "Minor Defence" => 200,
        "Defence" => 400,
        "Major Defence" => 600,
        "Greater Defence" => 800,
        
        "Lesser Health" => 0,
        "Minor Health" => 200,
        "Health" => 400,
        "Major Health" => 600,
        "Greater Health" => 800,
        
        "Lesser Magic Defence" => 0,
        "Minor Magic Defence" => 200,
        "Magic Defence" => 400,
        "Major Magic Defence" => 600,
        "Greater Magic Defence" => 800,
        
        "Lesser Mana" => 0,
        "Minor Mana" => 200,
        "Mana" => 400,
        "Major Mana" => 600,
        "Greater Mana" => 800,
        
        "Lesser Stamina" => 0,
        "Minor Stamina" => 200,
        "Stamina" => 400,
        "Major Stamina" => 600,
        "Greater Stamina" => 800,
        
        _ => {
            println!("FUNC could not match {} with a crafting_skill_requirement", item.name.as_str() );
            1000
        }
    };
    crafting_skill_requirement
}