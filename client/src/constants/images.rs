
use crate::Action;
use crate::Player;
use crate::generators::creature_generator;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;





pub fn get_image(item_name: String) -> String {

    let image_file_path = match item_name.as_str() {
        
        // swords
        "Wooden Sword" => "icons/weapons/swords/wood.png",
        "Bronze Sword" => "icons/weapons/swords/bronze.png",
        "Iron Sword" => "icons/weapons/swords/iron.png",
        "Gold Sword" => "icons/weapons/swords/gold.png",
        "Dragonscale Sword" => "icons/weapons/swords/dragonscale.png",

        // staffs
        "Wooden Staff" => "icons/weapons/staffs/wood.png",
        "Bronze Staff" => "icons/weapons/staffs/bronze.png",
        "Iron Staff" => "icons/weapons/staffs/iron.png",
        "Gold Staff" => "icons/weapons/staffs/gold.png",
        "Dragonscale Staff" => "icons/weapons/staffs/dragonscale.png",

        // shields
        "Wooden Shield" => "icons/offhand/shields/wood.png",
        "Bronze Shield" => "icons/offhand/shields/bronze.png",
        "Iron Shield" => "icons/offhand/shields/iron.png",
        "Gold Shield" => "icons/offhand/shields/gold.png",
        "Dragonscale Shield" => "icons/offhand/shields/dragonscale.png",

        // totems
        "Wooden Totem" => "icons/offhand/totems/wood.png",
        "Bronze Totem" => "icons/offhand/totems/bronze.png",
        "Iron Totem" => "icons/offhand/totems/iron.png",
        "Gold Totem" => "icons/offhand/totems/gold.png",
        "Dragonscale Totem" => "icons/offhand/totems/dragonscale.png",

        // totems
        "Wooden Axe" => "icons/offhand/axes/wood.png",
        "Bronze Axe" => "icons/offhand/axes/bronze.png",
        "Iron Axe" => "icons/offhand/axes/iron.png",
        "Gold Axe" => "icons/offhand/axes/gold.png",
        "Dragonscale Axe" => "icons/offhand/axes/dragonscale.png",

        // warrior armour
        "Ripped Belt" => "icons/armour/warrior/belts/ripped.png",
        "Ripped Gloves" => "icons/armour/warrior/gloves/ripped.png",
        "Ripped Helmet" => "icons/armour/warrior/helmets/ripped.png",
        "Ripped Leggings" => "icons/armour/warrior/leggings/ripped.png",
        "Ripped Necklace" => "icons/armour/warrior/necklaces/ripped.png",
        "Ripped Ring" => "icons/armour/warrior/rings/ripped.png",
        "Ripped Boots" => "icons/armour/warrior/boots/ripped.png",
        "Ripped Trinket" => "icons/armour/warrior/trinkets/ripped.png",
        "Ripped Tunic" => "icons/armour/warrior/tunic/ripped.png",
        
        "Leather Belt" => "icons/armour/warrior/belts/leather.png",
        "Leather Gloves" => "icons/armour/warrior/gloves/leather.png",
        "Leather Helmet" => "icons/armour/warrior/helmets/leather.png",
        "Leather Leggings" => "icons/armour/warrior/leggings/leather.png",
        "Leather Necklace" => "icons/armour/warrior/necklaces/leather.png",
        "Leather Ring" => "icons/armour/warrior/rings/leather.png",
        "Leather Boots" => "icons/armour/warrior/boots/leather.png",
        "Leather Trinket" => "icons/armour/warrior/trinkets/leather.png",
        "Leather Tunic" => "icons/armour/warrior/tunic/leather.png",
        
        "Chainmail Belt" => "icons/armour/warrior/belts/chainmail.png",
        "Chainmail Gloves" => "icons/armour/warrior/gloves/chainmail.png",
        "Chainmail Helmet" => "icons/armour/warrior/helmets/chainmail.png",
        "Chainmail Leggings" => "icons/armour/warrior/leggings/chainmail.png",
        "Chainmail Necklace" => "icons/armour/warrior/necklaces/chainmail.png",
        "Chainmail Ring" => "icons/armour/warrior/rings/chainmail.png",
        "Chainmail Boots" => "icons/armour/warrior/boots/chainmail.png",
        "Chainmail Trinket" => "icons/armour/warrior/trinkets/chainmail.png",
        "Chainmail Tunic" => "icons/armour/warrior/tunic/chainmail.png",
        
        "Plate Belt" => "icons/armour/warrior/belts/plate.png",
        "Plate Gloves" => "icons/armour/warrior/gloves/plate.png",
        "Plate Helmet" => "icons/armour/warrior/helmets/plate.png",
        "Plate Leggings" => "icons/armour/warrior/leggings/plate.png",
        "Plate Necklace" => "icons/armour/warrior/necklaces/plate.png",
        "Plate Ring" => "icons/armour/warrior/rings/plate.png",
        "Plate Boots" => "icons/armour/warrior/boots/plate.png",
        "Plate Trinket" => "icons/armour/warrior/trinkets/plate.png",
        "Plate Tunic" => "icons/armour/warrior/tunic/plate.png",
        
        "Dragonscale Belt" => "icons/armour/warrior/belts/dragonscale.png",
        "Dragonscale Gloves" => "icons/armour/warrior/gloves/dragonscale.png",
        "Dragonscale Helmet" => "icons/armour/warrior/helmets/dragonscale.png",
        "Dragonscale Leggings" => "icons/armour/warrior/leggings/dragonscale.png",
        "Dragonscale Necklace" => "icons/armour/warrior/necklaces/dragonscale.png",
        "Dragonscale Ring" => "icons/armour/warrior/rings/dragonscale.png",
        "Dragonscale Boots" => "icons/armour/warrior/boots/dragonscale.png",
        "Dragonscale Trinket" => "icons/armour/warrior/trinkets/dragonscale.png",
        "Dragonscale Tunic" => "icons/armour/warrior/tunic/dragonscale.png",

        // caster armour
        "Cloth Belt" => "icons/armour/caster/belts/cloth.png",
        "Cloth Gloves" => "icons/armour/caster/gloves/cloth.png",
        "Cloth Helmet" => "icons/armour/caster/helmets/cloth.png",
        "Cloth Leggings" => "icons/armour/caster/leggings/cloth.png",
        "Cloth Necklace" => "icons/armour/caster/necklaces/cloth.png",
        "Cloth Ring" => "icons/armour/caster/rings/cloth.png",
        "Cloth Boots" => "icons/armour/caster/boots/cloth.png",
        "Cloth Trinket" => "icons/armour/caster/trinkets/cloth.png",
        "Cloth Tunic" => "icons/armour/caster/tunic/cloth.png",
        
        "Silk Belt" => "icons/armour/caster/belts/silk.png",
        "Silk Gloves" => "icons/armour/caster/gloves/silk.png",
        "Silk Helmet" => "icons/armour/caster/helmets/silk.png",
        "Silk Leggings" => "icons/armour/caster/leggings/silk.png",
        "Silk Necklace" => "icons/armour/caster/necklaces/silk.png",
        "Silk Ring" => "icons/armour/caster/rings/silk.png",
        "Silk Boots" => "icons/armour/caster/boots/silk.png",
        "Silk Trinket" => "icons/armour/caster/trinkets/silk.png",
        "Silk Tunic" => "icons/armour/caster/tunic/silk.png",
        
        "Satin Belt" => "icons/armour/caster/belts/satin.png",
        "Satin Gloves" => "icons/armour/caster/gloves/satin.png",
        "Satin Helmet" => "icons/armour/caster/helmets/satin.png",
        "Satin Leggings" => "icons/armour/caster/leggings/satin.png",
        "Satin Necklace" => "icons/armour/caster/necklaces/satin.png",
        "Satin Ring" => "icons/armour/caster/rings/satin.png",
        "Satin Boots" => "icons/armour/caster/boots/satin.png",
        "Satin Trinket" => "icons/armour/caster/trinkets/satin.png",
        "Satin Tunic" => "icons/armour/caster/tunic/satin.png",
        
        "Feather Belt" => "icons/armour/caster/belts/feather.png",
        "Feather Gloves" => "icons/armour/caster/gloves/feather.png",
        "Feather Helmet" => "icons/armour/caster/helmets/feather.png",
        "Feather Leggings" => "icons/armour/caster/leggings/feather.png",
        "Feather Necklace" => "icons/armour/caster/necklaces/feather.png",
        "Feather Ring" => "icons/armour/caster/rings/feather.png",
        "Feather Boots" => "icons/armour/caster/boots/feather.png",
        "Feather Trinket" => "icons/armour/caster/trinkets/feather.png",
        "Feather Tunic" => "icons/armour/caster/tunic/feather.png",
        
        "Dragonskin Belt" => "icons/armour/caster/belts/dragonskin.png",
        "Dragonskin Gloves" => "icons/armour/caster/gloves/dragonskin.png",
        "Dragonskin Helmet" => "icons/armour/caster/helmets/dragonskin.png",
        "Dragonskin Leggings" => "icons/armour/caster/leggings/dragonskin.png",
        "Dragonskin Necklace" => "icons/armour/caster/necklaces/dragonskin.png",
        "Dragonskin Ring" => "icons/armour/caster/rings/dragonskin.png",
        "Dragonskin Boots" => "icons/armour/caster/boots/dragonskin.png",
        "Dragonskin Trinket" => "icons/armour/caster/trinkets/dragonskin.png",
        "Dragonskin Tunic" => "icons/armour/caster/tunic/dragonskin.png",

        // potions
        "Lesser Damage" => "icons/potions/damage/lesser-damage.png",
        "Minor Damage" => "icons/potions/damage/minor-damage.png",
        "Damage" => "icons/potions/damage/damage.png",
        "Major Damage" => "icons/potions/damage/major-damage.png",
        "Greater Damage" => "icons/potions/damage/greater-damage.png",
        
        "Lesser Defence" => "icons/potions/defence/lesser-defence.png",
        "Minor Defence" => "icons/potions/defence/minor-defence.png",
        "Defence" => "icons/potions/defence/defence.png",
        "Major Defence" => "icons/potions/defence/major-defence.png",
        "Greater Defence" => "icons/potions/defence/greater-defence.png",
        
        "Lesser Health" => "icons/potions/health/lesser-health.png",
        "Minor Health" => "icons/potions/health/minor-health.png",
        "Health" => "icons/potions/health/health.png",
        "Major Health" => "icons/potions/health/major-health.png",
        "Greater Health" => "icons/potions/health/greater-health.png",
        
        "Lesser Magic Defence" => "icons/potions/magic-defence/lesser-magic-defence.png",
        "Minor Magic Defence" => "icons/potions/magic-defence/minor-magic-defence.png",
        "Magic Defence" => "icons/potions/magic-defence/magic-defence.png",
        "Major Magic Defence" => "icons/potions/magic-defence/major-magic-defence.png",
        "Greater Magic Defence" => "icons/potions/magic-defence/greater-magic-defence.png",
        
        "Lesser Mana" => "icons/potions/mana/lesser-mana.png",
        "Minor Mana" => "icons/potions/mana/minor-mana.png",
        "Mana" => "icons/potions/mana/mana.png",
        "Major Mana" => "icons/potions/mana/major-mana.png",
        "Greater Mana" => "icons/potions/mana/greater-mana.png",
        
        "Lesser Stamina" => "icons/potions/stamina/lesser-stamina.png",
        "Minor Stamina" => "icons/potions/stamina/minor-stamina.png",
        "Stamina" => "icons/potions/stamina/stamina.png",
        "Major Stamina" => "icons/potions/stamina/major-stamina.png",
        "Greater Stamina" => "icons/potions/stamina/greater-stamina.png",

        // potion effects
        "Lesser Damage Potion" => "icons/potions/damage/lesser-damage.png",
        "Minor Damage Potion" => "icons/potions/damage/minor-damage.png",
        "Damage Potion" => "icons/potions/damage/damage.png",
        "Major Damage Potion" => "icons/potions/damage/major-damage.png",
        "Greater Damage Potion" => "icons/potions/damage/greater-damage.png",
        
        "Lesser Defence Potion" => "icons/potions/defence/lesser-defence.png",
        "Minor Defence Potion" => "icons/potions/defence/minor-defence.png",
        "Defence Potion" => "icons/potions/defence/defence.png",
        "Major Defence Potion" => "icons/potions/defence/major-defence.png",
        "Greater Defence Potion" => "icons/potions/defence/greater-defence.png",
        
        "Lesser Health Potion" => "icons/potions/health/lesser-health.png",
        "Minor Health Potion" => "icons/potions/health/minor-health.png",
        "Health Potion" => "icons/potions/health/health.png",
        "Major Health Potion" => "icons/potions/health/major-health.png",
        "Greater Health Potion" => "icons/potions/health/greater-health.png",
        
        "Lesser Magic Defence Potion" => "icons/potions/magic-defence/lesser-magic-defence.png",
        "Minor Magic Defence Potion" => "icons/potions/magic-defence/minor-magic-defence.png",
        "Magic Defence Potion" => "icons/potions/magic-defence/magic-defence.png",
        "Major Magic Defence Potion" => "icons/potions/magic-defence/major-magic-defence.png",
        "Greater Magic Defence Potion" => "icons/potions/magic-defence/greater-magic-defence.png",
        
        "Lesser Mana Potion" => "icons/potions/mana/lesser-mana.png",
        "Minor Mana Potion" => "icons/potions/mana/minor-mana.png",
        "Mana Potion" => "icons/potions/mana/mana.png",
        "Major Mana Potion" => "icons/potions/mana/major-mana.png",
        "Greater Mana Potion" => "icons/potions/mana/greater-mana.png",
        
        "Lesser Stamina Potion" => "icons/potions/stamina/lesser-stamina.png",
        "Minor Stamina Potion" => "icons/potions/stamina/minor-stamina.png",
        "Stamina Potion" => "icons/potions/stamina/stamina.png",
        "Major Stamina Potion" => "icons/potions/stamina/major-stamina.png",
        "Greater Stamina Potion" => "icons/potions/stamina/greater-stamina.png",

        // scrolls
        "Lesser Anger" => "icons/scrolls/anger.png",
        "Minor Anger" => "icons/scrolls/anger.png",
        "Anger" => "icons/scrolls/anger.png",
        "Major Anger" => "icons/scrolls/anger.png",
        "Greater Anger" => "icons/scrolls/anger.png",

        "Lesser Calm" => "icons/scrolls/calm.png",
        "Minor Calm" => "icons/scrolls/calm.png",
        "Calm" => "icons/scrolls/calm.png",
        "Major Calm" => "icons/scrolls/calm.png",
        "Greater Calm" => "icons/scrolls/calm.png",

        "Lesser Clarify" => "icons/scrolls/clarify.png",
        "Minor Clarify" => "icons/scrolls/clarify.png",
        "Clarify" => "icons/scrolls/clarify.png",
        "Major Clarify" => "icons/scrolls/clarify.png",
        "Greater Clarify" => "icons/scrolls/clarify.png",
        
        "Lesser Confuse" => "icons/scrolls/confuse.png",
        "Minor Confuse" => "icons/scrolls/confuse.png",
        "Confuse" => "icons/scrolls/confuse.png",
        "Major Confuse" => "icons/scrolls/confuse.png",
        "Greater Confuse" => "icons/scrolls/confuse.png",
        
        "Lesser Cure" => "icons/scrolls/cure.png",
        "Minor Cure" => "icons/scrolls/cure.png",
        "Cure" => "icons/scrolls/cure.png",
        "Major Cure" => "icons/scrolls/cure.png",
        "Greater Cure" => "icons/scrolls/cure.png",

        "Lesser Dampen" => "icons/scrolls/dampen.png",
        "Minor Dampen" => "icons/scrolls/dampen.png",
        "Dampen" => "icons/scrolls/dampen.png",
        "Major Dampen" => "icons/scrolls/dampen.png",
        "Greater Dampen" => "icons/scrolls/dampen.png",

        "Lesser Dry" => "icons/scrolls/dry.png",
        "Minor Dry" => "icons/scrolls/dry.png",
        "Dry" => "icons/scrolls/dry.png",
        "Major Dry" => "icons/scrolls/dry.png",
        "Greater Dry" => "icons/scrolls/dry.png",
        
        "Fire Touch" => "icons/scrolls/fire.png",
        "Fire Dart" => "icons/scrolls/fire.png",
        "Fire Channel" => "icons/scrolls/fire.png",
        "Fireball" => "icons/scrolls/fire.png",
        "Meteor" => "icons/scrolls/fire.png",
        "Explosion" => "icons/scrolls/fire.png",
        
        "Lesser Focus" => "icons/scrolls/focus.png",
        "Minor Focus" => "icons/scrolls/focus.png",
        "Focus" => "icons/scrolls/focus.png",
        "Major Focus" => "icons/scrolls/focus.png",
        "Greater Focus" => "icons/scrolls/focus.png",

        "Lesser Forget" => "icons/scrolls/forget.png",
        "Minor Forget" => "icons/scrolls/forget.png",
        "Forget" => "icons/scrolls/forget.png",
        "Major Forget" => "icons/scrolls/forget.png",
        "Greater Forget" => "icons/scrolls/forget.png",

        "Lesser Hate" => "icons/scrolls/hate.png",
        "Minor Hate" => "icons/scrolls/hate.png",
        "Hate" => "icons/scrolls/hate.png",
        "Major Hate" => "icons/scrolls/hate.png",
        "Greater Hate" => "icons/scrolls/hate.png",
        
        "Lesser Heal" => "icons/scrolls/heal.png",
        "Minor Heal" => "icons/scrolls/heal.png",
        "Heal" => "icons/scrolls/heal.png",
        "Major Heal" => "icons/scrolls/heal.png",
        "Greater Heal" => "icons/scrolls/heal.png",

        "Lesser Kindness" => "icons/scrolls/kindness.png",
        "Minor Kindness" => "icons/scrolls/kindness.png",
        "Kindness" => "icons/scrolls/kindness.png",
        "Major Kindness" => "icons/scrolls/kindness.png",
        "Greater Kindness" => "icons/scrolls/kindness.png",
        
        "Lesser Mesmerise" => "icons/scrolls/mesmerise.png",
        "Minor Mesmerise" => "icons/scrolls/mesmerise.png",
        "Mesmerise" => "icons/scrolls/mesmerise.png",
        "Major Mesmerise" => "icons/scrolls/mesmerise.png",
        "Greater Mesmerise" => "icons/scrolls/mesmerise.png",
        
        "Lesser Pacify" => "icons/scrolls/pacify.png",
        "Minor Pacify" => "icons/scrolls/pacify.png",
        "Pacify" => "icons/scrolls/pacify.png",
        "Major Pacify" => "icons/scrolls/pacify.png",
        "Greater Pacify" => "icons/scrolls/pacify.png",

        "Lesser Pervade" => "icons/scrolls/pervade.png",
        "Minor Pervade" => "icons/scrolls/pervade.png",
        "Pervade" => "icons/scrolls/pervade.png",
        "Major Pervade" => "icons/scrolls/pervade.png",
        "Greater Pervade" => "icons/scrolls/pervade.png",
        
        "Lesser Poison" => "icons/scrolls/poison.png",
        "Minor Poison" => "icons/scrolls/poison.png",
        "Poison" => "icons/scrolls/poison.png",
        "Major Poison" => "icons/scrolls/poison.png",
        "Greater Poison" => "icons/scrolls/poison.png",
        
        "Lesser Recover" => "icons/scrolls/recover.png",
        "Minor Recover" => "icons/scrolls/recover.png",
        "Recover" => "icons/scrolls/recover.png",
        "Major Recover" => "icons/scrolls/recover.png",
        "Greater Recover" => "icons/scrolls/recover.png",
        
        "Lesser Reflection" => "icons/scrolls/reflection.png",
        "Minor Reflection" => "icons/scrolls/reflection.png",
        "Reflection" => "icons/scrolls/reflection.png",
        "Major Reflection" => "icons/scrolls/reflection.png",
        "Greater Reflection" => "icons/scrolls/reflection.png",

        "Lesser Remember" => "icons/scrolls/remember.png",
        "Minor Remember" => "icons/scrolls/remember.png",
        "Remember" => "icons/scrolls/remember.png",
        "Major Remember" => "icons/scrolls/remember.png",
        "Greater Remember" => "icons/scrolls/remember.png",
        
        "Lesser Resurrect" => "icons/scrolls/resurrect.png",
        "Minor Resurrect" => "icons/scrolls/resurrect.png",
        "Resurrect" => "icons/scrolls/resurrect.png",
        "Major Resurrect" => "icons/scrolls/resurrect.png",
        "Greater Resurrect" => "icons/scrolls/resurrect.png",
        
        "Lesser Root" => "icons/scrolls/root.png",
        "Minor Root" => "icons/scrolls/root.png",
        "Root" => "icons/scrolls/root.png",
        "Major Root" => "icons/scrolls/root.png",
        "Greater Root" => "icons/scrolls/root.png",

        "Lesser Serum" => "icons/scrolls/serum.png",
        "Minor Serum" => "icons/scrolls/serum.png",
        "Serum" => "icons/scrolls/serum.png",
        "Major Serum" => "icons/scrolls/serum.png",
        "Greater Serum" => "icons/scrolls/serum.png",
        
        "Lesser Stun" => "icons/scrolls/stun.png",
        "Minor Stun" => "icons/scrolls/stun.png",
        "Stun" => "icons/scrolls/stun.png",
        "Major Stun" => "icons/scrolls/stun.png",
        "Greater Stun" => "icons/scrolls/stun.png",

        "Lesser Venom" => "icons/scrolls/venom.png",
        "Minor Venom" => "icons/scrolls/venom.png",
        "Venom" => "icons/scrolls/venom.png",
        "Major Venom" => "icons/scrolls/venom.png",
        "Greater Venom" => "icons/scrolls/venom.png",

        // spells
        "Lesser Anger Spell" => "icons/spells/anger/lesser-anger.png",
        "Minor Anger Spell" => "icons/spells/anger/minor-anger.png",
        "Anger Spell" => "icons/spells/anger/anger.png",
        "Major Anger Spell" => "icons/spells/anger/major-anger.png",
        "Greater Anger Spell" => "icons/spells/anger/greater-anger.png",

        "Lesser Calm Spell" => "icons/spells/calm/lesser-calm.png",
        "Minor Calm Spell" => "icons/spells/calm/minor-calm.png",
        "Calm Spell" => "icons/spells/calm/calm.png",
        "Major Calm Spell" => "icons/spells/calm/major-calm.png",
        "Greater Calm Spell" => "icons/spells/calm/greater-calm.png",

        "Lesser Clarify Spell" => "icons/spells/clarify/lesser-clarify.png",
        "Minor Clarify Spell" => "icons/spells/clarify/minor-clarify.png",
        "Clarify Spell" => "icons/spells/clarify/clarify.png",
        "Major Clarify Spell" => "icons/spells/clarify/major-clarify.png",
        "Greater Clarify Spell" => "icons/spells/clarify/greater-clarify.png",
        
        "Lesser Confuse Spell" => "icons/spells/confuse/lesser-confuse.png",
        "Minor Confuse Spell" => "icons/spells/confuse/minor-confuse.png",
        "Confuse Spell" => "icons/spells/confuse/confuse.png",
        "Major Confuse Spell" => "icons/spells/confuse/major-confuse.png",
        "Greater Confuse Spell" => "icons/spells/confuse/greater-confuse.png",
        
        "Lesser Cure Spell" => "icons/spells/cure/lesser-cure.png",
        "Minor Cure Spell" => "icons/spells/cure/minor-cure.png",
        "Cure Spell" => "icons/spells/cure/cure.png",
        "Major Cure Spell" => "icons/spells/cure/major-cure.png",
        "Greater Cure Spell" => "icons/spells/cure/greater-cure.png",
        
        "Lesser Dampen Spell" => "icons/spells/dampen/lesser-dampen.png",
        "Minor Dampen Spell" => "icons/spells/dampen/minor-dampen.png",
        "Dampen Spell" => "icons/spells/dampen/dampen.png",
        "Major Dampen Spell" => "icons/spells/dampen/major-dampen.png",
        "Greater Dampen Spell" => "icons/spells/dampen/greater-dampen.png",

        "Lesser Dry Spell" => "icons/spells/dry/lesser-dry.png",
        "Minor Dry Spell" => "icons/spells/dry/minor-dry.png",
        "Dry Spell" => "icons/spells/dry/dry.png",
        "Major Dry Spell" => "icons/spells/dry/major-dry.png",
        "Greater Dry Spell" => "icons/spells/dry/greater-dry.png",
        
        "Fire Touch Spell" => "icons/spells/fire/fire-touch.png",
        "Fire Dart Spell" => "icons/spells/fire/fire-dart.png",
        "Fire Channel Spell" => "icons/spells/fire/fire-channel.png",
        "Fireball Spell" => "icons/spells/fire/fireball.png",
        "Meteor Spell" => "icons/spells/fire/meteor.png",
        "Explosion Spell" => "icons/spells/fire/explosion.png",

        "Lesser Focus Spell" => "icons/spells/focus/lesser-focus.png",
        "Minor Focus Spell" => "icons/spells/focus/minor-focus.png",
        "Focus Spell" => "icons/spells/focus/focus.png",
        "Major Focus Spell" => "icons/spells/focus/major-focus.png",
        "Greater Focus Spell" => "icons/spells/focus/greater-focus.png",

        "Lesser Forget Spell" => "icons/spells/forget/lesser-forget.png",
        "Minor Forget Spell" => "icons/spells/forget/minor-forget.png",
        "Forget Spell" => "icons/spells/forget/forget.png",
        "Major Forget Spell" => "icons/spells/forget/major-forget.png",
        "Greater Forget Spell" => "icons/spells/forget/greater-forget.png",
        
        "Lesser Hate Spell" => "icons/spells/hate/lesser-hate.png",
        "Minor Hate Spell" => "icons/spells/hate/minor-hate.png",
        "Hate Spell" => "icons/spells/hate/hate.png",
        "Major Hate Spell" => "icons/spells/hate/major-hate.png",
        "Greater Hate Spell" => "icons/spells/hate/greater-hate.png",

        "Lesser Heal Spell" => "icons/spells/heal/lesser-heal.png",
        "Minor Heal Spell" => "icons/spells/heal/minor-heal.png",
        "Heal Spell" => "icons/spells/heal/heal.png",
        "Major Heal Spell" => "icons/spells/heal/major-heal.png",
        "Greater Heal Spell" => "icons/spells/heal/greater-heal.png",

        "Lesser Kindness Spell" => "icons/spells/kindness/lesser-kindness.png",
        "Minor Kindness Spell" => "icons/spells/kindness/minor-kindness.png",
        "Kindness Spell" => "icons/spells/kindness/kindness.png",
        "Major Kindness Spell" => "icons/spells/kindness/major-kindness.png",
        "Greater Kindness Spell" => "icons/spells/kindness/greater-kindness.png",
        
        "Lesser Mesmerise Spell" => "icons/spells/mesmerise/lesser-mesmerise.png",
        "Minor Mesmerise Spell" => "icons/spells/mesmerise/minor-mesmerise.png",
        "Mesmerise Spell" => "icons/spells/mesmerise/mesmerise.png",
        "Major Mesmerise Spell" => "icons/spells/mesmerise/major-mesmerise.png",
        "Greater Mesmerise Spell" => "icons/spells/mesmerise/greater-mesmerise.png",
        
        "Lesser Pacify Spell" => "icons/spells/pacify/lesser-pacify.png",
        "Minor Pacify Spell" => "icons/spells/pacify/minor-pacify.png",
        "Pacify Spell" => "icons/spells/pacify/pacify.png",
        "Major Pacify Spell" => "icons/spells/pacify/major-pacify.png",
        "Greater Pacify Spell" => "icons/spells/pacify/greater-pacify.png",
        
        "Lesser Pervade Spell" => "icons/spells/pervade/lesser-pervade.png",
        "Minor Pervade Spell" => "icons/spells/pervade/minor-pervade.png",
        "Pervade Spell" => "icons/spells/pervade/pervade.png",
        "Major Pervade Spell" => "icons/spells/pervade/major-pervade.png",
        "Greater Pervade Spell" => "icons/spells/pervade/greater-pervade.png",

        "Lesser Poison Spell" => "icons/spells/poison/lesser-poison.png",
        "Minor Poison Spell" => "icons/spells/poison/minor-poison.png",
        "Poison Spell" => "icons/spells/poison/poison.png",
        "Major Poison Spell" => "icons/spells/poison/major-poison.png",
        "Greater Poison Spell" => "icons/spells/poison/greater-poison.png",
        
        "Lesser Recover Spell" => "icons/spells/recover/lesser-recover.png",
        "Minor Recover Spell" => "icons/spells/recover/minor-recover.png",
        "Recover Spell" => "icons/spells/recover/recover.png",
        "Major Recover Spell" => "icons/spells/recover/major-recover.png",
        "Greater Recover Spell" => "icons/spells/recover/greater-recover.png",
        
        "Lesser Reflection Spell" => "icons/spells/reflection/lesser-reflection.png",
        "Minor Reflection Spell" => "icons/spells/reflection/minor-reflection.png",
        "Reflection Spell" => "icons/spells/reflection/reflection.png",
        "Major Reflection Spell" => "icons/spells/reflection/major-reflection.png",
        "Greater Reflection Spell" => "icons/spells/reflection/greater-reflection.png",
        
        "Lesser Remember Spell" => "icons/spells/remember/lesser-remember.png",
        "Minor Remember Spell" => "icons/spells/remember/minor-remember.png",
        "Remember Spell" => "icons/spells/remember/remember.png",
        "Major Remember Spell" => "icons/spells/remember/major-remember.png",
        "Greater Remember Spell" => "icons/spells/remember/greater-remember.png",

        "Lesser Resurrect Spell" => "icons/spells/resurrect/lesser-resurrect.png",
        "Minor Resurrect Spell" => "icons/spells/resurrect/minor-resurrect.png",
        "Resurrect Spell" => "icons/spells/resurrect/resurrect.png",
        "Major Resurrect Spell" => "icons/spells/resurrect/major-resurrect.png",
        "Greater Resurrect Spell" => "icons/spells/resurrect/greater-resurrect.png",
        
        "Lesser Root Spell" => "icons/spells/root/lesser-root.png",
        "Minor Root Spell" => "icons/spells/root/minor-root.png",
        "Root Spell" => "icons/spells/root/root.png",
        "Major Root Spell" => "icons/spells/root/major-root.png",
        "Greater Root Spell" => "icons/spells/root/greater-root.png",

        "Lesser Serum Spell" => "icons/spells/serum/lesser-serum.png",
        "Minor Serum Spell" => "icons/spells/serum/minor-serum.png",
        "Serum Spell" => "icons/spells/serum/serum.png",
        "Major Serum Spell" => "icons/spells/serum/major-serum.png",
        "Greater Serum Spell" => "icons/spells/serum/greater-serum.png",

        "Lesser Stun Spell" => "icons/spells/stun/lesser-stun.png",
        "Minor Stun Spell" => "icons/spells/stun/minor-stun.png",
        "Stun Spell" => "icons/spells/stun/stun.png",
        "Major Stun Spell" => "icons/spells/stun/major-stun.png",
        "Greater Stun Spell" => "icons/spells/stun/greater-stun.png",
        
        "Lesser Venom Spell" => "icons/spells/venom/lesser-venom.png",
        "Minor Venom Spell" => "icons/spells/venom/minor-venom.png",
        "Venom Spell" => "icons/spells/venom/venom.png",
        "Major Venom Spell" => "icons/spells/venom/major-venom.png",
        "Greater Venom Spell" => "icons/spells/venom/greater-venom.png",

        // Runes
        "Lesser Fury" => "icons/runes/fury/lesser-fury.png",
        "Minor Fury" => "icons/runes/fury/minor-fury.png",
        "Fury" => "icons/runes/fury/fury.png",
        "Major Fury" => "icons/runes/fury/major-fury.png",
        "Greater Fury" => "icons/runes/fury/greater-fury.png",

        "Lesser Crush" => "icons/runes/crush/lesser-crush.png",
        "Minor Crush" => "icons/runes/crush/minor-crush.png",
        "Crush" => "icons/runes/crush/crush.png",
        "Major Crush" => "icons/runes/crush/major-crush.png",
        "Greater Crush" => "icons/runes/crush/greater-crush.png",

        "Lesser Bleed" => "icons/runes/bleed/lesser-bleed.png",
        "Minor Bleed" => "icons/runes/bleed/minor-bleed.png",
        "Bleed" => "icons/runes/bleed/bleed.png",
        "Major Bleed" => "icons/runes/bleed/major-bleed.png",
        "Greater Bleed" => "icons/runes/bleed/greater-bleed.png",

        "Lesser Flurry" => "icons/runes/flurry/lesser-flurry.png",
        "Minor Flurry" => "icons/runes/flurry/minor-flurry.png",
        "Flurry" => "icons/runes/flurry/flurry.png",
        "Major Flurry" => "icons/runes/flurry/major-flurry.png",
        "Greater Flurry" => "icons/runes/flurry/greater-flurry.png",

        "Lesser Exhaust" => "icons/runes/exhaust/lesser-exhaust.png",
        "Minor Exhaust" => "icons/runes/exhaust/minor-exhaust.png",
        "Exhaust" => "icons/runes/exhaust/exhaust.png",
        "Major Exhaust" => "icons/runes/exhaust/major-exhaust.png",
        "Greater Exhaust" => "icons/runes/exhaust/greater-exhaust.png",

        "Lesser Heavy Blow" => "icons/runes/heavy-blow/lesser-heavy-blow.png",
        "Minor Heavy Blow" => "icons/runes/heavy-blow/minor-heavy-blow.png",
        "Heavy Blow" => "icons/runes/heavy-blow/heavy-blow.png",
        "Major Heavy Blow" => "icons/runes/heavy-blow/major-heavy-blow.png",
        "Greater Heavy Blow" => "icons/runes/heavy-blow/greater-heavy-blow.png",

        "Lesser Interrupt" => "icons/runes/interrupt/lesser-interrupt.png",
        "Minor Interrupt" => "icons/runes/interrupt/minor-interrupt.png",
        "Interrupt" => "icons/runes/interrupt/interrupt.png",
        "Major Interrupt" => "icons/runes/interrupt/major-interrupt.png",
        "Greater Interrupt" => "icons/runes/interrupt/greater-interrupt.png",

        "Lesser Mana Drain" => "icons/runes/mana-drain/lesser-mana-drain.png",
        "Minor Mana Drain" => "icons/runes/mana-drain/minor-mana-drain.png",
        "Mana Drain" => "icons/runes/mana-drain/mana-drain.png",
        "Major Mana Drain" => "icons/runes/mana-drain/major-mana-drain.png",
        "Greater Mana Drain" => "icons/runes/mana-drain/greater-mana-drain.png",

        "Lesser Protect" => "icons/runes/protect/lesser-protect.png",
        "Minor Protect" => "icons/runes/protect/minor-protect.png",
        "Protect" => "icons/runes/protect/protect.png",
        "Major Protect" => "icons/runes/protect/major-protect.png",
        "Greater Protect" => "icons/runes/protect/greater-protect.png",

        "Lesser Provoke" => "icons/runes/provoke/lesser-provoke.png",
        "Minor Provoke" => "icons/runes/provoke/minor-provoke.png",
        "Provoke" => "icons/runes/provoke/provoke.png",
        "Major Provoke" => "icons/runes/provoke/major-provoke.png",
        "Greater Provoke" => "icons/runes/provoke/greater-provoke.png",

        "Lesser Slash" => "icons/runes/slash/lesser-slash.png",
        "Minor Slash" => "icons/runes/slash/minor-slash.png",
        "Slash" => "icons/runes/slash/slash.png",
        "Major Slash" => "icons/runes/slash/major-slash.png",
        "Greater Slash" => "icons/runes/slash/greater-slash.png",

        // abilties
        "Lesser Fury Ability" => "icons/abilities/fury/lesser-fury.png",
        "Minor Fury Ability" => "icons/abilities/fury/minor-fury.png",
        "Fury Ability" => "icons/abilities/fury/fury.png",
        "Major Fury Ability" => "icons/abilities/fury/major-fury.png",
        "Greater Fury Ability" => "icons/abilities/fury/greater-fury.png",

        "Lesser Crush Ability" => "icons/abilities/crush/lesser-crush.png",            
        "Minor Crush Ability" => "icons/abilities/crush/minor-crush.png",
        "Crush Ability" => "icons/abilities/crush/crush.png",
        "Major Crush Ability" => "icons/abilities/crush/major-crush.png",
        "Greater Crush Ability" => "icons/abilities/crush/greater-crush.png",

        "Lesser Bleed Ability" => "icons/abilities/bleed/lesser-bleed.png",
        "Minor Bleed Ability" => "icons/abilities/bleed/minor-bleed.png",
        "Bleed Ability" => "icons/abilities/bleed/bleed.png",
        "Major Bleed Ability" => "icons/abilities/bleed/major-bleed.png",
        "Greater Bleed Ability" => "icons/abilities/bleed/greater-bleed.png",

        "Lesser Flurry Ability" => "icons/abilities/flurry/lesser-flurry.png",
        "Minor Flurry Ability" => "icons/abilities/flurry/minor-flurry.png",
        "Flurry Ability" => "icons/abilities/flurry/flurry.png",
        "Major Flurry Ability" => "icons/abilities/flurry/major-flurry.png",
        "Greater Flurry Ability" => "icons/abilities/flurry/greater-flurry.png",

        "Lesser Exhaust Ability" => "icons/abilities/exhaust/lesser-exhaust.png",
        "Minor Exhaust Ability" => "icons/abilities/exhaust/minor-exhaust.png",
        "Exhaust Ability" => "icons/abilities/exhaust/exhaust.png",
        "Major Exhaust Ability" => "icons/abilities/exhaust/major-exhaust.png",
        "Greater Exhaust Ability" => "icons/abilities/exhaust/greater-exhaust.png",

        "Lesser Heavy Blow Ability" => "icons/abilities/heavy-blow/lesser-heavy-blow.png",
        "Minor Heavy Blow Ability" => "icons/abilities/heavy-blow/minor-heavy-blow.png",
        "Heavy Blow Ability" => "icons/abilities/heavy-blow/heavy-blow.png",
        "Major Heavy Blow Ability" => "icons/abilities/heavy-blow/major-heavy-blow.png",
        "Greater Heavy Blow Ability" => "icons/abilities/heavy-blow/greater-heavy-blow.png",

        "Lesser Interrupt Ability" => "icons/abilities/interrupt/lesser-interrupt.png",            
        "Minor Interrupt Ability" => "icons/abilities/interrupt/minor-interrupt.png",
        "Interrupt Ability" => "icons/abilities/interrupt/interrupt.png",
        "Major Interrupt Ability" => "icons/abilities/interrupt/major-interrupt.png",
        "Greater Interrupt Ability" => "icons/abilities/interrupt/greater-interrupt.png",

        "Lesser Mana Drain Ability" => "icons/abilities/mana-drain/lesser-mana-drain.png",
        "Minor Mana Drain Ability" => "icons/abilities/mana-drain/minor-mana-drain.png",
        "Mana Drain Ability" => "icons/abilities/mana-drain/mana-drain.png",
        "Major Mana Drain Ability" => "icons/abilities/mana-drain/major-mana-drain.png",
        "Greater Mana Drain Ability" => "icons/abilities/mana-drain/greater-mana-drain.png",

        "Lesser Protect Ability" => "icons/abilities/protect/lesser-protect.png",
        "Minor Protect Ability" => "icons/abilities/protect/lesser-protect.png",
        "Protect Ability" => "icons/abilities/protect/lesser-protect.png",
        "Major Protect Ability" => "icons/abilities/protect/major-protect.png",
        "Greater Protect Ability" => "icons/abilities/protect/greater-protect.png",

        "Lesser Provoke Ability" => "icons/abilities/provoke/lesser-provoke.png",
        "Minor Provoke Ability" => "icons/abilities/provoke/minor-provoke.png",
        "Provoke Ability" => "icons/abilities/provoke/provoke.png",
        "Major Provoke Ability" => "icons/abilities/provoke/major-provoke.png",
        "Greater Provoke Ability" => "icons/abilities/provoke/greater-provoke.png",

        "Lesser Slash Ability" => "icons/abilities/slash/lesser-slash.png",
        "Minor Slash Ability" => "icons/abilities/slash/minor-slash.png",
        "Slash Ability" => "icons/abilities/slash/slash.png",
        "Major Slash Ability" => "icons/abilities/slash/major-slash.png",
        "Greater Slash Ability" => "icons/abilities/slash/greater-slash.png",

        // passive
        "Bandage" => "icons/passive/bandage/bandage.png",
        "Meditate" => "icons/passive/meditate/meditate.png",
        "Rest" => "icons/passive/rest/rest.png",

        // tablet
        "001 Tablet" => "icons/tablets/tablet-001.png",
        "002 Tablet" => "icons/tablets/tablet-002.png",
        "003 Tablet" => "icons/tablets/tablet-003.png",
        "004 Tablet" => "icons/tablets/tablet-004.png",
        "005 Tablet" => "icons/tablets/tablet-005.png",
        "006 Tablet" => "icons/tablets/tablet-006.png",
        "007 Tablet" => "icons/tablets/tablet-007.png",
        "008 Tablet" => "icons/tablets/tablet-008.png",

        // creatures
        "001" => "icons/summons/creature-001.png",
        "002" => "icons/summons/creature-002.png",
        "003" => "icons/summons/creature-003.png",
        "004" => "icons/summons/creature-004.png",
        "005" => "icons/summons/creature-005.png",
        "006" => "icons/summons/creature-006.png",
        "007" => "icons/summons/creature-007.png",
        "008" => "icons/summons/creature-008.png",

        // crystals
        "Amethyst" => "icons/resources/crystals/amethyst.png",
        "Jasper" => "icons/resources/crystals/jasper.png",
        "Lapis Lazuli" => "icons/resources/crystals/lapis-lazuli.png",
        "Obsidian" => "icons/resources/crystals/obsidian.png",
        "Peridot" => "icons/resources/crystals/peridot.png",
        "Quartz" => "icons/resources/crystals/quartz.png",
        "Sapphire" => "icons/resources/crystals/sapphire.png",
        "Tigers Eye" => "icons/resources/crystals/tigers-eye.png",

        // materials
        "Cloth" => "icons/resources/materials/cloth.png",
        "Silk" => "icons/resources/materials/silk.png",
        "Wood" => "icons/resources/materials/wood.png",
        "Leather" => "icons/resources/materials/leather.png",
        "Bronze" => "icons/resources/materials/bronze.png",
        "Iron" => "icons/resources/materials/iron.png",
        "Gold" => "icons/resources/materials/gold.png",
        "Dragonscale" => "icons/resources/materials/dragonscale.png",

        // reagents
        "Bayleaf" => "icons/resources/reagents/bayleaf.png",
        "Chickweed" => "icons/resources/reagents/chickweed.png",
        "Mugwort" => "icons/resources/reagents/mugwort.png",
        "Senna" => "icons/resources/reagents/senna.png",
        "Sage" => "icons/resources/reagents/sage.png",
        "Thistle" => "icons/resources/reagents/thistle.png",
        "Willow" => "icons/resources/reagents/willow.png",
        "Yarrow" => "icons/resources/reagents/yarrow.png",

        // souls
        "Aquatic Soul" => "icons/resources/souls/aquatic.png",
        "Beast Soul" => "icons/resources/souls/beast.png",
        "Dark Soul" => "icons/resources/souls/dark.png",
        "Demon Soul" => "icons/resources/souls/demon.png",
        "Dragon Soul" => "icons/resources/souls/dragon.png",
        "Elemental Soul" => "icons/resources/souls/elemental.png",
        "Humanoid Soul" => "icons/resources/souls/humanoid.png",
        "Undead Soul" => "icons/resources/souls/undead.png",

        _ => "icons/blank.png"
    };

    image_file_path.to_string()
}

