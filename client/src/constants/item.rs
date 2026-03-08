
use std::path::Path;
use std::fs::File;
use serde::{Serialize, Deserialize};

use crate::items::ItemType;
use crate::items::SlotType;

pub fn _load_old_item(file_path: &str) -> OldItem {
    println!("FILEPATH: {}", file_path);
    let json_file_path = Path::new(file_path);
    
    let file = File::open(json_file_path).expect("Unable to open Item json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(item) => item,
        Err(e) => {
            println!("load_item was unable to open {}, so Item::empty_item() was passed. |traceback| {}", file_path, e);
            OldItem::_empty_item()
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub struct OldItem {
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub image: String,
    
    // base stats
    pub health: u32,
    pub mana: u32,
    pub stamina: u32,

    pub level: u8,
    pub experience: u32,
    pub slot: String,
    pub proc: String,
    pub quantity: u32,

    // battle stats
    pub physical_attack: u32,
    pub physical_defence: u32,
    pub magical_attack: u32,
    pub magical_defence: u32,

    // recovery stats
    pub vitality: u32,
    pub wisdom: u32,
    pub endurance: u32,

    // hit chance stats
    pub accuracy: u16,
    pub magery: u16,

    // miss chance stats
    pub evasion: u16,
    pub resist: u16,
    
    // Skills - these have levels
    pub blacksmithing: u16,
    pub alchemy: u16,
    pub spellcrafting: u16,
    pub runecarving: u16,

    pub turns: u8,
}

impl OldItem {
    pub fn _empty_item() -> OldItem {
        OldItem {
            name: String::from("Empty"),
            symbol: String::from(""),
            description: String::from(""),
            image: String::from(""),
            
            // base stats
            health: 0,
            mana: 0,
            stamina: 0,
        
            level: 0,
            experience: 0,
            slot: String::from(""),
            proc: String::from(""),
            quantity: 0,
        
            // battle stats
            physical_attack: 0,
            physical_defence: 0,
            magical_attack: 0,
            magical_defence: 0,
        
            // recovery stats
            vitality: 0,
            wisdom: 0,
            endurance: 0,
        
            // hit chance stats
            accuracy: 0,
            magery: 0,
        
            // miss chance stats
            evasion: 0,
            resist: 0,
            
            // skills
            blacksmithing: 0,
            alchemy: 0,
            spellcrafting: 0,
            runecarving: 0,

            turns: 0,
        }
    }
}

// pub fn get_all_items_modified() -> Vec<OldItem> {

//     let mut item_store: Vec<OldItem> = Vec::new();

//     // spells
//     item_store.push( load_old_item("../../assets/items/spells/anger/lesser-anger.json") ); 

//     item_store
// }

pub fn _get_all_items() -> Vec<OldItem> {

    let mut item_store: Vec<OldItem> = Vec::new();

    // spells
    item_store.push( _load_old_item("../../assets/items/spells/anger/lesser-anger.json") );
    item_store.push( _load_old_item("../../assets/items/spells/anger/minor-anger.json") );
    item_store.push( _load_old_item("../../assets/items/spells/anger/anger.json") );
    item_store.push( _load_old_item("../../assets/items/spells/anger/major-anger.json") );
    item_store.push( _load_old_item("../../assets/items/spells/anger/greater-anger.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/calm/lesser-calm.json") );
    item_store.push( _load_old_item("../../assets/items/spells/calm/minor-calm.json") );
    item_store.push( _load_old_item("../../assets/items/spells/calm/calm.json") );
    item_store.push( _load_old_item("../../assets/items/spells/calm/major-calm.json") );
    item_store.push( _load_old_item("../../assets/items/spells/calm/greater-calm.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/clarify/lesser-clarify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/clarify/minor-clarify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/clarify/clarify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/clarify/major-clarify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/clarify/greater-clarify.json") );

    item_store.push( _load_old_item("../../assets/items/spells/confuse/lesser-confuse.json") );
    item_store.push( _load_old_item("../../assets/items/spells/confuse/minor-confuse.json") );
    item_store.push( _load_old_item("../../assets/items/spells/confuse/confuse.json") );
    item_store.push( _load_old_item("../../assets/items/spells/confuse/major-confuse.json") );
    item_store.push( _load_old_item("../../assets/items/spells/confuse/greater-confuse.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/cure/lesser-cure.json") );
    item_store.push( _load_old_item("../../assets/items/spells/cure/minor-cure.json") );
    item_store.push( _load_old_item("../../assets/items/spells/cure/cure.json") );
    item_store.push( _load_old_item("../../assets/items/spells/cure/major-cure.json") );
    item_store.push( _load_old_item("../../assets/items/spells/cure/greater-cure.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/dampen/lesser-dampen.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dampen/minor-dampen.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dampen/dampen.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dampen/major-dampen.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dampen/greater-dampen.json") );

    item_store.push( _load_old_item("../../assets/items/spells/dry/lesser-dry.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dry/minor-dry.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dry/dry.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dry/major-dry.json") );
    item_store.push( _load_old_item("../../assets/items/spells/dry/greater-dry.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/fire/fire-touch.json") );
    item_store.push( _load_old_item("../../assets/items/spells/fire/fire-dart.json") );
    item_store.push( _load_old_item("../../assets/items/spells/fire/fire-channel.json") );
    item_store.push( _load_old_item("../../assets/items/spells/fire/fireball.json") );
    item_store.push( _load_old_item("../../assets/items/spells/fire/meteor.json") );
    item_store.push( _load_old_item("../../assets/items/spells/fire/explosion.json") );

    item_store.push( _load_old_item("../../assets/items/spells/focus/lesser-focus.json") );
    item_store.push( _load_old_item("../../assets/items/spells/focus/minor-focus.json") );
    item_store.push( _load_old_item("../../assets/items/spells/focus/focus.json") );
    item_store.push( _load_old_item("../../assets/items/spells/focus/major-focus.json") );
    item_store.push( _load_old_item("../../assets/items/spells/forget/greater-forget.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/forget/lesser-forget.json") );
    item_store.push( _load_old_item("../../assets/items/spells/forget/minor-forget.json") );
    item_store.push( _load_old_item("../../assets/items/spells/forget/forget.json") );
    item_store.push( _load_old_item("../../assets/items/spells/forget/major-forget.json") );
    item_store.push( _load_old_item("../../assets/items/spells/forget/greater-forget.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/hate/lesser-hate.json") );
    item_store.push( _load_old_item("../../assets/items/spells/hate/minor-hate.json") );
    item_store.push( _load_old_item("../../assets/items/spells/hate/hate.json") );
    item_store.push( _load_old_item("../../assets/items/spells/hate/major-hate.json") );
    item_store.push( _load_old_item("../../assets/items/spells/hate/greater-hate.json") );

    item_store.push( _load_old_item("../../assets/items/spells/heal/lesser-heal.json") );
    item_store.push( _load_old_item("../../assets/items/spells/heal/minor-heal.json") );
    item_store.push( _load_old_item("../../assets/items/spells/heal/heal.json") );
    item_store.push( _load_old_item("../../assets/items/spells/heal/major-heal.json") );
    item_store.push( _load_old_item("../../assets/items/spells/heal/greater-heal.json") );

    item_store.push( _load_old_item("../../assets/items/spells/kindness/lesser-kindness.json") );
    item_store.push( _load_old_item("../../assets/items/spells/kindness/minor-kindness.json") );
    item_store.push( _load_old_item("../../assets/items/spells/kindness/kindness.json") );
    item_store.push( _load_old_item("../../assets/items/spells/kindness/major-kindness.json") );
    item_store.push( _load_old_item("../../assets/items/spells/kindness/greater-kindness.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mesmerise/minor-mesmerise.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mesmerise/mesmerise.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mesmerise/major-mesmerise.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mesmerise/greater-mesmerise.json") );

    item_store.push( _load_old_item("../../assets/items/spells/mobility/lesser-mobility.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mobility/minor-mobility.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mobility/mobility.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mobility/major-mobility.json") );
    item_store.push( _load_old_item("../../assets/items/spells/mobility/greater-mobility.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/pacify/lesser-pacify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pacify/minor-pacify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pacify/pacify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pacify/major-pacify.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pacify/greater-pacify.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/poison/lesser-poison.json") );
    item_store.push( _load_old_item("../../assets/items/spells/poison/minor-poison.json") );
    item_store.push( _load_old_item("../../assets/items/spells/poison/poison.json") );
    item_store.push( _load_old_item("../../assets/items/spells/poison/major-poison.json") );
    item_store.push( _load_old_item("../../assets/items/spells/poison/greater-poison.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/recover/lesser-recover.json") );
    item_store.push( _load_old_item("../../assets/items/spells/recover/minor-recover.json") );
    item_store.push( _load_old_item("../../assets/items/spells/recover/recover.json") );
    item_store.push( _load_old_item("../../assets/items/spells/recover/major-recover.json") );
    item_store.push( _load_old_item("../../assets/items/spells/recover/greater-recover.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/reflection/lesser-reflection.json") );
    item_store.push( _load_old_item("../../assets/items/spells/reflection/minor-reflection.json") );
    item_store.push( _load_old_item("../../assets/items/spells/reflection/reflection.json") );
    item_store.push( _load_old_item("../../assets/items/spells/reflection/major-reflection.json") );
    item_store.push( _load_old_item("../../assets/items/spells/reflection/greater-reflection.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/remember/lesser-remember.json") );
    item_store.push( _load_old_item("../../assets/items/spells/remember/minor-remember.json") );
    item_store.push( _load_old_item("../../assets/items/spells/remember/remember.json") );
    item_store.push( _load_old_item("../../assets/items/spells/remember/major-remember.json") );
    item_store.push( _load_old_item("../../assets/items/spells/remember/greater-remember.json") );

    item_store.push( _load_old_item("../../assets/items/spells/resurrect/lesser-resurrect.json") );
    item_store.push( _load_old_item("../../assets/items/spells/resurrect/minor-resurrect.json") );
    item_store.push( _load_old_item("../../assets/items/spells/resurrect/resurrect.json") );
    item_store.push( _load_old_item("../../assets/items/spells/resurrect/major-resurrect.json") );
    item_store.push( _load_old_item("../../assets/items/spells/resurrect/greater-resurrect.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/root/lesser-root.json") );
    item_store.push( _load_old_item("../../assets/items/spells/root/minor-root.json") );
    item_store.push( _load_old_item("../../assets/items/spells/root/root.json") );
    item_store.push( _load_old_item("../../assets/items/spells/root/major-root.json") );
    item_store.push( _load_old_item("../../assets/items/spells/root/greater-root.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/serum/lesser-serum.json") );
    item_store.push( _load_old_item("../../assets/items/spells/serum/minor-serum.json") );
    item_store.push( _load_old_item("../../assets/items/spells/serum/serum.json") );
    item_store.push( _load_old_item("../../assets/items/spells/serum/major-serum.json") );
    item_store.push( _load_old_item("../../assets/items/spells/serum/greater-serum.json") );
    
    item_store.push( _load_old_item("../../assets/items/spells/stun/lesser-stun.json") );
    item_store.push( _load_old_item("../../assets/items/spells/stun/minor-stun.json") );
    item_store.push( _load_old_item("../../assets/items/spells/stun/stun.json") );
    item_store.push( _load_old_item("../../assets/items/spells/stun/major-stun.json") );
    item_store.push( _load_old_item("../../assets/items/spells/stun/greater-stun.json") );

    item_store.push( _load_old_item("../../assets/items/spells/pervade/lesser-pervade.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pervade/minor-pervade.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pervade/pervade.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pervade/major-pervade.json") );
    item_store.push( _load_old_item("../../assets/items/spells/pervade/greater-pervade.json") );

    item_store.push( _load_old_item("../../assets/items/spells/venom/lesser-venom.json") );
    item_store.push( _load_old_item("../../assets/items/spells/venom/minor-venom.json") );
    item_store.push( _load_old_item("../../assets/items/spells/venom/venom.json") );
    item_store.push( _load_old_item("../../assets/items/spells/venom/major-venom.json") );
    item_store.push( _load_old_item("../../assets/items/spells/venom/greater-venom.json") );

    // abilties
    item_store.push( _load_old_item("../../assets/items/abilities/bleed/lesser-bleed.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/bleed/minor-bleed.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/bleed/bleed.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/bleed/major-bleed.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/bleed/greater-bleed.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/crush/lesser-crush.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/crush/minor-crush.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/crush/crush.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/crush/major-crush.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/crush/greater-crush.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/exhaust/lesser-exhaust.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/exhaust/minor-exhaust.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/exhaust/exhaust.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/exhaust/major-exhaust.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/exhaust/greater-exhaust.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/flurry/lesser-flurry.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/flurry/minor-flurry.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/flurry/flurry.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/flurry/major-flurry.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/flurry/greater-flurry.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/fury/lesser-fury.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/fury/minor-fury.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/fury/fury.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/fury/major-fury.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/fury/greater-fury.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/heavy-blow/heavy-blow.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/heavy-blow/major-heavy-blow.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/heavy-blow/greater-heavy-blow.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/interrupt/lesser-interrupt.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/interrupt/minor-interrupt.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/interrupt/interrupt.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/interrupt/major-interrupt.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/interrupt/greater-interrupt.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/mana-drain/mana-drain.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/mana-drain/major-mana-drain.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/mana-drain/greater-mana-drain.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/protect/lesser-protect.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/protect/minor-protect.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/protect/protect.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/protect/major-protect.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/protect/greater-protect.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/provoke/lesser-provoke.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/provoke/minor-provoke.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/provoke/provoke.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/provoke/major-provoke.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/provoke/greater-provoke.json") );

    item_store.push( _load_old_item("../../assets/items/abilities/slash/lesser-slash.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/slash/minor-slash.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/slash/slash.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/slash/major-slash.json") );
    item_store.push( _load_old_item("../../assets/items/abilities/slash/greater-slash.json") );

    // swords
    item_store.push( _load_old_item("../../assets/items/attire/weapons/swords/wooden-sword.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/swords/bronze-sword.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/swords/iron-sword.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/swords/gold-sword.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/swords/dragonscale-sword.json") );
    
    // staffs
    item_store.push( _load_old_item("../../assets/items/attire/weapons/staffs/wooden-staff.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/staffs/bronze-staff.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/staffs/iron-staff.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/staffs/gold-staff.json") );
    item_store.push( _load_old_item("../../assets/items/attire/weapons/staffs/dragonscale-staff.json") );
    
    // shields
    item_store.push( _load_old_item("../../assets/items/attire/offhand/shields/wooden-shield.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/shields/bronze-shield.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/shields/iron-shield.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/shields/gold-shield.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/shields/dragonscale-shield.json") );
    
    // totems
    item_store.push( _load_old_item("../../assets/items/attire/offhand/totems/wooden-totem.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/totems/bronze-totem.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/totems/iron-totem.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/totems/gold-totem.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/totems/dragonscale-totem.json") );
    
    // axes
    item_store.push( _load_old_item("../../assets/items/attire/offhand/axes/wooden-axe.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/axes/bronze-axe.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/axes/iron-axe.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/axes/gold-axe.json") );
    item_store.push( _load_old_item("../../assets/items/attire/offhand/axes/dragonscale-axe.json") );

    // warrior armour
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/plate/plate-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-tunic.json") );
    
    // caster armour
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/feather/feather-tunic.json") );
    
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-belt.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-gloves.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-helmet.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-leggings.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-necklace.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-ring.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-boots.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-trinket.json") );
    item_store.push( _load_old_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-tunic.json") );
    

    // enemies
    item_store.push( _load_old_item("../../assets/items/summons/001.json") );
    item_store.push( _load_old_item("../../assets/items/summons/002.json") );
    item_store.push( _load_old_item("../../assets/items/summons/003.json") );
    item_store.push( _load_old_item("../../assets/items/summons/004.json") );
    item_store.push( _load_old_item("../../assets/items/summons/005.json") );
    item_store.push( _load_old_item("../../assets/items/summons/006.json") );
    item_store.push( _load_old_item("../../assets/items/summons/007.json") );
    item_store.push( _load_old_item("../../assets/items/summons/008.json") );

    // potions
    item_store.push( _load_old_item("../../assets/items/potions/damage/lesser-damage.json") );
    item_store.push( _load_old_item("../../assets/items/potions/damage/minor-damage.json") );
    item_store.push( _load_old_item("../../assets/items/potions/damage/damage.json") );
    item_store.push( _load_old_item("../../assets/items/potions/damage/major-damage.json") );
    item_store.push( _load_old_item("../../assets/items/potions/damage/greater-damage.json") );
    
    item_store.push( _load_old_item("../../assets/items/potions/defence/lesser-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/defence/minor-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/defence/defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/defence/major-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/defence/greater-defence.json") );
    
    item_store.push( _load_old_item("../../assets/items/potions/health/lesser-health.json") );
    item_store.push( _load_old_item("../../assets/items/potions/health/minor-health.json") );
    item_store.push( _load_old_item("../../assets/items/potions/health/health.json") );
    item_store.push( _load_old_item("../../assets/items/potions/health/major-health.json") );
    item_store.push( _load_old_item("../../assets/items/potions/health/greater-health.json") );
    
    item_store.push( _load_old_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/magic-defence/minor-magic-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/magic-defence/magic-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/magic-defence/major-magic-defence.json") );
    item_store.push( _load_old_item("../../assets/items/potions/magic-defence/greater-magic-defence.json") );
    
    item_store.push( _load_old_item("../../assets/items/potions/mana/lesser-mana.json") );
    item_store.push( _load_old_item("../../assets/items/potions/mana/minor-mana.json") );
    item_store.push( _load_old_item("../../assets/items/potions/mana/mana.json") );
    item_store.push( _load_old_item("../../assets/items/potions/mana/major-mana.json") );
    item_store.push( _load_old_item("../../assets/items/potions/mana/greater-mana.json") );
    
    item_store.push( _load_old_item("../../assets/items/potions/stamina/lesser-stamina.json") );
    item_store.push( _load_old_item("../../assets/items/potions/stamina/minor-stamina.json") );
    item_store.push( _load_old_item("../../assets/items/potions/stamina/stamina.json") );
    item_store.push( _load_old_item("../../assets/items/potions/stamina/major-stamina.json") );
    item_store.push( _load_old_item("../../assets/items/potions/stamina/greater-stamina.json") );

    item_store.push( _load_old_item("../../assets/items/empty.json") );

    item_store
}

pub fn _get_slot_item_type(item: OldItem) -> (ItemType, SlotType) {

    match item.name.as_str() {
    
        // spells
        "Lesser Anger" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Anger" => (ItemType::Scroll, SlotType::Unequippable),
        "Anger" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Anger" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Anger" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Calm" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Calm" => (ItemType::Scroll, SlotType::Unequippable),
        "Calm" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Calm" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Calm" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Clarify" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Clarify" => (ItemType::Scroll, SlotType::Unequippable),
        "Clarify" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Clarify" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Clarify" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Confuse" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Confuse" => (ItemType::Scroll, SlotType::Unequippable),
        "Confuse" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Confuse" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Confuse" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Cure" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Cure" => (ItemType::Scroll, SlotType::Unequippable),
        "Cure" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Cure" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Cure" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Dampen" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Dampen" => (ItemType::Scroll, SlotType::Unequippable),
        "Dampen" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Dampen" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Dampen" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Dry" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Dry" => (ItemType::Scroll, SlotType::Unequippable),
        "Dry" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Dry" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Dry" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Fire Touch" => (ItemType::Scroll, SlotType::Unequippable),
        "Fire Dart" => (ItemType::Scroll, SlotType::Unequippable),
        "Fire Channel" => (ItemType::Scroll, SlotType::Unequippable),
        "Fireball" => (ItemType::Scroll, SlotType::Unequippable),
        "Meteor" => (ItemType::Scroll, SlotType::Unequippable),
        "Explosion" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Focus" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Focus" => (ItemType::Scroll, SlotType::Unequippable),
        "Focus" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Focus" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Focus" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Forget" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Forget" => (ItemType::Scroll, SlotType::Unequippable),
        "Forget" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Forget" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Forget" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Hate" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Hate" => (ItemType::Scroll, SlotType::Unequippable),
        "Hate" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Hate" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Hate" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Heal" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Heal" => (ItemType::Scroll, SlotType::Unequippable),
        "Heal" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Heal" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Heal" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Kindness" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Kindness" => (ItemType::Scroll, SlotType::Unequippable),
        "Kindness" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Kindness" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Kindness" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Mesmerise" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Mesmerise" => (ItemType::Scroll, SlotType::Unequippable),
        "Mesmerise" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Mesmerise" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Mesmerise" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Mobility" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Mobility" => (ItemType::Scroll, SlotType::Unequippable),
        "Mobility" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Mobility" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Mobility" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Pacify" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Pacify" => (ItemType::Scroll, SlotType::Unequippable),
        "Pacify" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Pacify" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Pacify" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Poison" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Poison" => (ItemType::Scroll, SlotType::Unequippable),
        "Poison" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Poison" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Poison" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Recover" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Recover" => (ItemType::Scroll, SlotType::Unequippable),
        "Recover" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Recover" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Recover" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Reflection" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Reflection" => (ItemType::Scroll, SlotType::Unequippable),
        "Reflection" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Reflection" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Reflection" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Remember" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Remember" => (ItemType::Scroll, SlotType::Unequippable),
        "Remember" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Remember" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Remember" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Resurrect" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Resurrect" => (ItemType::Scroll, SlotType::Unequippable),
        "Resurrect" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Resurrect" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Resurrect" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Root" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Root" => (ItemType::Scroll, SlotType::Unequippable),
        "Root" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Root" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Root" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Serum" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Serum" => (ItemType::Scroll, SlotType::Unequippable),
        "Serum" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Serum" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Serum" => (ItemType::Scroll, SlotType::Unequippable),
        
        "Lesser Stun" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Stun" => (ItemType::Scroll, SlotType::Unequippable),
        "Stun" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Stun" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Stun" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Pervade" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Pervade" => (ItemType::Scroll, SlotType::Unequippable),
        "Pervade" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Pervade" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Pervade" => (ItemType::Scroll, SlotType::Unequippable),

        "Lesser Venom" => (ItemType::Scroll, SlotType::Unequippable),
        "Minor Venom" => (ItemType::Scroll, SlotType::Unequippable),
        "Venom" => (ItemType::Scroll, SlotType::Unequippable),
        "Major Venom" => (ItemType::Scroll, SlotType::Unequippable),
        "Greater Venom" => (ItemType::Scroll, SlotType::Unequippable),

        // abilties
        "Lesser Bleed" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Bleed" => (ItemType::Rune, SlotType::Unequippable),
        "Bleed" => (ItemType::Rune, SlotType::Unequippable),
        "Major Bleed" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Bleed" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Crush" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Crush" => (ItemType::Rune, SlotType::Unequippable),
        "Crush" => (ItemType::Rune, SlotType::Unequippable),
        "Major Crush" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Crush" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Exhaust" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Exhaust" => (ItemType::Rune, SlotType::Unequippable),
        "Exhaust" => (ItemType::Rune, SlotType::Unequippable),
        "Major Exhaust" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Exhaust" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Flurry" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Flurry" => (ItemType::Rune, SlotType::Unequippable),
        "Flurry" => (ItemType::Rune, SlotType::Unequippable),
        "Major Flurry" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Flurry" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Fury" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Fury" => (ItemType::Rune, SlotType::Unequippable),
        "Fury" => (ItemType::Rune, SlotType::Unequippable),
        "Major Fury" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Fury" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Heavy Blow" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Heavy Blow" => (ItemType::Rune, SlotType::Unequippable),
        "Heavy Blow" => (ItemType::Rune, SlotType::Unequippable),
        "Major Heavy Blow" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Heavy Blow" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Interrupt" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Interrupt" => (ItemType::Rune, SlotType::Unequippable),
        "Interrupt" => (ItemType::Rune, SlotType::Unequippable),
        "Major Interrupt" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Interrupt" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Mana Drain" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Mana Drain" => (ItemType::Rune, SlotType::Unequippable),
        "Mana Drain" => (ItemType::Rune, SlotType::Unequippable),
        "Major Mana Drain" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Mana Drain" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Protect" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Protect" => (ItemType::Rune, SlotType::Unequippable),
        "Protect" => (ItemType::Rune, SlotType::Unequippable),
        "Major Protect" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Protect" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Provoke" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Provoke" => (ItemType::Rune, SlotType::Unequippable),
        "Provoke" => (ItemType::Rune, SlotType::Unequippable),
        "Major Provoke" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Provoke" => (ItemType::Rune, SlotType::Unequippable),

        "Lesser Slash" => (ItemType::Rune, SlotType::Unequippable),
        "Minor Slash" => (ItemType::Rune, SlotType::Unequippable),
        "Slash" => (ItemType::Rune, SlotType::Unequippable),
        "Major Slash" => (ItemType::Rune, SlotType::Unequippable),
        "Greater Slash" => (ItemType::Rune, SlotType::Unequippable),

        // swords
        "Wooden Sword" => (ItemType::Weapon, SlotType::RightHand),
        "Bronze Sword" => (ItemType::Weapon, SlotType::RightHand),
        "Iron Sword" => (ItemType::Weapon, SlotType::RightHand),
        "Gold Sword" => (ItemType::Weapon, SlotType::RightHand),
        "Dragonscale Sword" => (ItemType::Weapon, SlotType::RightHand),
        
        // staffs
        "Wooden Staff" => (ItemType::Weapon, SlotType::RightHand),
        "Bronze Staff" => (ItemType::Weapon, SlotType::RightHand),
        "Iron Staff" => (ItemType::Weapon, SlotType::RightHand),
        "Gold Staff" => (ItemType::Weapon, SlotType::RightHand),
        "Dragonscale Staff" => (ItemType::Weapon, SlotType::RightHand),
        
        // shields
        "Wooden Shield" => (ItemType::Offhand, SlotType::LeftHand),
        "Bronze Shield" => (ItemType::Offhand, SlotType::LeftHand),
        "Iron Shield" => (ItemType::Offhand, SlotType::LeftHand),
        "Gold Shield" => (ItemType::Offhand, SlotType::LeftHand),
        "Dragonscale Shield" => (ItemType::Offhand, SlotType::LeftHand),
        
        // totems
        "Wooden Totem" => (ItemType::Offhand, SlotType::LeftHand),
        "Bronze Totem" => (ItemType::Offhand, SlotType::LeftHand),
        "Iron Totem" => (ItemType::Offhand, SlotType::LeftHand),
        "Gold Totem" => (ItemType::Offhand, SlotType::LeftHand),
        "Dragonscale Totem" => (ItemType::Offhand, SlotType::LeftHand),
        
        // axes
        "Wooden Axe" => (ItemType::Offhand, SlotType::LeftHand),
        "Bronze Axe" => (ItemType::Offhand, SlotType::LeftHand),
        "Iron Axe" => (ItemType::Offhand, SlotType::LeftHand),
        "Gold Axe" => (ItemType::Offhand, SlotType::LeftHand),
        "Dragonscale Axe" => (ItemType::Offhand, SlotType::LeftHand),

        // warrior armour
        "Ripped Belt" => (ItemType::Armour, SlotType::Belt),
        "Ripped Gloves" => (ItemType::Armour, SlotType::Hands),
        "Ripped Helmet" => (ItemType::Armour, SlotType::Head),
        "Ripped Leggings" => (ItemType::Armour, SlotType::Legs),
        "Ripped Necklace" => (ItemType::Armour, SlotType::Neck),
        "Ripped Ring" => (ItemType::Armour, SlotType::Finger),
        "Ripped Boots" => (ItemType::Armour, SlotType::Feet),
        "Ripped Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Ripped Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Leather Belt" => (ItemType::Armour, SlotType::Belt),
        "Leather Gloves" => (ItemType::Armour, SlotType::Hands),
        "Leather Helmet" => (ItemType::Armour, SlotType::Head),
        "Leather Leggings" => (ItemType::Armour, SlotType::Legs),
        "Leather Necklace" => (ItemType::Armour, SlotType::Neck),
        "Leather Ring" => (ItemType::Armour, SlotType::Finger),
        "Leather Boots" => (ItemType::Armour, SlotType::Feet),
        "Leather Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Leather Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Chainmail Belt" => (ItemType::Armour, SlotType::Belt),
        "Chainmail Gloves" => (ItemType::Armour, SlotType::Hands),
        "Chainmail Helmet" => (ItemType::Armour, SlotType::Head),
        "Chainmail Leggings" => (ItemType::Armour, SlotType::Legs),
        "Chainmail Necklace" => (ItemType::Armour, SlotType::Neck),
        "Chainmail Ring" => (ItemType::Armour, SlotType::Finger),
        "Chainmail Boots" => (ItemType::Armour, SlotType::Feet),
        "Chainmail Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Chainmail Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Plate Belt" => (ItemType::Armour, SlotType::Belt),
        "Plate Gloves" => (ItemType::Armour, SlotType::Hands),
        "Plate Helmet" => (ItemType::Armour, SlotType::Head),
        "Plate Leggings" => (ItemType::Armour, SlotType::Legs),
        "Plate Necklace" => (ItemType::Armour, SlotType::Neck),
        "Plate Ring" => (ItemType::Armour, SlotType::Finger),
        "Plate Boots" => (ItemType::Armour, SlotType::Feet),
        "Plate Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Plate Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Dragonscale Belt" => (ItemType::Armour, SlotType::Belt),
        "Dragonscale Gloves" => (ItemType::Armour, SlotType::Hands),
        "Dragonscale Helmet" => (ItemType::Armour, SlotType::Head),
        "Dragonscale Leggings" => (ItemType::Armour, SlotType::Legs),
        "Dragonscale Necklace" => (ItemType::Armour, SlotType::Neck),
        "Dragonscale Ring" => (ItemType::Armour, SlotType::Finger),
        "Dragonscale Boots" => (ItemType::Armour, SlotType::Feet),
        "Dragonscale Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Dragonscale Tunic" => (ItemType::Armour, SlotType::Chest),
        
        // caster armour
        "Cloth Belt" => (ItemType::Armour, SlotType::Belt),
        "Cloth Gloves" => (ItemType::Armour, SlotType::Hands),
        "Cloth Helmet" => (ItemType::Armour, SlotType::Head),
        "Cloth Leggings" => (ItemType::Armour, SlotType::Legs),
        "Cloth Necklace" => (ItemType::Armour, SlotType::Neck),
        "Cloth Ring" => (ItemType::Armour, SlotType::Finger),
        "Cloth Boots" => (ItemType::Armour, SlotType::Feet),
        "Cloth Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Cloth Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Satin Belt" => (ItemType::Armour, SlotType::Belt),
        "Satin Gloves" => (ItemType::Armour, SlotType::Hands),
        "Satin Helmet" => (ItemType::Armour, SlotType::Head),
        "Satin Leggings" => (ItemType::Armour, SlotType::Legs),
        "Satin Necklace" => (ItemType::Armour, SlotType::Neck),
        "Satin Ring" => (ItemType::Armour, SlotType::Finger),
        "Satin Boots" => (ItemType::Armour, SlotType::Feet),
        "Satin Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Satin Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Silk Belt" => (ItemType::Armour, SlotType::Belt),
        "Silk Gloves" => (ItemType::Armour, SlotType::Hands),
        "Silk Helmet" => (ItemType::Armour, SlotType::Head),
        "Silk Leggings" => (ItemType::Armour, SlotType::Legs),
        "Silk Necklace" => (ItemType::Armour, SlotType::Neck),
        "Silk Ring" => (ItemType::Armour, SlotType::Finger),
        "Silk Boots" => (ItemType::Armour, SlotType::Feet),
        "Silk Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Silk Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Feather Belt" => (ItemType::Armour, SlotType::Belt),
        "Feather Gloves" => (ItemType::Armour, SlotType::Hands),
        "Feather Helmet" => (ItemType::Armour, SlotType::Head),
        "Feather Leggings" => (ItemType::Armour, SlotType::Legs),
        "Feather Necklace" => (ItemType::Armour, SlotType::Neck),
        "Feather Ring" => (ItemType::Armour, SlotType::Finger),
        "Feather Boots" => (ItemType::Armour, SlotType::Feet),
        "Feather Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Feather Tunic" => (ItemType::Armour, SlotType::Chest),
        
        "Dragonskin Belt" => (ItemType::Armour, SlotType::Belt),
        "Dragonskin Gloves" => (ItemType::Armour, SlotType::Hands),
        "Dragonskin Helmet" => (ItemType::Armour, SlotType::Head),
        "Dragonskin Leggings" => (ItemType::Armour, SlotType::Legs),
        "Dragonskin Necklace" => (ItemType::Armour, SlotType::Neck),
        "Dragonskin Ring" => (ItemType::Armour, SlotType::Finger),
        "Dragonskin Boots" => (ItemType::Armour, SlotType::Feet),
        "Dragonskin Trinket" => (ItemType::Armour, SlotType::Accessory),
        "Dragonskin Tunic" => (ItemType::Armour, SlotType::Chest),
        

        // enemies
        "001 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "002 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "003 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "004 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "005 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "006 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "007 Tablet" => (ItemType::Tablet, SlotType::Unequippable),
        "008 Tablet" => (ItemType::Tablet, SlotType::Unequippable),

        // potions
        "Lesser Damage" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Damage" => (ItemType::Potion, SlotType::Unequippable),
        "Damage" => (ItemType::Potion, SlotType::Unequippable),
        "Major Damage" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Damage" => (ItemType::Potion, SlotType::Unequippable),
        
        "Lesser Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Major Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Defence" => (ItemType::Potion, SlotType::Unequippable),
        
        "Lesser Health" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Health" => (ItemType::Potion, SlotType::Unequippable),
        "Health" => (ItemType::Potion, SlotType::Unequippable),
        "Major Health" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Health" => (ItemType::Potion, SlotType::Unequippable),
        
        "Lesser Magic Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Magic Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Magic Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Major Magic Defence" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Magic Defence" => (ItemType::Potion, SlotType::Unequippable),
        
        "Lesser Mana" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Mana" => (ItemType::Potion, SlotType::Unequippable),
        "Mana" => (ItemType::Potion, SlotType::Unequippable),
        "Major Mana" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Mana" => (ItemType::Potion, SlotType::Unequippable),
        
        "Lesser Stamina" => (ItemType::Potion, SlotType::Unequippable),
        "Minor Stamina" => (ItemType::Potion, SlotType::Unequippable),
        "Stamina" => (ItemType::Potion, SlotType::Unequippable),
        "Major Stamina" => (ItemType::Potion, SlotType::Unequippable),
        "Greater Stamina" => (ItemType::Potion, SlotType::Unequippable),

        "Empty" => (ItemType::Unspecified, SlotType::Unequippable),

        _ => (ItemType::Unspecified, SlotType::Unequippable),
    }
}

pub fn _get_file_path(item: OldItem) -> String {
    println!("ITEM NAME: {}", item.name);
    match item.name.as_str() {

        // spells
        "Lesser Anger" => "../../assets/items/spells/anger/lesser-anger.json".to_string(),
        "Minor Anger" => "../../assets/items/spells/anger/minor-anger.json".to_string(),
        "Anger" => "../../assets/items/spells/anger/anger.json".to_string(),
        "Major Anger" => "../../assets/items/spells/anger/major-anger.json".to_string(),
        "Greater Anger" => "../../assets/items/spells/anger/greater-anger.json".to_string(),
        
        "Lesser Calm" => "../../assets/items/spells/calm/lesser-calm.json".to_string(),
        "Minor Calm" => "../../assets/items/spells/calm/minor-calm.json".to_string(),
        "Calm" => "../../assets/items/spells/calm/calm.json".to_string(),
        "Major Calm" => "../../assets/items/spells/calm/major-calm.json".to_string(),
        "Greater Calm" => "../../assets/items/spells/calm/greater-calm.json".to_string(),
        
        "Lesser Clarify" => "../../assets/items/spells/clarify/lesser-clarify.json".to_string(),
        "Minor Clarify" => "../../assets/items/spells/clarify/minor-clarify.json".to_string(),
        "Clarify" => "../../assets/items/spells/clarify/clarify.json".to_string(),
        "Major Clarify" => "../../assets/items/spells/clarify/major-clarify.json".to_string(),
        "Greater Clarify" => "../../assets/items/spells/clarify/greater-clarify.json".to_string(),

        "Lesser Confuse" => "../../assets/items/spells/confuse/lesser-confuse.json".to_string(),
        "Minor Confuse" => "../../assets/items/spells/confuse/minor-confuse.json".to_string(),
        "Confuse" => "../../assets/items/spells/confuse/confuse.json".to_string(),
        "Major Confuse" => "../../assets/items/spells/confuse/major-confuse.json".to_string(),
        "Greater Confuse" => "../../assets/items/spells/confuse/greater-confuse.json".to_string(),
        
        "Lesser Cure" => "../../assets/items/spells/cure/lesser-cure.json".to_string(),
        "Minor Cure" => "../../assets/items/spells/cure/minor-cure.json".to_string(),
        "Cure" => "../../assets/items/spells/cure/cure.json".to_string(),
        "Major Cure" => "../../assets/items/spells/cure/major-cure.json".to_string(),
        "Greater Cure" => "../../assets/items/spells/cure/greater-cure.json".to_string(),
        
        "Lesser Dampen" => "../../assets/items/spells/dampen/lesser-dampen.json".to_string(),
        "Minor Dampen" => "../../assets/items/spells/dampen/minor-dampen.json".to_string(),
        "Dampen" => "../../assets/items/spells/dampen/dampen.json".to_string(),
        "Major Dampen" => "../../assets/items/spells/dampen/major-dampen.json".to_string(),
        "Greater Dampen" => "../../assets/items/spells/dampen/greater-dampen.json".to_string(),

        "Lesser Dry" => "../../assets/items/spells/dry/lesser-dry.json".to_string(),
        "Minor Dry" => "../../assets/items/spells/dry/minor-dry.json".to_string(),
        "Dry" => "../../assets/items/spells/dry/dry.json".to_string(),
        "Major Dry" => "../../assets/items/spells/dry/major-dry.json".to_string(),
        "Greater Dry" => "../../assets/items/spells/dry/greater-dry.json".to_string(),
        
        "Fire Touch" => "../../assets/items/spells/fire/fire-touch.json".to_string(),
        "Fire Dart" => "../../assets/items/spells/fire/fire-dart.json".to_string(),
        "Fire Channel" => "../../assets/items/spells/fire/fire-channel.json".to_string(),
        "Fireball" => "../../assets/items/spells/fire/fireball.json".to_string(),
        "Meteor" => "../../assets/items/spells/fire/meteor.json".to_string(),
        "Explosion" => "../../assets/items/spells/fire/explosion.json".to_string(),

        "Lesser Focus" => "../../assets/items/spells/focus/lesser-focus.json".to_string(),
        "Minor Focus" => "../../assets/items/spells/focus/minor-focus.json".to_string(),
        "Focus" => "../../assets/items/spells/focus/focus.json".to_string(),
        "Major Focus" => "../../assets/items/spells/focus/major-focus.json".to_string(),
        "Greater Focus" => "../../assets/items/spells/forget/greater-forget.json".to_string(),
        
        "Lesser Forget" => "../../assets/items/spells/forget/lesser-forget.json".to_string(),
        "Minor Forget" => "../../assets/items/spells/forget/minor-forget.json".to_string(),
        "Forget" => "../../assets/items/spells/forget/forget.json".to_string(),
        "Major Forget" => "../../assets/items/spells/forget/major-forget.json".to_string(),
        "Greater Forget" => "../../assets/items/spells/forget/greater-forget.json".to_string(),
        
        "Lesser Hate" => "../../assets/items/spells/hate/lesser-hate.json".to_string(),
        "Minor Hate" => "../../assets/items/spells/hate/minor-hate.json".to_string(),
        "Hate" => "../../assets/items/spells/hate/hate.json".to_string(),
        "Major Hate" => "../../assets/items/spells/hate/major-hate.json".to_string(),
        "Greater Hate" => "../../assets/items/spells/hate/greater-hate.json".to_string(),

        "Lesser Heal" => "../../assets/items/spells/heal/lesser-heal.json".to_string(),
        "Minor Heal" => "../../assets/items/spells/heal/minor-heal.json".to_string(),
        "Heal" => "../../assets/items/spells/heal/heal.json".to_string(),
        "Major Heal" => "../../assets/items/spells/heal/major-heal.json".to_string(),
        "Greater Heal" => "../../assets/items/spells/heal/greater-heal.json".to_string(),

        "Lesser Kindness" => "../../assets/items/spells/kindness/lesser-kindness.json".to_string(),
        "Minor Kindness" => "../../assets/items/spells/kindness/minor-kindness.json".to_string(),
        "Kindness" => "../../assets/items/spells/kindness/kindness.json".to_string(),
        "Major Kindness" => "../../assets/items/spells/kindness/major-kindness.json".to_string(),
        "Greater Kindness" => "../../assets/items/spells/kindness/greater-kindness.json".to_string(),
        
        "Lesser Mesmerise" => "../../assets/items/spells/mesmerise/lesser-mesmerise.json".to_string(),
        "Minor Mesmerise" => "../../assets/items/spells/mesmerise/minor-mesmerise.json".to_string(),
        "Mesmerise" => "../../assets/items/spells/mesmerise/mesmerise.json".to_string(),
        "Major Mesmerise" => "../../assets/items/spells/mesmerise/major-mesmerise.json".to_string(),
        "Greater Mesmerise" => "../../assets/items/spells/mesmerise/greater-mesmerise.json".to_string(),

        "Lesser Mobility" => "../../assets/items/spells/mobility/lesser-mobility.json".to_string(),
        "Minor Mobility" => "../../assets/items/spells/mobility/minor-mobility.json".to_string(),
        "Mobility" => "../../assets/items/spells/mobility/mobility.json".to_string(),
        "Major Mobility" => "../../assets/items/spells/mobility/major-mobility.json".to_string(),
        "Greater Mobility" => "../../assets/items/spells/mobility/greater-mobility.json".to_string(),
        
        "Lesser Pacify" => "../../assets/items/spells/pacify/lesser-pacify.json".to_string(),
        "Minor Pacify" => "../../assets/items/spells/pacify/minor-pacify.json".to_string(),
        "Pacify" => "../../assets/items/spells/pacify/pacify.json".to_string(),
        "Major Pacify" => "../../assets/items/spells/pacify/major-pacify.json".to_string(),
        "Greater Pacify" => "../../assets/items/spells/pacify/greater-pacify.json".to_string(),
        
        "Lesser Poison" => "../../assets/items/spells/poison/lesser-poison.json".to_string(),
        "Minor Poison" => "../../assets/items/spells/poison/minor-poison.json".to_string(),
        "Poison" => "../../assets/items/spells/poison/poison.json".to_string(),
        "Major Poison" => "../../assets/items/spells/poison/major-poison.json".to_string(),
        "Greater Poison" => "../../assets/items/spells/poison/greater-poison.json".to_string(),
        
        "Lesser Recover" => "../../assets/items/spells/recover/lesser-recover.json".to_string(),
        "Minor Recover" => "../../assets/items/spells/recover/minor-recover.json".to_string(),
        "Recover" => "../../assets/items/spells/recover/recover.json".to_string(),
        "Major Recover" => "../../assets/items/spells/recover/major-recover.json".to_string(),
        "Greater Recover" => "../../assets/items/spells/recover/greater-recover.json".to_string(),
        
        "Lesser Reflection" => "../../assets/items/spells/reflection/lesser-reflection.json".to_string(),
        "Minor Reflection" => "../../assets/items/spells/reflection/minor-reflection.json".to_string(),
        "Reflection" => "../../assets/items/spells/reflection/reflection.json".to_string(),
        "Major Reflection" => "../../assets/items/spells/reflection/major-reflection.json".to_string(),
        "Greater Reflection" => "../../assets/items/spells/reflection/greater-reflection.json".to_string(),
        
        "Lesser Remember" => "../../assets/items/spells/remember/lesser-remember.json".to_string(),
        "Minor Remember" => "../../assets/items/spells/remember/minor-remember.json".to_string(),
        "Remember" => "../../assets/items/spells/remember/remember.json".to_string(),
        "Major Remember" => "../../assets/items/spells/remember/major-remember.json".to_string(),
        "Greater Remember" => "../../assets/items/spells/remember/greater-remember.json".to_string(),

        "Lesser Resurrect" => "../../assets/items/spells/resurrect/lesser-resurrect.json".to_string(),
        "Minor Resurrect" => "../../assets/items/spells/resurrect/minor-resurrect.json".to_string(),
        "Resurrect" => "../../assets/items/spells/resurrect/resurrect.json".to_string(),
        "Major Resurrect" => "../../assets/items/spells/resurrect/major-resurrect.json".to_string(),
        "Greater Resurrect" => "../../assets/items/spells/resurrect/greater-resurrect.json".to_string(),
        
        "Lesser Root" => "../../assets/items/spells/root/lesser-root.json".to_string(),
        "Minor Root" => "../../assets/items/spells/root/minor-root.json".to_string(),
        "Root" => "../../assets/items/spells/root/root.json".to_string(),
        "Major Root" => "../../assets/items/spells/root/major-root.json".to_string(),
        "Greater Root" => "../../assets/items/spells/root/greater-root.json".to_string(),
        
        "Lesser Serum" => "../../assets/items/spells/serum/lesser-serum.json".to_string(),
        "Minor Serum" => "../../assets/items/spells/serum/minor-serum.json".to_string(),
        "Serum" => "../../assets/items/spells/serum/serum.json".to_string(),
        "Major Serum" => "../../assets/items/spells/serum/major-serum.json".to_string(),
        "Greater Serum" => "../../assets/items/spells/serum/greater-serum.json".to_string(),
        
        "Lesser Stun" => "../../assets/items/spells/stun/lesser-stun.json".to_string(),
        "Minor Stun" => "../../assets/items/spells/stun/minor-stun.json".to_string(),
        "Stun" => "../../assets/items/spells/stun/stun.json".to_string(),
        "Major Stun" => "../../assets/items/spells/stun/major-stun.json".to_string(),
        "Greater Stun" => "../../assets/items/spells/stun/greater-stun.json".to_string(),

        "Lesser Pervade" => "../../assets/items/spells/pervade/lesser-pervade.json".to_string(),
        "Minor Pervade" => "../../assets/items/spells/pervade/minor-pervade.json".to_string(),
        "Pervade" => "../../assets/items/spells/pervade/pervade.json".to_string(),
        "Major Pervade" => "../../assets/items/spells/pervade/major-pervade.json".to_string(),
        "Greater Pervade" => "../../assets/items/spells/pervade/greater-pervade.json".to_string(),

        "Lesser Venom" => "../../assets/items/spells/venom/lesser-venom.json".to_string(),
        "Minor Venom" => "../../assets/items/spells/venom/minor-venom.json".to_string(),
        "Venom" => "../../assets/items/spells/venom/venom.json".to_string(),
        "Major Venom" => "../../assets/items/spells/venom/major-venom.json".to_string(),
        "Greater Venom" => "../../assets/items/spells/venom/greater-venom.json".to_string(),

        // abilties
        "Lesser Bleed" => "../../assets/items/abilities/bleed/lesser-bleed.json".to_string(),
        "Minor Bleed" => "../../assets/items/abilities/bleed/minor-bleed.json".to_string(),
        "Bleed" => "../../assets/items/abilities/bleed/bleed.json".to_string(),
        "Major Bleed" => "../../assets/items/abilities/bleed/major-bleed.json".to_string(),
        "Greater Bleed" => "../../assets/items/abilities/bleed/greater-bleed.json".to_string(),

        "Lesser Crush" => "../../assets/items/abilities/crush/lesser-crush.json".to_string(),
        "Minor Crush" => "../../assets/items/abilities/crush/minor-crush.json".to_string(),
        "Crush" => "../../assets/items/abilities/crush/crush.json".to_string(),
        "Major Crush" => "../../assets/items/abilities/crush/major-crush.json".to_string(),
        "Greater Crush" => "../../assets/items/abilities/crush/greater-crush.json".to_string(),

        "Lesser Exhaust" => "../../assets/items/abilities/exhaust/lesser-exhaust.json".to_string(),
        "Minor Exhaust" => "../../assets/items/abilities/exhaust/minor-exhaust.json".to_string(),
        "Exhaust" => "../../assets/items/abilities/exhaust/exhaust.json".to_string(),
        "Major Exhaust" => "../../assets/items/abilities/exhaust/major-exhaust.json".to_string(),
        "Greater Exhaust" => "../../assets/items/abilities/exhaust/greater-exhaust.json".to_string(),

        "Lesser Flurry" => "../../assets/items/abilities/flurry/lesser-flurry.json".to_string(),
        "Minor Flurry" => "../../assets/items/abilities/flurry/minor-flurry.json".to_string(),
        "Flurry" => "../../assets/items/abilities/flurry/flurry.json".to_string(),
        "Major Flurry" => "../../assets/items/abilities/flurry/major-flurry.json".to_string(),
        "Greater Flurry" => "../../assets/items/abilities/flurry/greater-flurry.json".to_string(),

        "Lesser Fury" => "../../assets/items/abilities/fury/lesser-fury.json".to_string(),
        "Minor Fury" => "../../assets/items/abilities/fury/minor-fury.json".to_string(),
        "Fury" => "../../assets/items/abilities/fury/fury.json".to_string(),
        "Major Fury" => "../../assets/items/abilities/fury/major-fury.json".to_string(),
        "Greater Fury" => "../../assets/items/abilities/fury/greater-fury.json".to_string(),

        "Lesser Heavy Blow" =>  "../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json".to_string(),
        "Minor Heavy Blow" =>  "../../assets/items/abilities/heavy-blow/minor-heavy-blow.json".to_string(),
        "Heavy Blow" => "../../assets/items/abilities/heavy-blow/heavy-blow.json".to_string(),
        "Major Heavy Blow" =>  "../../assets/items/abilities/heavy-blow/major-heavy-blow.json".to_string(),
        "Greater Heavy Blow" =>  "../../assets/items/abilities/heavy-blow/greater-heavy-blow.json".to_string(),

        "Lesser Interrupt" => "../../assets/items/abilities/interrupt/lesser-interrupt.json".to_string(),
        "Minor Interrupt" => "../../assets/items/abilities/interrupt/minor-interrupt.json".to_string(),
        "Interrupt" => "../../assets/items/abilities/interrupt/interrupt.json".to_string(),
        "Major Interrupt" => "../../assets/items/abilities/interrupt/major-interrupt.json".to_string(),
        "Greater Interrupt" => "../../assets/items/abilities/interrupt/greater-interrupt.json".to_string(),

        "Lesser Mana Drain" =>  "../../assets/items/abilities/mana-drain/lesser-mana-drain.json".to_string(),
        "Minor Mana Drain" =>  "../../assets/items/abilities/mana-drain/minor-mana-drain.json".to_string(),
        "Mana Drain" => "../../assets/items/abilities/mana-drain/mana-drain.json".to_string(),
        "Major Mana Drain" =>  "../../assets/items/abilities/mana-drain/major-mana-drain.json".to_string(),
        "Greater Mana Drain" =>  "../../assets/items/abilities/mana-drain/greater-mana-drain.json".to_string(),

        "Lesser Protect" => "../../assets/items/abilities/protect/lesser-protect.json".to_string(),
        "Minor Protect" => "../../assets/items/abilities/protect/minor-protect.json".to_string(),
        "Protect" => "../../assets/items/abilities/protect/protect.json".to_string(),
        "Major Protect" => "../../assets/items/abilities/protect/major-protect.json".to_string(),
        "Greater Protect" => "../../assets/items/abilities/protect/greater-protect.json".to_string(),

        "Lesser Provoke" => "../../assets/items/abilities/provoke/lesser-provoke.json".to_string(),
        "Minor Provoke" => "../../assets/items/abilities/provoke/minor-provoke.json".to_string(),
        "Provoke" => "../../assets/items/abilities/provoke/provoke.json".to_string(),
        "Major Provoke" => "../../assets/items/abilities/provoke/major-provoke.json".to_string(),
        "Greater Provoke" => "../../assets/items/abilities/provoke/greater-provoke.json".to_string(),

        "Lesser Slash" => "../../assets/items/abilities/slash/lesser-slash.json".to_string(),
        "Minor Slash" => "../../assets/items/abilities/slash/minor-slash.json".to_string(),
        "Slash" => "../../assets/items/abilities/slash/slash.json".to_string(),
        "Major Slash" => "../../assets/items/abilities/slash/major-slash.json".to_string(),
        "Greater Slash" => "../../assets/items/abilities/slash/greater-slash.json".to_string(),

        // swords
        "Wooden Sword" => "../../assets/items/attire/weapons/swords/wooden-sword.json".to_string(),
        "Bronze Sword" => "../../assets/items/attire/weapons/swords/bronze-sword.json".to_string(),
        "Iron Sword" => "../../assets/items/attire/weapons/swords/iron-sword.json".to_string(),
        "Gold Sword" => "../../assets/items/attire/weapons/swords/gold-sword.json".to_string(),
        "Dragonscale Sword" => "../../assets/items/attire/weapons/swords/dragonscale-sword.json".to_string(),
        
        // staffs
        "Wooden Staff" => "../../assets/items/attire/weapons/staffs/wooden-staff.json".to_string(),
        "Bronze Staff" => "../../assets/items/attire/weapons/staffs/bronze-staff.json".to_string(),
        "Iron Staff" => "../../assets/items/attire/weapons/staffs/iron-staff.json".to_string(),
        "Gold Staff" => "../../assets/items/attire/weapons/staffs/gold-staff.json".to_string(),
        "Dragonscale Staff" => "../../assets/items/attire/weapons/staffs/dragonscale-staff.json".to_string(),
        
        // shields
        "Wooden Shield" => "../../assets/items/attire/offhand/shields/wooden-shield.json".to_string(),
        "Bronze Shield" => "../../assets/items/attire/offhand/shields/bronze-shield.json".to_string(),
        "Iron Shield" => "../../assets/items/attire/offhand/shields/iron-shield.json".to_string(),
        "Gold Shield" => "../../assets/items/attire/offhand/shields/gold-shield.json".to_string(),
        "Dragonscale Shield" => "../../assets/items/attire/offhand/shields/dragonscale-shield.json".to_string(),
        
        // totems
        "Wooden Totem" => "../../assets/items/attire/offhand/totems/wooden-totem.json".to_string(),
        "Bronze Totem" => "../../assets/items/attire/offhand/totems/bronze-totem.json".to_string(),
        "Iron Totem" => "../../assets/items/attire/offhand/totems/iron-totem.json".to_string(),
        "Gold Totem" => "../../assets/items/attire/offhand/totems/gold-totem.json".to_string(),
        "Dragonscale Totem" => "../../assets/items/attire/offhand/totems/dragonscale-totem.json".to_string(),
        
        // axes
        "Wooden Axe" => "../../assets/items/attire/offhand/axes/wooden-axe.json".to_string(),
        "Bronze Axe" => "../../assets/items/attire/offhand/axes/bronze-axe.json".to_string(),
        "Iron Axe" => "../../assets/items/attire/offhand/axes/iron-axe.json".to_string(),
        "Gold Axe" => "../../assets/items/attire/offhand/axes/gold-axe.json".to_string(),
        "Dragonscale Axe" => "../../assets/items/attire/offhand/axes/dragonscale-axe.json".to_string(),

        // warrior armour
        "Ripped Belt" => "../../assets/items/attire/armour/warrior/ripped/ripped-belt.json".to_string(),
        "Ripped Gloves" => "../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json".to_string(),
        "Ripped Helmet" => "../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json".to_string(),
        "Ripped Leggings" => "../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json".to_string(),
        "Ripped Necklace" => "../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json".to_string(),
        "Ripped Ring" => "../../assets/items/attire/armour/warrior/ripped/ripped-ring.json".to_string(),
        "Ripped Boots" => "../../assets/items/attire/armour/warrior/ripped/ripped-boots.json".to_string(),
        "Ripped Trinket" => "../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json".to_string(),
        "Ripped Tunic" => "../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json".to_string(),
        
        "Leather Belt" => "../../assets/items/attire/armour/warrior/leather/leather-belt.json".to_string(),
        "Leather Gloves" => "../../assets/items/attire/armour/warrior/leather/leather-gloves.json".to_string(),
        "Leather Helmet" => "../../assets/items/attire/armour/warrior/leather/leather-helmet.json".to_string(),
        "Leather Leggings" => "../../assets/items/attire/armour/warrior/leather/leather-leggings.json".to_string(),
        "Leather Necklace" => "../../assets/items/attire/armour/warrior/leather/leather-necklace.json".to_string(),
        "Leather Ring" => "../../assets/items/attire/armour/warrior/leather/leather-ring.json".to_string(),
        "Leather Boots" => "../../assets/items/attire/armour/warrior/leather/leather-boots.json".to_string(),
        "Leather Trinket" => "../../assets/items/attire/armour/warrior/leather/leather-trinket.json".to_string(),
        "Leather Tunic" => "../../assets/items/attire/armour/warrior/leather/leather-tunic.json".to_string(),
        
        "Chainmail Belt" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json".to_string(),
        "Chainmail Gloves" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json".to_string(),
        "Chainmail Helmet" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json".to_string(),
        "Chainmail Leggings" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json".to_string(),
        "Chainmail Necklace" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json".to_string(),
        "Chainmail Ring" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json".to_string(),
        "Chainmail Boots" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json".to_string(),
        "Chainmail Trinket" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json".to_string(),
        "Chainmail Tunic" => "../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json".to_string(),
        
        "Plate Belt" => "../../assets/items/attire/armour/warrior/plate/plate-belt.json".to_string(),
        "Plate Gloves" => "../../assets/items/attire/armour/warrior/plate/plate-gloves.json".to_string(),
        "Plate Helmet" => "../../assets/items/attire/armour/warrior/plate/plate-helmet.json".to_string(),
        "Plate Leggings" => "../../assets/items/attire/armour/warrior/plate/plate-leggings.json".to_string(),
        "Plate Necklace" => "../../assets/items/attire/armour/warrior/plate/plate-necklace.json".to_string(),
        "Plate Ring" => "../../assets/items/attire/armour/warrior/plate/plate-ring.json".to_string(),
        "Plate Boots" => "../../assets/items/attire/armour/warrior/plate/plate-boots.json".to_string(),
        "Plate Trinket" => "../../assets/items/attire/armour/warrior/plate/plate-trinket.json".to_string(),
        "Plate Tunic" => "../../assets/items/attire/armour/warrior/plate/plate-tunic.json".to_string(),
        
        "Dragonscale Belt" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-belt.json".to_string(),
        "Dragonscale Gloves" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-gloves.json".to_string(),
        "Dragonscale Helmet" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-helmet.json".to_string(),
        "Dragonscale Leggings" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-leggings.json".to_string(),
        "Dragonscale Necklace" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-necklace.json".to_string(),
        "Dragonscale Ring" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-ring.json".to_string(),
        "Dragonscale Boots" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-boots.json".to_string(),
        "Dragonscale Trinket" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-trinket.json".to_string(),
        "Dragonscale Tunic" => "../../assets/items/attire/armour/warrior/dragonscale/dragonscale-tunic.json".to_string(),
        
        // caster armour
        "Cloth Belt" => "../../assets/items/attire/armour/caster/cloth/cloth-belt.json".to_string(),
        "Cloth Gloves" => "../../assets/items/attire/armour/caster/cloth/cloth-gloves.json".to_string(),
        "Cloth Helmet" => "../../assets/items/attire/armour/caster/cloth/cloth-helmet.json".to_string(),
        "Cloth Leggings" => "../../assets/items/attire/armour/caster/cloth/cloth-leggings.json".to_string(),
        "Cloth Necklace" => "../../assets/items/attire/armour/caster/cloth/cloth-necklace.json".to_string(),
        "Cloth Ring" => "../../assets/items/attire/armour/caster/cloth/cloth-ring.json".to_string(),
        "Cloth Boots" => "../../assets/items/attire/armour/caster/cloth/cloth-boots.json".to_string(),
        "Cloth Trinket" => "../../assets/items/attire/armour/caster/cloth/cloth-trinket.json".to_string(),
        "Cloth Tunic" => "../../assets/items/attire/armour/caster/cloth/cloth-tunic.json".to_string(),
        
        "Satin Belt" => "../../assets/items/attire/armour/caster/satin/satin-belt.json".to_string(),
        "Satin Gloves" => "../../assets/items/attire/armour/caster/satin/satin-gloves.json".to_string(),
        "Satin Helmet" => "../../assets/items/attire/armour/caster/satin/satin-helmet.json".to_string(),
        "Satin Leggings" => "../../assets/items/attire/armour/caster/satin/satin-leggings.json".to_string(),
        "Satin Necklace" => "../../assets/items/attire/armour/caster/satin/satin-necklace.json".to_string(),
        "Satin Ring" => "../../assets/items/attire/armour/caster/satin/satin-ring.json".to_string(),
        "Satin Boots" => "../../assets/items/attire/armour/caster/satin/satin-boots.json".to_string(),
        "Satin Trinket" => "../../assets/items/attire/armour/caster/satin/satin-trinket.json".to_string(),
        "Satin Tunic" => "../../assets/items/attire/armour/caster/satin/satin-tunic.json".to_string(),
        
        "Silk Belt" => "../../assets/items/attire/armour/caster/silk/silk-belt.json".to_string(),
        "Silk Gloves" => "../../assets/items/attire/armour/caster/silk/silk-gloves.json".to_string(),
        "Silk Helmet" => "../../assets/items/attire/armour/caster/silk/silk-helmet.json".to_string(),
        "Silk Leggings" => "../../assets/items/attire/armour/caster/silk/silk-leggings.json".to_string(),
        "Silk Necklace" => "../../assets/items/attire/armour/caster/silk/silk-necklace.json".to_string(),
        "Silk Ring" => "../../assets/items/attire/armour/caster/silk/silk-ring.json".to_string(),
        "Silk Boots" => "../../assets/items/attire/armour/caster/silk/silk-boots.json".to_string(),
        "Silk Trinket" => "../../assets/items/attire/armour/caster/silk/silk-trinket.json".to_string(),
        "Silk Tunic" => "../../assets/items/attire/armour/caster/silk/silk-tunic.json".to_string(),
        
        "Feather Belt" => "../../assets/items/attire/armour/caster/feather/feather-belt.json".to_string(),
        "Feather Gloves" => "../../assets/items/attire/armour/caster/feather/feather-gloves.json".to_string(),
        "Feather Helmet" => "../../assets/items/attire/armour/caster/feather/feather-helmet.json".to_string(),
        "Feather Leggings" => "../../assets/items/attire/armour/caster/feather/feather-leggings.json".to_string(),
        "Feather Necklace" => "../../assets/items/attire/armour/caster/feather/feather-necklace.json".to_string(),
        "Feather Ring" => "../../assets/items/attire/armour/caster/feather/feather-ring.json".to_string(),
        "Feather Boots" => "../../assets/items/attire/armour/caster/feather/feather-boots.json".to_string(),
        "Feather Trinket" => "../../assets/items/attire/armour/caster/feather/feather-trinket.json".to_string(),
        "Feather Tunic" => "../../assets/items/attire/armour/caster/feather/feather-tunic.json".to_string(),
        
        "Dragonskin Belt" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-belt.json".to_string(),
        "Dragonskin Gloves" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-gloves.json".to_string(),
        "Dragonskin Helmet" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-helmet.json".to_string(),
        "Dragonskin Leggings" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-leggings.json".to_string(),
        "Dragonskin Necklace" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-necklace.json".to_string(),
        "Dragonskin Ring" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-ring.json".to_string(),
        "Dragonskin Boots" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-boots.json".to_string(),
        "Dragonskin Trinket" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-trinket.json".to_string(),
        "Dragonskin Tunic" => "../../assets/items/attire/armour/caster/dragonskin/dragonskin-tunic.json".to_string(),
        

        // enemies
        "001 Tablet" => "../../assets/items/summons/001.json".to_string(),
        "002 Tablet" => "../../assets/items/summons/002.json".to_string(),
        "003 Tablet" => "../../assets/items/summons/003.json".to_string(),
        "004 Tablet" => "../../assets/items/summons/004.json".to_string(),
        "005 Tablet" => "../../assets/items/summons/005.json".to_string(),
        "006 Tablet" => "../../assets/items/summons/006.json".to_string(),
        "007 Tablet" => "../../assets/items/summons/007.json".to_string(),
        "008 Tablet" => "../../assets/items/summons/008.json".to_string(),

        // potions
        "Lesser Damage" => "../../assets/items/potions/damage/lesser-damage.json".to_string(),
        "Minor Damage" => "../../assets/items/potions/damage/minor-damage.json".to_string(),
        "Damage" => "../../assets/items/potions/damage/damage.json".to_string(),
        "Major Damage" => "../../assets/items/potions/damage/major-damage.json".to_string(),
        "Greater Damage" => "../../assets/items/potions/damage/greater-damage.json".to_string(),
        
        "Lesser Defence" => "../../assets/items/potions/defence/lesser-defence.json".to_string(),
        "Minor Defence" => "../../assets/items/potions/defence/minor-defence.json".to_string(),
        "Defence" => "../../assets/items/potions/defence/defence.json".to_string(),
        "Major Defence" => "../../assets/items/potions/defence/major-defence.json".to_string(),
        "Greater Defence" => "../../assets/items/potions/defence/greater-defence.json".to_string(),
        
        "Lesser Health" => "../../assets/items/potions/health/lesser-health.json".to_string(),
        "Minor Health" => "../../assets/items/potions/health/minor-health.json".to_string(),
        "Health" => "../../assets/items/potions/health/health.json".to_string(),
        "Major Health" => "../../assets/items/potions/health/major-health.json".to_string(),
        "Greater Health" => "../../assets/items/potions/health/greater-health.json".to_string(),
        
        "Lesser Magic Defence" => "../../assets/items/potions/magic-defence/lesser-magic-defence.json".to_string(),
        "Minor Magic Defence" =>  "../../assets/items/potions/magic-defence/minor-magic-defence.json".to_string(),
        "Magic Defence" => "../../assets/items/potions/magic-defence/magic-defence.json".to_string(),
        "Major Magic Defence" => "../../assets/items/potions/magic-defence/major-magic-defence.json".to_string(),
        "Greater Magic Defence" => "../../assets/items/potions/magic-defence/greater-magic-defence.json".to_string(),
        
        "Lesser Mana" => "../../assets/items/potions/mana/lesser-mana.json".to_string(),
        "Minor Mana" => "../../assets/items/potions/mana/minor-mana.json".to_string(),
        "Mana" => "../../assets/items/potions/mana/mana.json".to_string(),
        "Major Mana" => "../../assets/items/potions/mana/major-mana.json".to_string(),
        "Greater Mana" => "../../assets/items/potions/mana/greater-mana.json".to_string(),
        
        "Lesser Stamina" => "../../assets/items/potions/stamina/lesser-stamina.json".to_string(),
        "Minor Stamina" => "../../assets/items/potions/stamina/minor-stamina.json".to_string(),
        "Stamina" => "../../assets/items/potions/stamina/stamina.json".to_string(),
        "Major Stamina" => "../../assets/items/potions/stamina/major-stamina.json".to_string(),
        "Greater Stamina" => "../../assets/items/potions/stamina/greater-stamina.json".to_string(),

        "Empty" => "../../assets/items/empty.json".to_string(),

        _ => {
            println!("get_file_path() was unable to match the item name so NULL was passed");
            "".to_string()
        }
    }
}