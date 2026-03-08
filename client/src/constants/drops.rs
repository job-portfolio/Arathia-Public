use rand::Rng;

use crate::items::Item;
use crate::load;
use crate::character::{Player, Speciality};

pub fn get_item_drop(creature: Player) -> Item {

    // modify drop rate according to CreatureType
    let drop_chance = match creature.special {
        Speciality::Normal => 25,
        Speciality::Wizard => 7,
        Speciality::Warrior => 7,
        Speciality::Warlord => 1,
    };

    // limit item drops to 1 drop per 15 creature deaths
    let successful_item_drop_roll = match rand::thread_rng().gen_range(1..=drop_chance) {
        1 => true,
        _ => false
    };

    if !successful_item_drop_roll {
        return Item::empty_item()
    }
    
    match creature.level {
        1..=7 => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/wooden-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/wooden-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/wooden-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/wooden-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/wooden-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/lesser-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/lesser-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/lesser-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/lesser-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/lesser-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/lesser-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/lesser-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/lesser-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/lesser-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/lesser-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/lesser-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/lesser-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fire-dart.json"),
            38 => load::load_item("../../assets/items/spells/focus/lesser-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/lesser-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/lesser-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/lesser-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/lesser-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/lesser-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/lesser-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/lesser-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/lesser-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/lesser-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/lesser-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/lesser-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/lesser-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/lesser-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/lesser-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/lesser-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/lesser-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/lesser-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/lesser-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/lesser-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/lesser-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/lesser-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/lesser-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/lesser-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/lesser-slash.json"),
            
            _ => Item::empty_item()
        
        }
        8..=14 => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/wooden-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/wooden-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/wooden-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/wooden-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/wooden-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/lesser-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/lesser-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/lesser-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/lesser-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/lesser-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/lesser-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/lesser-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/lesser-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/lesser-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/lesser-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/lesser-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/lesser-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fire-dart.json"),
            38 => load::load_item("../../assets/items/spells/focus/lesser-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/lesser-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/lesser-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/lesser-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/lesser-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/lesser-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/lesser-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/lesser-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/lesser-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/lesser-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/lesser-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/lesser-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/lesser-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/lesser-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/lesser-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/lesser-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/lesser-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/lesser-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/lesser-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/lesser-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/lesser-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/lesser-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/lesser-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/lesser-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/lesser-slash.json"),

            _ => Item::empty_item()
        }
        15..=21 => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/bronze-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/bronze-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/bronze-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/bronze-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/bronze-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/minor-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/minor-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/minor-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/minor-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/minor-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/minor-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/minor-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/minor-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/minor-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/minor-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/minor-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/minor-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/minor-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fire-channel.json"),
            38 => load::load_item("../../assets/items/spells/focus/minor-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/minor-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/minor-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/minor-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/minor-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/minor-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/minor-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/minor-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/minor-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/minor-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/minor-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/minor-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/minor-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/minor-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/minor-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/minor-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/minor-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/minor-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/minor-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/minor-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/minor-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/minor-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/minor-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/minor-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/minor-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/minor-slash.json"),

            _ => Item::empty_item()
        }
        22..=28 => match rand::thread_rng().gen_range(1..=65) {
            
            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/bronze-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/bronze-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/bronze-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/bronze-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/bronze-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/minor-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/minor-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/minor-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/minor-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/minor-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/minor-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/minor-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/minor-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/minor-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/minor-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/minor-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/minor-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/minor-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fire-channel.json"),
            38 => load::load_item("../../assets/items/spells/focus/minor-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/minor-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/minor-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/minor-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/minor-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/minor-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/minor-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/minor-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/minor-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/minor-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/minor-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/minor-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/minor-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/minor-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/minor-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/minor-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/minor-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/minor-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/minor-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/minor-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/minor-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/minor-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/minor-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/minor-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/minor-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/minor-slash.json"),

            _ => Item::empty_item()
        }
        29..=35 => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/iron-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/iron-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/iron-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/iron-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/iron-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/defence.json"),
            26 => load::load_item("../../assets/items/potions/health/health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fireball.json"),
            38 => load::load_item("../../assets/items/spells/focus/focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/root.json"),
            52 => load::load_item("../../assets/items/spells/serum/serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/slash.json"),

            _ => Item::empty_item()
        }
        36..=42 => match rand::thread_rng().gen_range(1..=65) {
            
            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/iron-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/iron-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/iron-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/iron-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/iron-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/defence.json"),
            26 => load::load_item("../../assets/items/potions/health/health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/fireball.json"),
            38 => load::load_item("../../assets/items/spells/focus/focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/root.json"),
            52 => load::load_item("../../assets/items/spells/serum/serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/slash.json"),

            _ => Item::empty_item()
        }
        43..=49 => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/gold-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/gold-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/gold-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/gold-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/gold-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/major-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/major-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/major-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/major-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/major-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/major-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/major-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/major-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/major-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/major-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/major-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/major-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/major-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/meteor.json"),
            38 => load::load_item("../../assets/items/spells/focus/major-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/major-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/major-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/major-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/major-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/major-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/major-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/major-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/major-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/major-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/major-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/major-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/major-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/major-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/major-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/major-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/major-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/major-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/major-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/major-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/major-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/major-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/major-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/major-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/major-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/major-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/major-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/major-slash.json"),

            _ => Item::empty_item()
        }
        _ => match rand::thread_rng().gen_range(1..=65) {

            // weapon
            1 => load::load_item("../../assets/items/attire/weapons/staffs/dragonscale-staff.json"),
            2 => load::load_item("../../assets/items/attire/weapons/swords/dragonscale-sword.json"),

            // offhand
            3 => load::load_item("../../assets/items/attire/offhand/axes/dragonscale-axe.json"),
            4 => load::load_item("../../assets/items/attire/offhand/shields/dragonscale-shield.json"),
            5 => load::load_item("../../assets/items/attire/offhand/totems/dragonscale-totem.json"),

            // warrior armour
            6 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-belt.json"),
            7 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-gloves.json"),
            8 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-helmet.json"),
            9 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-leggings.json"),
            10 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-necklace.json"),
            11 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-ring.json"),
            12 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-boots.json"),
            13 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-trinket.json"),
            14 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-tunic.json"),

            // caster armour
            15 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-belt.json"),
            16 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-gloves.json"),
            17 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-helmet.json"),
            18 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-leggings.json"),
            19 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-necklace.json"),
            20 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-ring.json"),
            21 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-boots.json"),
            22 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-trinket.json"),
            23 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-tunic.json"),

            // potions
            24 => load::load_item("../../assets/items/potions/damage/greater-damage.json"),
            25 => load::load_item("../../assets/items/potions/defence/greater-defence.json"),
            26 => load::load_item("../../assets/items/potions/health/greater-health.json"),
            27 => load::load_item("../../assets/items/potions/magic-defence/greater-magic-defence.json"),
            28 => load::load_item("../../assets/items/potions/mana/greater-mana.json"),
            29 => load::load_item("../../assets/items/potions/stamina/greater-stamina.json"),

            // spells
            30 => load::load_item("../../assets/items/spells/anger/greater-anger.json"),
            31 => load::load_item("../../assets/items/spells/calm/greater-calm.json"),
            32 => load::load_item("../../assets/items/spells/clarify/greater-clarify.json"),
            33 => load::load_item("../../assets/items/spells/confuse/greater-confuse.json"),
            34 => load::load_item("../../assets/items/spells/cure/greater-cure.json"),
            35 => load::load_item("../../assets/items/spells/dampen/greater-dampen.json"),
            36 => load::load_item("../../assets/items/spells/dry/greater-dry.json"),
            37 => load::load_item("../../assets/items/spells/fire/explosion.json"),
            38 => load::load_item("../../assets/items/spells/focus/greater-focus.json"),
            39 => load::load_item("../../assets/items/spells/forget/greater-forget.json"),
            40 => load::load_item("../../assets/items/spells/hate/greater-hate.json"),
            41 => load::load_item("../../assets/items/spells/heal/greater-heal.json"),
            42 => load::load_item("../../assets/items/spells/kindness/greater-kindness.json"),
            43 => load::load_item("../../assets/items/spells/mesmerise/greater-mesmerise.json"),
            44 => load::load_item("../../assets/items/spells/pacify/greater-pacify.json"),
            45 => load::load_item("../../assets/items/spells/pervade/greater-pervade.json"),
            46 => load::load_item("../../assets/items/spells/poison/greater-poison.json"),
            47 => load::load_item("../../assets/items/spells/recover/greater-recover.json"),
            48 => load::load_item("../../assets/items/spells/reflection/greater-reflection.json"),
            49 => load::load_item("../../assets/items/spells/remember/greater-remember.json"),
            50 => load::load_item("../../assets/items/spells/resurrect/greater-resurrect.json"),
            51 => load::load_item("../../assets/items/spells/root/greater-root.json"),
            52 => load::load_item("../../assets/items/spells/serum/greater-serum.json"),
            53 => load::load_item("../../assets/items/spells/stun/greater-stun.json"),
            54 => load::load_item("../../assets/items/spells/venom/greater-venom.json"),

            // abilities
            55 => load::load_item("../../assets/items/abilities/bleed/greater-bleed.json"),
            56 => load::load_item("../../assets/items/abilities/crush/greater-crush.json"),
            57 => load::load_item("../../assets/items/abilities/exhaust/greater-exhaust.json"),
            58 => load::load_item("../../assets/items/abilities/flurry/greater-flurry.json"),
            59 => load::load_item("../../assets/items/abilities/fury/greater-fury.json"),
            60 => load::load_item("../../assets/items/abilities/heavy-blow/greater-heavy-blow.json"),
            61 => load::load_item("../../assets/items/abilities/interrupt/greater-interrupt.json"),
            62 => load::load_item("../../assets/items/abilities/mana-drain/greater-mana-drain.json"),
            63 => load::load_item("../../assets/items/abilities/protect/greater-protect.json"),
            64 => load::load_item("../../assets/items/abilities/provoke/greater-provoke.json"),
            65 => load::load_item("../../assets/items/abilities/slash/greater-slash.json"),
        
            _ => Item::empty_item()
        }
    }

    // match creature_name {
    //     "E1" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/wooden-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/wooden-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/wooden-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/wooden-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/wooden-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/lesser-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/lesser-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/lesser-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/lesser-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/lesser-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/lesser-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/lesser-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/lesser-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/lesser-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/lesser-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/lesser-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/lesser-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fire-dart.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/lesser-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/lesser-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/lesser-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/lesser-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/lesser-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/lesser-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/lesser-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/lesser-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/lesser-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/lesser-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/lesser-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/lesser-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/lesser-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/lesser-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/lesser-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/lesser-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/lesser-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/lesser-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/lesser-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/lesser-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/lesser-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/lesser-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/lesser-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/lesser-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/lesser-slash.json"),
            
    //         _ => Item::empty_item()
        
    //     }
    //     "E2" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/wooden-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/wooden-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/wooden-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/wooden-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/wooden-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/lesser-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/lesser-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/lesser-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/lesser-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/lesser-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/lesser-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/lesser-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/lesser-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/lesser-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/lesser-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/lesser-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/lesser-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fire-dart.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/lesser-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/lesser-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/lesser-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/lesser-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/lesser-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/lesser-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/lesser-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/lesser-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/lesser-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/lesser-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/lesser-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/lesser-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/lesser-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/lesser-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/lesser-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/lesser-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/lesser-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/lesser-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/lesser-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/lesser-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/lesser-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/lesser-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/lesser-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/lesser-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/lesser-slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E3" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/bronze-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/bronze-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/bronze-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/bronze-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/bronze-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/minor-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/minor-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/minor-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/minor-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/minor-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/minor-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/minor-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/minor-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/minor-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/minor-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/minor-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/minor-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/minor-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fire-channel.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/minor-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/minor-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/minor-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/minor-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/minor-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/minor-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/minor-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/minor-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/minor-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/minor-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/minor-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/minor-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/minor-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/minor-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/minor-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/minor-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/minor-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/minor-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/minor-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/minor-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/minor-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/minor-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/minor-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/minor-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/minor-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/minor-slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E4" => match rand::thread_rng().gen_range(1..=65) {
            
    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/bronze-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/bronze-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/bronze-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/bronze-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/bronze-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/minor-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/minor-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/minor-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/minor-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/minor-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/minor-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/minor-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/minor-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/minor-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/minor-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/minor-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/minor-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/minor-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fire-channel.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/minor-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/minor-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/minor-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/minor-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/minor-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/minor-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/minor-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/minor-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/minor-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/minor-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/minor-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/minor-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/minor-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/minor-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/minor-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/minor-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/minor-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/minor-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/minor-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/minor-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/minor-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/minor-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/minor-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/minor-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/minor-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/minor-slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E5" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/iron-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/iron-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/iron-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/iron-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/iron-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fireball.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E6" => match rand::thread_rng().gen_range(1..=65) {
            
    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/iron-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/iron-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/iron-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/iron-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/iron-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/fireball.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E7" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/gold-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/gold-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/gold-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/gold-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/gold-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/plate/plate-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/feather/feather-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/major-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/major-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/major-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/major-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/major-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/major-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/major-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/major-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/major-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/major-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/major-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/major-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/major-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/meteor.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/major-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/major-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/major-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/major-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/major-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/major-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/major-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/major-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/major-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/major-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/major-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/major-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/major-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/major-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/major-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/major-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/major-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/major-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/major-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/major-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/major-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/major-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/major-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/major-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/major-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/major-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/major-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/major-slash.json"),

    //         _ => Item::empty_item()
    //     }
    //     "E8" => match rand::thread_rng().gen_range(1..=65) {

    //         // weapon
    //         1 => load::load_item("../../assets/items/attire/weapons/staffs/dragonscale-staff.json"),
    //         2 => load::load_item("../../assets/items/attire/weapons/swords/dragonscale-sword.json"),

    //         // offhand
    //         3 => load::load_item("../../assets/items/attire/offhand/axes/dragonscale-axe.json"),
    //         4 => load::load_item("../../assets/items/attire/offhand/shields/dragonscale-shield.json"),
    //         5 => load::load_item("../../assets/items/attire/offhand/totems/dragonscale-totem.json"),

    //         // warrior armour
    //         6 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-belt.json"),
    //         7 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-gloves.json"),
    //         8 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-helmet.json"),
    //         9 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-leggings.json"),
    //         10 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-necklace.json"),
    //         11 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-ring.json"),
    //         12 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-boots.json"),
    //         13 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-trinket.json"),
    //         14 => load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-tunic.json"),

    //         // caster armour
    //         15 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-belt.json"),
    //         16 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-gloves.json"),
    //         17 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-helmet.json"),
    //         18 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-leggings.json"),
    //         19 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-necklace.json"),
    //         20 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-ring.json"),
    //         21 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-boots.json"),
    //         22 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-trinket.json"),
    //         23 => load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-tunic.json"),

    //         // potions
    //         24 => load::load_item("../../assets/items/potions/damage/greater-damage.json"),
    //         25 => load::load_item("../../assets/items/potions/defence/greater-defence.json"),
    //         26 => load::load_item("../../assets/items/potions/health/greater-health.json"),
    //         27 => load::load_item("../../assets/items/potions/magic-defence/greater-magic-defence.json"),
    //         28 => load::load_item("../../assets/items/potions/mana/greater-mana.json"),
    //         29 => load::load_item("../../assets/items/potions/stamina/greater-stamina.json"),

    //         // spells
    //         30 => load::load_item("../../assets/items/spells/anger/greater-anger.json"),
    //         31 => load::load_item("../../assets/items/spells/calm/greater-calm.json"),
    //         32 => load::load_item("../../assets/items/spells/clarify/greater-clarify.json"),
    //         33 => load::load_item("../../assets/items/spells/confuse/greater-confuse.json"),
    //         34 => load::load_item("../../assets/items/spells/cure/greater-cure.json"),
    //         35 => load::load_item("../../assets/items/spells/dampen/greater-dampen.json"),
    //         36 => load::load_item("../../assets/items/spells/dry/greater-dry.json"),
    //         37 => load::load_item("../../assets/items/spells/fire/explosion.json"),
    //         38 => load::load_item("../../assets/items/spells/focus/greater-focus.json"),
    //         39 => load::load_item("../../assets/items/spells/forget/greater-forget.json"),
    //         40 => load::load_item("../../assets/items/spells/hate/greater-hate.json"),
    //         41 => load::load_item("../../assets/items/spells/heal/greater-heal.json"),
    //         42 => load::load_item("../../assets/items/spells/kindness/greater-kindness.json"),
    //         43 => load::load_item("../../assets/items/spells/mesmerise/greater-mesmerise.json"),
    //         44 => load::load_item("../../assets/items/spells/pacify/greater-pacify.json"),
    //         45 => load::load_item("../../assets/items/spells/pervade/greater-pervade.json"),
    //         46 => load::load_item("../../assets/items/spells/poison/greater-poison.json"),
    //         47 => load::load_item("../../assets/items/spells/recover/greater-recover.json"),
    //         48 => load::load_item("../../assets/items/spells/reflection/greater-reflection.json"),
    //         49 => load::load_item("../../assets/items/spells/remember/greater-remember.json"),
    //         50 => load::load_item("../../assets/items/spells/resurrect/greater-resurrect.json"),
    //         51 => load::load_item("../../assets/items/spells/root/greater-root.json"),
    //         52 => load::load_item("../../assets/items/spells/serum/greater-serum.json"),
    //         53 => load::load_item("../../assets/items/spells/stun/greater-stun.json"),
    //         54 => load::load_item("../../assets/items/spells/venom/greater-venom.json"),

    //         // abilities
    //         55 => load::load_item("../../assets/items/abilities/bleed/greater-bleed.json"),
    //         56 => load::load_item("../../assets/items/abilities/crush/greater-crush.json"),
    //         57 => load::load_item("../../assets/items/abilities/exhaust/greater-exhaust.json"),
    //         58 => load::load_item("../../assets/items/abilities/flurry/greater-flurry.json"),
    //         59 => load::load_item("../../assets/items/abilities/fury/greater-fury.json"),
    //         60 => load::load_item("../../assets/items/abilities/heavy-blow/greater-heavy-blow.json"),
    //         61 => load::load_item("../../assets/items/abilities/interrupt/greater-interrupt.json"),
    //         62 => load::load_item("../../assets/items/abilities/mana-drain/greater-mana-drain.json"),
    //         63 => load::load_item("../../assets/items/abilities/protect/greater-protect.json"),
    //         64 => load::load_item("../../assets/items/abilities/provoke/greater-provoke.json"),
    //         65 => load::load_item("../../assets/items/abilities/slash/greater-slash.json"),

    //         _ => Item::empty_item()
    //     }

    //     _ => Item::empty_item()
    // }
}

        
    
        
        
        
        
        
        
        
        
        