pub fn get_image_from_action(action: Action) -> &'static str {
    
    match action {
        
        // spells
        Action::LesserAnger => "icons/spells/anger/lesser-anger.png",
        Action::MinorAnger => "icons/spells/anger/minor-anger.png",
        Action::Anger => "icons/spells/anger/anger.png",
        Action::MajorAnger => "icons/spells/anger/major-anger.png",
        Action::GreaterAnger => "icons/spells/anger/greater-anger.png",

        Action::LesserCalm => "icons/spells/calm/lesser-calm.png",
        Action::MinorCalm => "icons/spells/calm/minor-calm.png",
        Action::Calm => "icons/spells/calm/calm.png",
        Action::MajorCalm => "icons/spells/calm/major-calm.png",
        Action::GreaterCalm => "icons/spells/calm/greater-calm.png",

        Action::LesserClarify => "icons/spells/clarify/lesser-clarify.png",
        Action::MinorClarify => "icons/spells/clarify/minor-clarify.png",
        Action::Clarify => "icons/spells/clarify/clarify.png",
        Action::MajorClarify => "icons/spells/clarify/major-clarify.png",
        Action::GreaterClarify => "icons/spells/clarify/greater-clarify.png",
        
        Action::LesserConfuse => "icons/spells/confuse/lesser-confuse.png",
        Action::MinorConfuse => "icons/spells/confuse/minor-confuse.png",
        Action::Confuse => "icons/spells/confuse/confuse.png",
        Action::MajorConfuse => "icons/spells/confuse/major-confuse.png",
        Action::GreaterConfuse => "icons/spells/confuse/greater-confuse.png",
        
        Action::LesserCure => "icons/spells/cure/lesser-cure.png",
        Action::MinorCure => "icons/spells/cure/minor-cure.png",
        Action::Cure => "icons/spells/cure/cure.png",
        Action::MajorCure => "icons/spells/cure/major-cure.png",
        Action::GreaterCure => "icons/spells/cure/greater-cure.png",

        Action::LesserDampen => "icons/spells/dampen/lesser-dampen.png",
        Action::MinorDampen => "icons/spells/dampen/minor-dampen.png",
        Action::Dampen => "icons/spells/dampen/dampen.png",
        Action::MajorDampen => "icons/spells/dampen/major-dampen.png",
        Action::GreaterDampen => "icons/spells/dampen/greater-dampen.png",

        Action::LesserDry => "icons/spells/dry/lesser-dry.png",
        Action::MinorDry => "icons/spells/dry/minor-dry.png",
        Action::Dry => "icons/spells/dry/dry.png",
        Action::MajorDry => "icons/spells/dry/major-dry.png",
        Action::GreaterDry => "icons/spells/dry/greater-dry.png",
        
        Action::FireTouch => "icons/spells/fire/fire-touch.png",
        Action::FireDart => "icons/spells/fire/fire-dart.png",
        Action::FireChannel => "icons/spells/fire/fire-channel.png",
        Action::Fireball => "icons/spells/fire/fireball.png",
        Action::Meteor => "icons/spells/fire/meteor.png",
        Action::Explosion => "icons/spells/fire/explosion.png",

        Action::LesserFocus => "icons/spells/focus/lesser-focus.png",
        Action::MinorFocus => "icons/spells/focus/minor-focus.png",
        Action::Focus => "icons/spells/focus/focus.png",
        Action::MajorFocus => "icons/spells/focus/major-focus.png",
        Action::GreaterFocus => "icons/spells/focus/greater-focus.png",

        Action::LesserForget => "icons/spells/forget/lesser-forget.png",
        Action::MinorForget => "icons/spells/forget/minor-forget.png",
        Action::Forget => "icons/spells/forget/forget.png",
        Action::MajorForget => "icons/spells/forget/major-forget.png",
        Action::GreaterForget => "icons/spells/forget/greater-forget.png",

        Action::LesserHate => "icons/spells/hate/lesser-hate.png",
        Action::MinorHate => "icons/spells/hate/minor-hate.png",
        Action::Hate => "icons/spells/hate/hate.png",
        Action::MajorHate => "icons/spells/hate/major-hate.png",
        Action::GreaterHate => "icons/spells/hate/greater-hate.png",
        
        Action::LesserHeal => "icons/spells/heal/lesser-heal.png",
        Action::MinorHeal => "icons/spells/heal/minor-heal.png",
        Action::Heal => "icons/spells/heal/heal.png",
        Action::MajorHeal => "icons/spells/heal/major-heal.png",
        Action::GreaterHeal => "icons/spells/heal/greater-heal.png",

        Action::LesserKindness => "icons/spells/kindness/lesser-kindness.png",
        Action::MinorKindness => "icons/spells/kindness/minor-kindness.png",
        Action::Kindness => "icons/spells/kindness/kindness.png",
        Action::MajorKindness => "icons/spells/kindness/major-kindness.png",
        Action::GreaterKindness => "icons/spells/kindness/greater-kindness.png",

        Action::LesserMobility => "icons/spells/mobility/lesser-mobility.png",
        Action::MinorMobility => "icons/spells/mobility/minor-mobility.png",
        Action::Mobility => "icons/spells/mobility/mobility.png",
        Action::MajorMobility => "icons/spells/mobility/major-mobility.png",
        Action::GreaterMobility => "icons/spells/mobility/greater-mobility.png",
        
        Action::LesserMesmerise => "icons/spells/mesmerise/lesser-mesmerise.png",
        Action::MinorMesmerise => "icons/spells/mesmerise/minor-mesmerise.png",
        Action::Mesmerise => "icons/spells/mesmerise/mesmerise.png",
        Action::MajorMesmerise => "icons/spells/mesmerise/major-mesmerise.png",
        Action::GreaterMesmerise => "icons/spells/mesmerise/greater-mesmerise.png",
        
        Action::LesserPacify => "icons/spells/pacify/lesser-pacify.png",
        Action::MinorPacify => "icons/spells/pacify/minor-pacify.png",
        Action::Pacify => "icons/spells/pacify/pacify.png",
        Action::MajorPacify => "icons/spells/pacify/major-pacify.png",
        Action::GreaterPacify => "icons/spells/pacify/greater-pacify.png",
        
        Action::LesserPoison => "icons/spells/poison/lesser-poison.png",
        Action::MinorPoison => "icons/spells/poison/minor-poison.png",
        Action::Poison => "icons/spells/poison/poison.png",
        Action::MajorPoison => "icons/spells/poison/major-poison.png",
        Action::GreaterPoison => "icons/spells/poison/greater-poison.png",
        
        Action::LesserRecover => "icons/spells/recover/lesser-recover.png",
        Action::MinorRecover => "icons/spells/recover/minor-recover.png",
        Action::Recover => "icons/spells/recover/recover.png",
        Action::MajorRecover => "icons/spells/recover/major-recover.png",
        Action::GreaterRecover => "icons/spells/recover/greater-recover.png",
        
        Action::LesserReflection => "icons/spells/reflection/lesser-reflection.png",
        Action::MinorReflection => "icons/spells/reflection/minor-reflection.png",
        Action::Reflection => "icons/spells/reflection/reflection.png",
        Action::MajorReflection => "icons/spells/reflection/major-reflection.png",
        Action::GreaterReflection => "icons/spells/reflection/greater-reflection.png",

        Action::LesserRemember => "icons/spells/remember/lesser-remember.png",
        Action::MinorRemember => "icons/spells/remember/minor-remember.png",
        Action::Remember => "icons/spells/remember/remember.png",
        Action::MajorRemember => "icons/spells/remember/major-remember.png",
        Action::GreaterRemember => "icons/spells/remember/greater-remember.png",
        
        Action::LesserResurrect => "icons/spells/resurrect/lesser-resurrect.png",
        Action::MinorResurrect => "icons/spells/resurrect/minor-resurrect.png",
        Action::Resurrect => "icons/spells/resurrect/resurrect.png",
        Action::MajorResurrect => "icons/spells/resurrect/major-resurrect.png",
        Action::GreaterResurrect => "icons/spells/resurrect/greater-resurrect.png",
        
        Action::LesserRoot => "icons/spells/root/lesser-root.png",
        Action::MinorRoot => "icons/spells/root/minor-root.png",
        Action::Root => "icons/spells/root/root.png",
        Action::MajorRoot => "icons/spells/root/major-root.png",
        Action::GreaterRoot => "icons/spells/root/greater-root.png",

        Action::LesserSerum => "icons/spells/serum/lesser-serum.png",
        Action::MinorSerum => "icons/spells/serum/minor-serum.png",
        Action::Serum => "icons/spells/serum/serum.png",
        Action::MajorSerum => "icons/spells/serum/major-serum.png",
        Action::GreaterSerum => "icons/spells/serum/greater-serum.png",
        
        Action::LesserStun => "icons/spells/stun/lesser-stun.png",
        Action::MinorStun => "icons/spells/stun/minor-stun.png",
        Action::Stun => "icons/spells/stun/stun.png",
        Action::MajorStun => "icons/spells/stun/major-stun.png",
        Action::GreaterStun => "icons/spells/stun/greater-stun.png",

        Action::LesserPervade => "icons/spells/pervade/lesser-pervade.png",
        Action::MinorPervade => "icons/spells/pervade/minor-pervade.png",
        Action::Pervade => "icons/spells/pervade/pervade.png",
        Action::MajorPervade => "icons/spells/pervade/major-pervade.png",
        Action::GreaterPervade => "icons/spells/pervade/greater-pervade.png",

        Action::LesserVenom => "icons/spells/venom/lesser-venom.png",
        Action::MinorVenom => "icons/spells/venom/minor-venom.png",
        Action::Venom => "icons/spells/venom/venom.png",
        Action::MajorVenom => "icons/spells/venom/major-venom.png",
        Action::GreaterVenom => "icons/spells/venom/greater-venom.png",

        // abilties
        Action::LesserFury => "icons/abilities/fury/lesser-fury.png",
        Action::MinorFury => "icons/abilities/fury/minor-fury.png",
        Action::Fury => "icons/abilities/fury/fury.png",
        Action::MajorFury => "icons/abilities/fury/major-fury.png",
        Action::GreaterFury => "icons/abilities/fury/greater-fury.png",

        Action::LesserCrush => "icons/abilities/crush/lesser-crush.png",            
        Action::MinorCrush => "icons/abilities/crush/minor-crush.png",
        Action::Crush => "icons/abilities/crush/crush.png",
        Action::MajorCrush => "icons/abilities/crush/major-crush.png",
        Action::GreaterCrush => "icons/abilities/crush/greater-crush.png",

        Action::LesserBleed => "icons/abilities/bleed/lesser-bleed.png",
        Action::MinorBleed => "icons/abilities/bleed/minor-bleed.png",
        Action::Bleed => "icons/abilities/bleed/bleed.png",
        Action::MajorBleed => "icons/abilities/bleed/major-bleed.png",
        Action::GreaterBleed => "icons/abilities/bleed/greater-bleed.png",

        Action::LesserFlurry => "icons/abilities/flurry/lesser-flurry.png",
        Action::MinorFlurry => "icons/abilities/flurry/minor-flurry.png",
        Action::Flurry => "icons/abilities/flurry/flurry.png",
        Action::MajorFlurry => "icons/abilities/flurry/major-flurry.png",
        Action::GreaterFlurry => "icons/abilities/flurry/greater-flurry.png",

        Action::LesserExhaust => "icons/abilities/exhaust/lesser-exhaust.png",
        Action::MinorExhaust => "icons/abilities/exhaust/minor-exhaust.png",
        Action::Exhaust => "icons/abilities/exhaust/exhaust.png",
        Action::MajorExhaust => "icons/abilities/exhaust/major-exhaust.png",
        Action::GreaterExhaust => "icons/abilities/exhaust/greater-exhaust.png",

        Action::LesserHeavyBlow => "icons/abilities/heavy-blow/lesser-heavy-blow.png",
        Action::MinorHeavyBlow => "icons/abilities/heavy-blow/minor-heavy-blow.png",
        Action::HeavyBlow => "icons/abilities/heavy-blow/heavy-blow.png",
        Action::MajorHeavyBlow => "icons/abilities/heavy-blow/major-heavy-blow.png",
        Action::GreaterHeavyBlow => "icons/abilities/heavy-blow/greater-heavy-blow.png",

        Action::LesserInterrupt => "icons/abilities/interrupt/lesser-interrupt.png",            
        Action::MinorInterrupt => "icons/abilities/interrupt/minor-interrupt.png",
        Action::Interrupt => "icons/abilities/interrupt/interrupt.png",
        Action::MajorInterrupt => "icons/abilities/interrupt/major-interrupt.png",
        Action::GreaterInterrupt => "icons/abilities/interrupt/greater-interrupt.png",

        Action::LesserManaDrain => "icons/abilities/mana-drain/lesser-mana-drain.png",
        Action::MinorManaDrain => "icons/abilities/mana-drain/minor-mana-drain.png",
        Action::ManaDrain => "icons/abilities/mana-drain/mana-drain.png",
        Action::MajorManaDrain => "icons/abilities/mana-drain/major-mana-drain.png",
        Action::GreaterManaDrain => "icons/abilities/mana-drain/greater-mana-drain.png",

        Action::LesserProtect => "icons/abilities/protect/lesser-protect.png",
        Action::MinorProtect => "icons/abilities/protect/lesser-protect.png",
        Action::Protect => "icons/abilities/protect/lesser-protect.png",
        Action::MajorProtect => "icons/abilities/protect/major-protect.png",
        Action::GreaterProtect => "icons/abilities/protect/greater-protect.png",

        Action::LesserProvoke => "icons/abilities/provoke/lesser-provoke.png",
        Action::MinorProvoke => "icons/abilities/provoke/minor-provoke.png",
        Action::Provoke => "icons/abilities/provoke/provoke.png",
        Action::MajorProvoke => "icons/abilities/provoke/major-provoke.png",
        Action::GreaterProvoke => "icons/abilities/provoke/greater-provoke.png",

        Action::LesserSlash => "icons/abilities/slash/lesser-slash.png",
        Action::MinorSlash => "icons/abilities/slash/minor-slash.png",
        Action::Slash => "icons/abilities/slash/slash.png",
        Action::MajorSlash => "icons/abilities/slash/major-slash.png",
        Action::GreaterSlash => "icons/abilities/slash/greater-slash.png",

        // Potions
        Action::LesserHealth => "icons/potions/health/lesser-health.png",
        Action::MinorHealth => "icons/potions/health/minor-health.png",
        Action::Health => "icons/potions/health/health.png",
        Action::MajorHealth => "icons/potions/health/major-health.png",
        Action::GreaterHealth => "icons/potions/health/greater-health.png",

        Action::LesserMana => "icons/potions/mana/lesser-mana.png",
        Action::MinorMana => "icons/potions/mana/minor-mana.png",
        Action::Mana => "icons/potions/mana/mana.png",
        Action::MajorMana => "icons/potions/mana/major-mana.png",
        Action::GreaterMana => "icons/potions/mana/greater-mana.png",

        Action::LesserStamina => "icons/potions/stamina/lesser-stamina.png",
        Action::MinorStamina => "icons/potions/stamina/minor-stamina.png",
        Action::Stamina => "icons/potions/stamina/stamina.png",
        Action::MajorStamina => "icons/potions/stamina/major-stamina.png",
        Action::GreaterStamina => "icons/potions/stamina/greater-stamina.png",

        Action::LesserDamage => "icons/potions/damage/lesser-damage.png",
        Action::MinorDamage => "icons/potions/damage/minor-damage.png",
        Action::Damage => "icons/potions/damage/damage.png",
        Action::MajorDamage => "icons/potions/damage/major-damage.png",
        Action::GreaterDamage => "icons/potions/damage/greater-damage.png",

        Action::LesserDefence => "icons/potions/defence/lesser-defence.png",
        Action::MinorDefence => "icons/potions/defence/minor-defence.png",
        Action::Defence => "icons/potions/defence/defence.png",
        Action::MajorDefence => "icons/potions/defence/major-defence.png",
        Action::GreaterDefence => "icons/potions/defence/greater-defence.png",

        Action::LesserMagicDefence => "icons/potions/magic-defence/lesser-magic-defence.png",
        Action::MinorMagicDefence => "icons/potions/magic-defence/minor-magic-defence.png",
        Action::MagicDefence => "icons/potions/magic-defence/magic-defence.png",
        Action::MajorMagicDefence => "icons/potions/magic-defence/major-magic-defence.png",
        Action::GreaterMagicDefence => "icons/potions/magic-defence/greater-magic-defence.png",

        // Passive
        Action::Bandage => "icons/passive/bandage/bandage.png",
        Action::Meditate => "icons/passive/meditate/meditate.png",
        Action::Rest => "icons/passive/rest/rest.png",

        Action::None => ""
    }
}

pub fn get_portrait_from_level(character_type: &str ) -> &str {

    unsafe {
        match character_type {
            "warrior" => match PLAYER_ONE.level { 
                1..=19 => "portraits/players/warrior-1.png",
                20..=39 => "portraits/players/warrior-2.png",
                _ => "portraits/players/warrior-3.png",
            },
            "wizard" => match PLAYER_TWO.level { 
                1..=19 => "portraits/players/wizard-1.png",
                20..=39 => "portraits/players/wizard-2.png",
                _ => "portraits/players/wizard-3.png",
            },
            "healer" => match PLAYER_THREE.level { 
                1..=19 => "portraits/players/healer-1.png",
                20..=39 => "portraits/players/healer-2.png",
                _ => "portraits/players/healer-3.png",
            }
            _ => {
                println!("Error: get_portrait_from_level() was unable to match character_type, please investigate");
                "portraits/players/warrior-1"
            }
        }
    }
}

pub fn get_creature_portrait(creature: &Player ) -> String {

    let name: &str = creature_generator::get_sprite_name_from_player_name(creature.name.clone());

    let soul = creature_generator::convert_soul_type_to_string(creature.soul.clone());

    let portrait = "portraits/creatures/".to_owned() + soul.as_str() + "/" + name + ".png";

    portrait
}