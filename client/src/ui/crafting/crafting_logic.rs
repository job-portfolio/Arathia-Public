
use rand::Rng;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::character::Player;
use crate::load;
use crate::skills;
use crate::items;
use crate::items::Item;
use crate::items::ItemType;
use crate::constants::craft;

#[derive(Debug, Clone, Eq, PartialEq, Hash,)]
pub struct CraftingRequirements {
    
    pub item: Item,

    pub quantity: u32,

    pub cloth: u32,
    pub silk: u32,
    pub wood: u32,
    pub leather: u32,
    pub bronze: u32,
    pub iron: u32,
    pub gold: u32,
    pub dragonscale: u32,

    pub amethyst: u32,
    pub jasper: u32,
    pub lapis_lazuli: u32,
    pub obsidian: u32,
    pub peridot: u32,
    pub quartz: u32,
    pub sapphire: u32,
    pub tigers_eye: u32,

    pub bayleaf: u32,
    pub chickweed: u32,
    pub mugwort: u32,
    pub sage: u32,
    pub senna: u32,
    pub thistle: u32,
    pub willow: u32,
    pub yarrow: u32,

    pub aquatic: u32,
    pub beast: u32,
    pub dark: u32,
    pub demon: u32,
    pub dragon: u32,
    pub elemental: u32,
    pub humanoid: u32,
    pub undead: u32
}

impl Default for CraftingRequirements {
    fn default() -> CraftingRequirements {
        CraftingRequirements {
            
            item: Item::empty_item(),     // placeholder, fix.

            quantity: 1,

            cloth: 0,
            silk: 0,
            wood: 0,
            leather: 0,
            bronze: 0,
            iron: 0,
            gold: 0,
            dragonscale: 0,

            amethyst: 0,
            jasper: 0,
            lapis_lazuli: 0,
            obsidian: 0,
            peridot: 0,
            quartz: 0,
            sapphire: 0,
            tigers_eye: 0,

            bayleaf: 0,
            chickweed: 0,
            mugwort: 0,
            sage: 0,
            senna: 0,
            thistle: 0,
            willow: 0,
            yarrow: 0,

            aquatic: 0,
            beast: 0,
            dark: 0,
            demon: 0,
            dragon: 0,
            elemental: 0,
            humanoid: 0,
            undead: 0
        }
    }
}

impl CraftingRequirements {

    // item
    pub fn get_item(&self) -> Item {
        self.item.clone()
    }

    // materials
    pub fn get_cloth(&self) -> u32 {
        self.cloth
    }
    pub fn get_silk(&self) -> u32 {
        self.silk
    }
    pub fn get_wood(&self) -> u32 {
        self.wood
    }
    pub fn get_leather(&self) -> u32 {
        self.leather
    }
    pub fn get_bronze(&self) -> u32 {
        self.bronze
    }
    pub fn get_iron(&self) -> u32 {
        self.iron
    }
    pub fn get_gold(&self) -> u32 {
        self.gold
    }
    pub fn get_dragonscale(&self) -> u32 {
        self.dragonscale
    }

    // crystals
    pub fn get_amethyst(&self) -> u32 {
        self.amethyst
    }
    pub fn get_jasper(&self) -> u32 {
        self.jasper
    }
    pub fn get_lapis_lazuli(&self) -> u32 {
        self.lapis_lazuli
    }
    pub fn get_obsidian(&self) -> u32 {
        self.obsidian
    }
    pub fn get_peridot(&self) -> u32 {
        self.peridot
    }
    pub fn get_quartz(&self) -> u32 {
        self.quartz
    }
    pub fn get_sapphire(&self) -> u32 {
        self.sapphire
    }
    pub fn get_tigers_eye(&self) -> u32 {
        self.tigers_eye
    }

    // reagents
    pub fn get_bayleaf(&self) -> u32 {
        self.bayleaf
    }
    pub fn get_chickweed(&self) -> u32 {
        self.chickweed
    }
    pub fn get_mugwort(&self) -> u32 {
        self.mugwort
    }
    pub fn get_sage(&self) -> u32 {
        self.sage
    }
    pub fn get_senna(&self) -> u32 {
        self.senna
    }
    pub fn get_thistle(&self) -> u32 {
        self.thistle
    }
    pub fn get_willow(&self) -> u32 {
        self.willow
    }
    pub fn get_yarrow(&self) -> u32 {
        self.yarrow
    }

    // souls
    pub fn get_aquatic(&self) -> u32 {
        self.aquatic
    }
    pub fn get_beast(&self) -> u32 {
        self.beast
    }
    pub fn get_dark(&self) -> u32 {
        self.dark
    }
    pub fn get_demon(&self) -> u32 {
        self.demon
    }
    pub fn get_dragon(&self) -> u32 {
        self.dragon
    }
    pub fn get_elemental(&self) -> u32 {
        self.elemental
    }
    pub fn get_humanoid(&self) -> u32 {
        self.humanoid
    }
    pub fn get_undead(&self) -> u32 {
        self.undead
    }
}



pub fn get_crafting_requirements(item_name: &str) -> CraftingRequirements {

    match item_name {

        // spells
        "Lesser Anger" => return CraftingRequirements {obsidian: 1, item: load::load_item("../../assets/items/spells/anger/lesser-anger.json"),..Default::default()},
        "Minor Anger" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/anger/minor-anger.json"),..Default::default()},
        "Anger" => return CraftingRequirements {obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/spells/anger/anger.json"),..Default::default()},
        "Major Anger" => return CraftingRequirements {obsidian: 1, peridot: 1, quartz: 1, item: load::load_item("../../assets/items/spells/anger/major-anger.json"),..Default::default()},
        "Greater Anger" => return CraftingRequirements {obsidian: 1, peridot: 1, quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/anger/greater-anger.json"),..Default::default()},
        
        "Lesser Calm" => return CraftingRequirements {amethyst: 1, item: load::load_item("../../assets/items/spells/calm/lesser-calm.json"),..Default::default()},
        "Minor Calm" => return CraftingRequirements {amethyst: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/calm/minor-calm.json"),..Default::default()},
        "Calm" => return CraftingRequirements {amethyst: 1, lapis_lazuli: 1, peridot: 1, item: load::load_item("../../assets/items/spells/calm/calm.json"),..Default::default()},
        "Major Calm" => return CraftingRequirements {amethyst: 1, lapis_lazuli: 1, peridot: 1, item: load::load_item("../../assets/items/spells/calm/major-calm.json"),..Default::default()},
        "Greater Calm" => return CraftingRequirements {amethyst: 1, lapis_lazuli: 1, peridot: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/calm/greater-calm.json"),..Default::default()},
        
        "Lesser Clarify" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/spells/clarify/lesser-clarify.json"),..Default::default()},
        "Minor Clarify" => return CraftingRequirements {sapphire: 1, peridot: 1, item: load::load_item("../../assets/items/spells/clarify/minor-clarify.json"),..Default::default()},
        "Clarify" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/clarify/clarify.json"),..Default::default()},
        "Major Clarify" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/clarify/major-clarify.json"),..Default::default()},
        "Greater Clarify" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/clarify/greater-clarify.json"),..Default::default()},

        "Lesser Confuse" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/spells/confuse/lesser-confuse.json"),..Default::default()},
        "Minor Confuse" => return CraftingRequirements {sapphire: 1, peridot: 1, item: load::load_item("../../assets/items/spells/confuse/minor-confuse.json"),..Default::default()},
        "Confuse" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/confuse/confuse.json"),..Default::default()},
        "Major Confuse" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/confuse/major-confuse.json"),..Default::default()},
        "Greater Confuse" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/confuse/greater-confuse.json"),..Default::default()},
        
        "Lesser Cure" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/cure/lesser-cure.json"),..Default::default()},
        "Minor Cure" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/spells/cure/minor-cure.json"),..Default::default()},
        "Cure" => return CraftingRequirements {peridot: 1, quartz: 1, item: load::load_item("../../assets/items/spells/cure/cure.json"),..Default::default()},
        "Major Cure" => return CraftingRequirements {peridot: 1, quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/cure/major-cure.json"),..Default::default()},
        "Greater Cure" => return CraftingRequirements {peridot: 1, quartz: 1, sapphire: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/cure/greater-cure.json"),..Default::default()},
        
        "Lesser Dampen" => return CraftingRequirements {jasper: 1, item: load::load_item("../../assets/items/spells/dampen/lesser-dampen.json"),..Default::default()},
        "Minor Dampen" => return CraftingRequirements {lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/dampen/minor-dampen.json"),..Default::default()},
        "Dampen" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/dampen/dampen.json"),..Default::default()},
        "Major Dampen" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/dampen/major-dampen.json"),..Default::default()},
        "Greater Dampen" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/spells/dampen/greater-dampen.json"),..Default::default()},

        "Lesser Dry" => return CraftingRequirements {jasper: 1, item: load::load_item("../../assets/items/spells/dry/lesser-dry.json"),..Default::default()},
        "Minor Dry" => return CraftingRequirements {lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/dry/minor-dry.json"),..Default::default()},
        "Dry" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/dry/dry.json"),..Default::default()},
        "Major Dry" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/dry/major-dry.json"),..Default::default()},
        "Greater Dry" => return CraftingRequirements {jasper: 1, lapis_lazuli: 1, obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/spells/dry/greater-dry.json"),..Default::default()},
        
        "Fire Touch" => return CraftingRequirements {amethyst: 1, item: load::load_item("../../assets/items/spells/fire/fire-touch.json"),..Default::default()},
        "Fire Dart" => return CraftingRequirements {jasper: 1, item: load::load_item("../../assets/items/spells/fire/fire-dart.json"),..Default::default()},
        "Fire Channel" => return CraftingRequirements {amethyst: 1, jasper: 1, item: load::load_item("../../assets/items/spells/fire/fire-channel.json"),..Default::default()},
        "Fireball" => return CraftingRequirements {amethyst: 1, jasper: 1, item: load::load_item("../../assets/items/spells/fire/fireball.json"),..Default::default()},
        "Meteor" => return CraftingRequirements {amethyst: 1, jasper: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/fire/meteor.json"),..Default::default()},
        "Explosion" => return CraftingRequirements {amethyst: 1, jasper: 1, lapis_lazuli: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/fire/explosion.json"),..Default::default()},

        "Lesser Focus" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/focus/lesser-focus.json"),..Default::default()},
        "Minor Focus" => return CraftingRequirements {tigers_eye: 1, quartz: 1, item: load::load_item("../../assets/items/spells/focus/minor-focus.json"),..Default::default()},
        "Focus" => return CraftingRequirements {tigers_eye: 1, quartz: 1, item: load::load_item("../../assets/items/spells/focus/focus.json"),..Default::default()},
        "Major Focus" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/focus/major-focus.json"),..Default::default()},
        "Greater Focus" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, jasper: 1, item: load::load_item("../../assets/items/spells/forget/greater-forget.json"),..Default::default()},
        
        "Lesser Forget" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/forget/lesser-forget.json"),..Default::default()},
        "Minor Forget" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/forget/minor-forget.json"),..Default::default()},
        "Forget" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/forget/forget.json"),..Default::default()},
        "Major Forget" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/forget/major-forget.json"),..Default::default()},
        "Greater Forget" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, obsidian: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/forget/greater-forget.json"),..Default::default()},
        
        "Lesser Hate" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/spells/hate/lesser-hate.json"),..Default::default()},
        "Minor Hate" => return CraftingRequirements {quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/hate/minor-hate.json"),..Default::default()},
        "Hate" => return CraftingRequirements {quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/hate/hate.json"),..Default::default()},
        "Major Hate" => return CraftingRequirements {quartz: 1, sapphire: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/hate/major-hate.json"),..Default::default()},
        "Greater Hate" => return CraftingRequirements {quartz: 1, sapphire: 1, tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/hate/greater-hate.json"),..Default::default()},

        "Lesser Heal" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/heal/lesser-heal.json"),..Default::default()},
        "Minor Heal" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/spells/heal/minor-heal.json"),..Default::default()},
        "Heal" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/heal/heal.json"),..Default::default()},
        "Major Heal" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, quartz: 1, item: load::load_item("../../assets/items/spells/heal/major-heal.json"),..Default::default()},
        "Greater Heal" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, quartz: 1, peridot: 1, item: load::load_item("../../assets/items/spells/heal/greater-heal.json"),..Default::default()},

        "Lesser Kindness" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/spells/kindness/lesser-kindness.json"),..Default::default()},
        "Minor Kindness" => return CraftingRequirements {quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/kindness/minor-kindness.json"),..Default::default()},
        "Kindness" => return CraftingRequirements {quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/kindness/kindness.json"),..Default::default()},
        "Major Kindness" => return CraftingRequirements {quartz: 1, sapphire: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/kindness/major-kindness.json"),..Default::default()},
        "Greater Kindness" => return CraftingRequirements {quartz: 1, sapphire: 1, tigers_eye: 1, peridot: 1, item: load::load_item("../../assets/items/spells/kindness/greater-kindness.json"),..Default::default()},
        
        "Lesser Mesmerise" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/mesmerise/lesser-mesmerise.json"),..Default::default()},
        "Minor Mesmerise" => return CraftingRequirements {tigers_eye: 1, quartz: 1, item: load::load_item("../../assets/items/spells/mesmerise/minor-mesmerise.json"),..Default::default()},
        "Mesmerise" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/mesmerise/mesmerise.json"),..Default::default()},
        "Major Mesmerise" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/mesmerise/major-mesmerise.json"),..Default::default()},
        "Greater Mesmerise" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, jasper: 1, item: load::load_item("../../assets/items/spells/mesmerise/greater-mesmerise.json"),..Default::default()},
        
        "Lesser Mobility" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/mobility/lesser-mobility.json"),..Default::default()},
        "Minor Mobility" => return CraftingRequirements {tigers_eye: 1, quartz: 1, item: load::load_item("../../assets/items/spells/mobility/minor-mobility.json"),..Default::default()},
        "Mobility" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/mobility/mobility.json"),..Default::default()},
        "Major Mobility" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/mobility/major-mobility.json"),..Default::default()},
        "Greater Mobility" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, jasper: 1, item: load::load_item("../../assets/items/spells/mobility/greater-mobility.json"),..Default::default()},

        "Lesser Pacify" => return CraftingRequirements {obsidian: 1, item: load::load_item("../../assets/items/spells/pacify/lesser-pacify.json"),..Default::default()},
        "Minor Pacify" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/pacify/minor-pacify.json"),..Default::default()},
        "Pacify" => return CraftingRequirements {obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/spells/pacify/pacify.json"),..Default::default()},
        "Major Pacify" => return CraftingRequirements {obsidian: 1, peridot: 1, quartz: 1, item: load::load_item("../../assets/items/spells/pacify/major-pacify.json"),..Default::default()},
        "Greater Pacify" => return CraftingRequirements {obsidian: 1, peridot: 1, quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/pacify/greater-pacify.json"),..Default::default()},
        
        "Lesser Poison" => return CraftingRequirements {obsidian: 1, item: load::load_item("../../assets/items/spells/poison/lesser-poison.json"),..Default::default()},
        "Minor Poison" => return CraftingRequirements {lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/poison/minor-poison.json"),..Default::default()},
        "Poison" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/poison/poison.json"),..Default::default()},
        "Major Poison" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, jasper: 1, item: load::load_item("../../assets/items/spells/poison/major-poison.json"),..Default::default()},
        "Greater Poison" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, jasper: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/poison/greater-poison.json"),..Default::default()},
        
        "Lesser Recover" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/spells/recover/lesser-recover.json"),..Default::default()},
        "Minor Recover" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/recover/minor-recover.json"),..Default::default()},
        "Recover" => return CraftingRequirements {quartz: 1, peridot: 1, item: load::load_item("../../assets/items/spells/recover/recover.json"),..Default::default()},
        "Major Recover" => return CraftingRequirements {quartz: 1, peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/recover/major-recover.json"),..Default::default()},
        "Greater Recover" => return CraftingRequirements {quartz: 1, peridot: 1, obsidian: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/recover/greater-recover.json"),..Default::default()},
        
        "Lesser Reflection" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/reflection/lesser-reflection.json"),..Default::default()},
        "Minor Reflection" => return CraftingRequirements {peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/reflection/minor-reflection.json"),..Default::default()},
        "Reflection" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, item: load::load_item("../../assets/items/spells/reflection/reflection.json"),..Default::default()},
        "Major Reflection" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, jasper: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/reflection/major-reflection.json"),..Default::default()},
        "Greater Reflection" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, jasper: 1, sapphire: 1, amethyst: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/reflection/greater-reflection.json"),..Default::default()},
        
        "Lesser Remember" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/remember/lesser-remember.json"),..Default::default()},
        "Minor Remember" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/remember/minor-remember.json"),..Default::default()},
        "Remember" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/remember/remember.json"),..Default::default()},
        "Major Remember" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/remember/major-remember.json"),..Default::default()},
        "Greater Remember" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, obsidian: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/remember/greater-remember.json"),..Default::default()},

        "Lesser Resurrect" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/resurrect/lesser-resurrect.json"),..Default::default()},
        "Minor Resurrect" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/resurrect/minor-resurrect.json"),..Default::default()},
        "Resurrect" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, item: load::load_item("../../assets/items/spells/resurrect/resurrect.json"),..Default::default()},
        "Major Resurrect" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/resurrect/major-resurrect.json"),..Default::default()},
        "Greater Resurrect" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/spells/resurrect/greater-resurrect.json"),..Default::default()},
        
        "Lesser Root" => return CraftingRequirements {jasper: 1, item: load::load_item("../../assets/items/spells/root/lesser-root.json"),..Default::default()},
        "Minor Root" => return CraftingRequirements {jasper: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/root/minor-root.json"),..Default::default()},
        "Root" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, item: load::load_item("../../assets/items/spells/root/root.json"),..Default::default()},
        "Major Root" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, item: load::load_item("../../assets/items/spells/root/major-root.json"),..Default::default()},
        "Greater Root" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, tigers_eye: 1, item: load::load_item("../../assets/items/spells/root/greater-root.json"),..Default::default()},
        
        "Lesser Serum" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/serum/lesser-serum.json"),..Default::default()},
        "Minor Serum" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/serum/minor-serum.json"),..Default::default()},
        "Serum" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/serum/serum.json"),..Default::default()},
        "Major Serum" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, jasper: 1, item: load::load_item("../../assets/items/spells/serum/major-serum.json"),..Default::default()},
        "Greater Serum" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, jasper: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/serum/greater-serum.json"),..Default::default()},
        
        "Lesser Stun" => return CraftingRequirements {amethyst: 1, item: load::load_item("../../assets/items/spells/stun/lesser-stun.json"),..Default::default()},
        "Minor Stun" => return CraftingRequirements {amethyst: 1, jasper: 1, item: load::load_item("../../assets/items/spells/stun/minor-stun.json"),..Default::default()},
        "Stun" => return CraftingRequirements {amethyst: 1, jasper: 1, peridot: 1, item: load::load_item("../../assets/items/spells/stun/stun.json"),..Default::default()},
        "Major Stun" => return CraftingRequirements {amethyst: 1, jasper: 1, peridot: 1, item: load::load_item("../../assets/items/spells/stun/major-stun.json"),..Default::default()},
        "Greater Stun" => return CraftingRequirements {amethyst: 1, jasper: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/stun/greater-stun.json"),..Default::default()},

        "Lesser Pervade" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/spells/pervade/lesser-pervade.json"),..Default::default()},
        "Minor Pervade" => return CraftingRequirements {peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/spells/pervade/minor-pervade.json"),..Default::default()},
        "Pervade" => return CraftingRequirements {peridot: 1, obsidian: 1, quartz: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/pervade/pervade.json"),..Default::default()},
        "Major Pervade" => return CraftingRequirements {peridot: 1, obsidian: 1, quartz: 1, lapis_lazuli: 1, jasper: 1, sapphire: 1, item: load::load_item("../../assets/items/spells/pervade/major-pervade.json"),..Default::default()},
        "Greater Pervade" => return CraftingRequirements {peridot: 1, obsidian: 1, quartz: 1, lapis_lazuli: 1, jasper: 1, sapphire: 1, tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/pervade/greater-pervade.json"),..Default::default()},

        "Lesser Venom" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/spells/venom/lesser-venom.json"),..Default::default()},
        "Minor Venom" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/venom/minor-venom.json"),..Default::default()},
        "Venom" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, item: load::load_item("../../assets/items/spells/venom/venom.json"),..Default::default()},
        "Major Venom" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, jasper: 1, item: load::load_item("../../assets/items/spells/venom/major-venom.json"),..Default::default()},
        "Greater Venom" => return CraftingRequirements {tigers_eye: 1, amethyst: 1, jasper: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/spells/venom/greater-venom.json"),..Default::default()},

        // abilties
        "Lesser Bleed" => return CraftingRequirements {obsidian: 1, item: load::load_item("../../assets/items/abilities/bleed/lesser-bleed.json"),..Default::default()},
        "Minor Bleed" => return CraftingRequirements {lapis_lazuli: 1, item: load::load_item("../../assets/items/abilities/bleed/minor-bleed.json"),..Default::default()},
        "Bleed" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, jasper: 1, item: load::load_item("../../assets/items/abilities/bleed/bleed.json"),..Default::default()},
        "Major Bleed" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, jasper: 1, item: load::load_item("../../assets/items/abilities/bleed/major-bleed.json"),..Default::default()},
        "Greater Bleed" => return CraftingRequirements {obsidian: 1, lapis_lazuli: 1, jasper: 1, amethyst: 1, item: load::load_item("../../assets/items/abilities/bleed/greater-bleed.json"),..Default::default()},

        "Lesser Crush" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/abilities/crush/lesser-crush.json"),..Default::default()},
        "Minor Crush" => return CraftingRequirements {tigers_eye: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/crush/minor-crush.json"),..Default::default()},
        "Crush" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/crush/crush.json"),..Default::default()},
        "Major Crush" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/crush/major-crush.json"),..Default::default()},
        "Greater Crush" => return CraftingRequirements {tigers_eye: 1, quartz: 1, obsidian: 1, jasper: 1, item: load::load_item("../../assets/items/abilities/crush/greater-crush.json"),..Default::default()},

        "Lesser Exhaust" => return CraftingRequirements {tigers_eye: 1, item: load::load_item("../../assets/items/abilities/exhaust/lesser-exhaust.json"),..Default::default()},
        "Minor Exhaust" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/abilities/exhaust/minor-exhaust.json"),..Default::default()},
        "Exhaust" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, item: load::load_item("../../assets/items/abilities/exhaust/exhaust.json"),..Default::default()},
        "Major Exhaust" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/exhaust/major-exhaust.json"),..Default::default()},
        "Greater Exhaust" => return CraftingRequirements {tigers_eye: 1, sapphire: 1, quartz: 1, peridot: 1, item: load::load_item("../../assets/items/abilities/exhaust/greater-exhaust.json"),..Default::default()},

        "Lesser Flurry" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/abilities/flurry/lesser-flurry.json"),..Default::default()},
        "Minor Flurry" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/abilities/flurry/minor-flurry.json"),..Default::default()},
        "Flurry" => return CraftingRequirements {peridot: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/flurry/flurry.json"),..Default::default()},
        "Major Flurry" => return CraftingRequirements {peridot: 1, quartz: 1, sapphire: 1, item: load::load_item("../../assets/items/abilities/flurry/major-flurry.json"),..Default::default()},
        "Greater Flurry" => return CraftingRequirements {peridot: 1, quartz: 1, sapphire: 1, tigers_eye: 1, item: load::load_item("../../assets/items/abilities/flurry/greater-flurry.json"),..Default::default()},

        "Lesser Fury" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, item: load::load_item("../../assets/items/abilities/fury/lesser-fury.json"),..Default::default()},
        "Minor Fury" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, item: load::load_item("../../assets/items/abilities/fury/minor-fury.json"),..Default::default()},
        "Fury" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/fury/fury.json"),..Default::default()},
        "Major Fury" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/fury/major-fury.json"),..Default::default()},
        "Greater Fury" => return CraftingRequirements {amethyst: 1, tigers_eye: 1, jasper: 1, sapphire: 1, lapis_lazuli: 1, quartz: 1, obsidian: 1, peridot: 1, item: load::load_item("../../assets/items/abilities/fury/greater-fury.json"),..Default::default()},

        "Lesser Heavy Blow" => return CraftingRequirements {jasper: 1, item: load::load_item("../../assets/items/abilities/heavy-blow/lesser-heavy-blow.json"),..Default::default()},
        "Minor Heavy Blow" => return CraftingRequirements {jasper: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/heavy-blow/minor-heavy-blow.json"),..Default::default()},
        "Heavy Blow" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/heavy-blow/heavy-blow.json"),..Default::default()},
        "Major Heavy Blow" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/heavy-blow/major-heavy-blow.json"),..Default::default()},
        "Greater Heavy Blow" => return CraftingRequirements {jasper: 1, obsidian: 1, quartz: 1, tigers_eye: 1, item: load::load_item("../../assets/items/abilities/heavy-blow/greater-heavy-blow.json"),..Default::default()},

        "Lesser Interrupt" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/abilities/interrupt/lesser-interrupt.json"),..Default::default()},
        "Minor Interrupt" => return CraftingRequirements {peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/interrupt/minor-interrupt.json"),..Default::default()},
        "Interrupt" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/interrupt/interrupt.json"),..Default::default()},
        "Major Interrupt" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, jasper: 1, sapphire: 1, item: load::load_item("../../assets/items/abilities/interrupt/major-interrupt.json"),..Default::default()},
        "Greater Interrupt" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, jasper: 1, sapphire: 1, amethyst: 1, tigers_eye: 1, item: load::load_item("../../assets/items/abilities/interrupt/greater-interrupt.json"),..Default::default()},

        "Lesser Mana Drain" => return CraftingRequirements {quartz: 1, item: load::load_item("../../assets/items/abilities/mana-drain/lesser-mana-drain.json"),..Default::default()},
        "Minor Mana Drain" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/abilities/mana-drain/minor-mana-drain.json"),..Default::default()},
        "Mana Drain" => return CraftingRequirements {quartz: 1, peridot: 1, item: load::load_item("../../assets/items/abilities/mana-drain/mana-drain.json"),..Default::default()},
        "Major Mana Drain" => return CraftingRequirements {quartz: 1, peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/mana-drain/major-mana-drain.json"),..Default::default()},
        "Greater Mana Drain" => return CraftingRequirements {quartz: 1, peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/mana-drain/greater-mana-drain.json"),..Default::default()},

        "Lesser Protect" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/abilities/protect/lesser-protect.json"),..Default::default()},
        "Minor Protect" => return CraftingRequirements {sapphire: 1, peridot: 1, item: load::load_item("../../assets/items/abilities/protect/minor-protect.json"),..Default::default()},
        "Protect" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/abilities/protect/protect.json"),..Default::default()},
        "Major Protect" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/abilities/protect/major-protect.json"),..Default::default()},
        "Greater Protect" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, amethyst: 1, item: load::load_item("../../assets/items/abilities/protect/greater-protect.json"),..Default::default()},

        "Lesser Provoke" => return CraftingRequirements {sapphire: 1, item: load::load_item("../../assets/items/abilities/provoke/lesser-provoke.json"),..Default::default()},
        "Minor Provoke" => return CraftingRequirements {sapphire: 1, peridot: 1, item: load::load_item("../../assets/items/abilities/provoke/minor-provoke.json"),..Default::default()},
        "Provoke" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/abilities/provoke/provoke.json"),..Default::default()},
        "Major Provoke" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, item: load::load_item("../../assets/items/abilities/provoke/major-provoke.json"),..Default::default()},
        "Greater Provoke" => return CraftingRequirements {sapphire: 1, peridot: 1, lapis_lazuli: 1, amethyst: 1, item: load::load_item("../../assets/items/abilities/provoke/greater-provoke.json"),..Default::default()},

        "Lesser Slash" => return CraftingRequirements {peridot: 1, item: load::load_item("../../assets/items/abilities/slash/lesser-slash.json"),..Default::default()},
        "Minor Slash" => return CraftingRequirements {peridot: 1, obsidian: 1, item: load::load_item("../../assets/items/abilities/slash/minor-slash.json"),..Default::default()},
        "Slash" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, item: load::load_item("../../assets/items/abilities/slash/slash.json"),..Default::default()},
        "Major Slash" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, sapphire: 1, jasper: 1, item: load::load_item("../../assets/items/abilities/slash/major-slash.json"),..Default::default()},
        "Greater Slash" => return CraftingRequirements {peridot: 1, obsidian: 1, lapis_lazuli: 1, quartz: 1, sapphire: 1, jasper: 1, amethyst: 1, tigers_eye: 1, item: load::load_item("../../assets/items/abilities/slash/greater-slash.json"),..Default::default()},

        // swords
        "Wooden Sword" => return CraftingRequirements {cloth: 2, wood: 7, item: load::load_item("../../assets/items/attire/weapons/swords/wooden-sword.json"),..Default::default()},
        "Bronze Sword" => return CraftingRequirements {cloth: 2, wood: 1, leather: 2, bronze: 1, item: load::load_item("../../assets/items/attire/weapons/swords/bronze-sword.json"),..Default::default()},
        "Iron Sword" => return CraftingRequirements {wood: 1, leather: 5, silk: 2, bronze: 2, iron: 10, item: load::load_item("../../assets/items/attire/weapons/swords/iron-sword.json"),..Default::default()},
        "Gold Sword" => return CraftingRequirements {wood: 2, leather: 5, silk: 6, iron: 5, gold: 12, item: load::load_item("../../assets/items/attire/weapons/swords/gold-sword.json"),..Default::default()},
        "Dragonscale Sword" => return CraftingRequirements {wood: 3, leather: 5, silk: 18, iron: 3, gold: 5, dragonscale: 15, dragon: 1, item: load::load_item("../../assets/items/attire/weapons/swords/dragonscale-sword.json"),..Default::default()},
        
        // staffs
        "Wooden Staff" => return CraftingRequirements {cloth: 2, wood: 7, item: load::load_item("../../assets/items/attire/weapons/staffs/wooden-staff.json"),..Default::default()},
        "Bronze Staff" => return CraftingRequirements {cloth: 2, wood: 1, leather: 2, bronze: 1, item: load::load_item("../../assets/items/attire/weapons/staffs/bronze-staff.json"),..Default::default()},
        "Iron Staff" => return CraftingRequirements {wood: 1, leather: 5, silk: 2, bronze: 2, iron: 10, item: load::load_item("../../assets/items/attire/weapons/staffs/iron-staff.json"),..Default::default()},
        "Gold Staff" => return CraftingRequirements {wood: 2, leather: 5, silk: 6, iron: 5, gold: 12, item: load::load_item("../../assets/items/attire/weapons/staffs/gold-staff.json"),..Default::default()},
        "Dragonscale Staff" => return CraftingRequirements {wood: 3, leather: 5, silk: 18, iron: 3, gold: 5, dragonscale: 15, dragon: 1, item: load::load_item("../../assets/items/attire/weapons/staffs/dragonscale-staff.json"),..Default::default()},
        
        // shields
        "Wooden Shield" => return CraftingRequirements {cloth: 2, wood: 10, item: load::load_item("../../assets/items/attire/offhand/shields/wooden-shield.json"),..Default::default()},
        "Bronze Shield" => return CraftingRequirements {cloth: 2, wood: 1, leather: 6, bronze: 10, item: load::load_item("../../assets/items/attire/offhand/shields/bronze-shield.json"),..Default::default()},
        "Iron Shield" => return CraftingRequirements {wood: 2, leather: 12, silk: 6, bronze: 5, iron: 16, item: load::load_item("../../assets/items/attire/offhand/shields/iron-shield.json"),..Default::default()},
        "Gold Shield" => return CraftingRequirements {wood: 4, leather: 18, silk: 18, iron: 8, gold: 22, item: load::load_item("../../assets/items/attire/offhand/shields/gold-shield.json"),..Default::default()},
        "Dragonscale Shield" => return CraftingRequirements {wood: 8, leather: 24, silk: 54, iron: 5, gold: 8, dragonscale: 28, dragon: 1, item: load::load_item("../../assets/items/attire/offhand/shields/dragonscale-shield.json"),..Default::default()},
        
        // totems
        "Wooden Totem" => return CraftingRequirements {cloth: 2, wood: 10, item: load::load_item("../../assets/items/attire/offhand/totems/wooden-totem.json"),..Default::default()},
        "Bronze Totem" => return CraftingRequirements {cloth: 2, wood: 1, leather: 6, bronze: 10, item: load::load_item("../../assets/items/attire/offhand/totems/bronze-totem.json"),..Default::default()},
        "Iron Totem" => return CraftingRequirements {wood: 2, leather: 12, silk: 6, bronze: 5, iron: 16, item: load::load_item("../../assets/items/attire/offhand/totems/iron-totem.json"),..Default::default()},
        "Gold Totem" => return CraftingRequirements {wood: 4, leather: 18, silk: 18, iron: 8, gold: 22, item: load::load_item("../../assets/items/attire/offhand/totems/gold-totem.json"),..Default::default()},
        "Dragonscale Totem" => return CraftingRequirements {wood: 8, leather: 24, silk: 54, iron: 5, gold: 8, dragonscale: 28, dragon: 1, item: load::load_item("../../assets/items/attire/offhand/totems/dragonscale-totem.json"),..Default::default()},
        
        // axes
        "Wooden Axe" => return CraftingRequirements {cloth: 2, wood: 10, item: load::load_item("../../assets/items/attire/offhand/axes/wooden-axe.json"),..Default::default()},
        "Bronze Axe" => return CraftingRequirements {cloth: 2, wood: 1, leather: 6, bronze: 10, item: load::load_item("../../assets/items/attire/offhand/axes/bronze-axe.json"),..Default::default()},
        "Iron Axe" => return CraftingRequirements {wood: 2, leather: 12, silk: 6, bronze: 5, iron: 16, item: load::load_item("../../assets/items/attire/offhand/axes/iron-axe.json"),..Default::default()},
        "Gold Axe" => return CraftingRequirements {wood: 4, leather: 18, silk: 18, iron: 8, gold: 22, item: load::load_item("../../assets/items/attire/offhand/axes/gold-axe.json"),..Default::default()},
        "Dragonscale Axe" => return CraftingRequirements {wood: 8, leather: 24, silk: 54, iron: 5, gold: 8, dragonscale: 28, dragon: 1, item: load::load_item("../../assets/items/attire/offhand/axes/dragonscale-axe.json"),..Default::default()},

        // warrior armour
        "Ripped Belt" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-belt.json"),..Default::default()},
        "Ripped Gloves" => return CraftingRequirements {cloth: 5, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-gloves.json"),..Default::default()},
        "Ripped Helmet" => return CraftingRequirements {cloth: 7, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-helmet.json"),..Default::default()},
        "Ripped Leggings" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-leggings.json"),..Default::default()},
        "Ripped Necklace" => return CraftingRequirements {cloth: 3, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-necklace.json"),..Default::default()},
        "Ripped Ring" => return CraftingRequirements {cloth: 2, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-ring.json"),..Default::default()},
        "Ripped Boots" => return CraftingRequirements {cloth: 4, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-boots.json"),..Default::default()},
        "Ripped Trinket" => return CraftingRequirements {cloth: 3, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-trinket.json"),..Default::default()},
        "Ripped Tunic" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/warrior/ripped/ripped-tunic.json"),..Default::default()},
        
        "Leather Belt" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-belt.json"),..Default::default()},
        "Leather Gloves" => return CraftingRequirements {cloth: 1, leather: 5, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-gloves.json"),..Default::default()},
        "Leather Helmet" => return CraftingRequirements {cloth: 2, leather: 7, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-helmet.json"),..Default::default()},
        "Leather Leggings" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-leggings.json"),..Default::default()},
        "Leather Necklace" => return CraftingRequirements {cloth: 1, leather: 3, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-necklace.json"),..Default::default()},
        "Leather Ring" => return CraftingRequirements {cloth: 1, leather: 2, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-ring.json"),..Default::default()},
        "Leather Boots" => return CraftingRequirements {cloth: 2, leather: 4, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-boots.json"),..Default::default()},
        "Leather Trinket" => return CraftingRequirements {cloth: 1, leather: 3, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-trinket.json"),..Default::default()},
        "Leather Tunic" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/warrior/leather/leather-tunic.json"),..Default::default()},
        
        "Chainmail Belt" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-belt.json"),..Default::default()},
        "Chainmail Gloves" => return CraftingRequirements {silk: 1, bronze: 5, iron: 5,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-gloves.json"),..Default::default()},
        "Chainmail Helmet" => return CraftingRequirements {silk: 2, bronze: 7, iron: 7,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-helmet.json"),..Default::default()},
        "Chainmail Leggings" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-leggings.json"),..Default::default()},
        "Chainmail Necklace" => return CraftingRequirements {silk: 1, bronze: 3, iron: 3,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-necklace.json"),..Default::default()},
        "Chainmail Ring" => return CraftingRequirements {silk: 1, bronze: 2, iron: 2,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-ring.json"),..Default::default()},
        "Chainmail Boots" => return CraftingRequirements {silk: 2, bronze: 4, iron: 4,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-boots.json"),..Default::default()},
        "Chainmail Trinket" => return CraftingRequirements {silk: 1, bronze: 3, iron: 3,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-trinket.json"),..Default::default()},
        "Chainmail Tunic" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/warrior/chainmail/chainmail-tunic.json"),..Default::default()},
        
        "Plate Belt" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-belt.json"),..Default::default()},
        "Plate Gloves" => return CraftingRequirements {silk: 3, iron: 5, gold: 5, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-gloves.json"),..Default::default()},
        "Plate Helmet" => return CraftingRequirements {silk: 6, iron: 7, gold: 7, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-helmet.json"),..Default::default()},
        "Plate Leggings" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-leggings.json"),..Default::default()},
        "Plate Necklace" => return CraftingRequirements {silk: 3, iron: 3, gold: 3, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-necklace.json"),..Default::default()},
        "Plate Ring" => return CraftingRequirements {silk: 3, iron: 2, gold: 2, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-ring.json"),..Default::default()},
        "Plate Boots" => return CraftingRequirements {silk: 6, iron: 4, gold: 4, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-boots.json"),..Default::default()},
        "Plate Trinket" => return CraftingRequirements {silk: 3, iron: 3, gold: 3, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-trinket.json"),..Default::default()},
        "Plate Tunic" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/warrior/plate/plate-tunic.json"),..Default::default()},
        
        "Dragonscale Belt" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-belt.json"),..Default::default()},
        "Dragonscale Gloves" => return CraftingRequirements {silk: 9, gold: 5, dragonscale: 5, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-gloves.json"),..Default::default()},
        "Dragonscale Helmet" => return CraftingRequirements {silk: 18, gold: 7, dragonscale: 7, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-helmet.json"),..Default::default()},
        "Dragonscale Leggings" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-leggings.json"),..Default::default()},
        "Dragonscale Necklace" => return CraftingRequirements {silk: 9, gold: 3, dragonscale: 3, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-necklace.json"),..Default::default()},
        "Dragonscale Ring" => return CraftingRequirements {silk: 9, gold: 2, dragonscale: 2, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-ring.json"),..Default::default()},
        "Dragonscale Boots" => return CraftingRequirements {silk: 18, gold: 4, dragonscale: 4, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-boots.json"),..Default::default()},
        "Dragonscale Trinket" => return CraftingRequirements {silk: 9, gold: 3, dragonscale: 3, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-trinket.json"),..Default::default()},
        "Dragonscale Tunic" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/warrior/dragonscale/dragonscale-tunic.json"),..Default::default()},
        
        // caster armour
        "Cloth Belt" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-belt.json"),..Default::default()},
        "Cloth Gloves" => return CraftingRequirements {cloth: 5, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-gloves.json"),..Default::default()},
        "Cloth Helmet" => return CraftingRequirements {cloth: 7, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-helmet.json"),..Default::default()},
        "Cloth Leggings" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-leggings.json"),..Default::default()},
        "Cloth Necklace" => return CraftingRequirements {cloth: 3, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-necklace.json"),..Default::default()},
        "Cloth Ring" => return CraftingRequirements {cloth: 2, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-ring.json"),..Default::default()},
        "Cloth Boots" => return CraftingRequirements {cloth: 4, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-boots.json"),..Default::default()},
        "Cloth Trinket" => return CraftingRequirements {cloth: 3, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-trinket.json"),..Default::default()},
        "Cloth Tunic" => return CraftingRequirements {cloth: 10, item: load::load_item("../../assets/items/attire/armour/caster/cloth/cloth-tunic.json"),..Default::default()},
        
        "Satin Belt" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-belt.json"),..Default::default()},
        "Satin Gloves" => return CraftingRequirements {cloth: 1, leather: 5, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-gloves.json"),..Default::default()},
        "Satin Helmet" => return CraftingRequirements {cloth: 2, leather: 7, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-helmet.json"),..Default::default()},
        "Satin Leggings" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-leggings.json"),..Default::default()},
        "Satin Necklace" => return CraftingRequirements {cloth: 1, leather: 3, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-necklace.json"),..Default::default()},
        "Satin Ring" => return CraftingRequirements {cloth: 1, leather: 2, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-ring.json"),..Default::default()},
        "Satin Boots" => return CraftingRequirements {cloth: 2, leather: 4, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-boots.json"),..Default::default()},
        "Satin Trinket" => return CraftingRequirements {cloth: 1, leather: 3, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-trinket.json"),..Default::default()},
        "Satin Tunic" => return CraftingRequirements {cloth: 3, leather: 10, item: load::load_item("../../assets/items/attire/armour/caster/satin/satin-tunic.json"),..Default::default()},
        
        "Silk Belt" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-belt.json"),..Default::default()},
        "Silk Gloves" => return CraftingRequirements {silk: 1, bronze: 5, iron: 5,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-gloves.json"),..Default::default()},
        "Silk Helmet" => return CraftingRequirements {silk: 2, bronze: 7, iron: 7,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-helmet.json"),..Default::default()},
        "Silk Leggings" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-leggings.json"),..Default::default()},
        "Silk Necklace" => return CraftingRequirements {silk: 1, bronze: 3, iron: 3,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-necklace.json"),..Default::default()},
        "Silk Ring" => return CraftingRequirements {silk: 1, bronze: 2, iron: 2,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-ring.json"),..Default::default()},
        "Silk Boots" => return CraftingRequirements {silk: 2, bronze: 4, iron: 4,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-boots.json"),..Default::default()},
        "Silk Trinket" => return CraftingRequirements {silk: 1, bronze: 3, iron: 3,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-trinket.json"),..Default::default()},
        "Silk Tunic" => return CraftingRequirements {silk: 3, bronze: 10, iron: 10,item: load::load_item("../../assets/items/attire/armour/caster/silk/silk-tunic.json"),..Default::default()},
        
        "Feather Belt" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-belt.json"),..Default::default()},
        "Feather Gloves" => return CraftingRequirements {silk: 3, iron: 5, gold: 5, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-gloves.json"),..Default::default()},
        "Feather Helmet" => return CraftingRequirements {silk: 6, iron: 7, gold: 7, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-helmet.json"),..Default::default()},
        "Feather Leggings" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-leggings.json"),..Default::default()},
        "Feather Necklace" => return CraftingRequirements {silk: 3, iron: 3, gold: 3, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-necklace.json"),..Default::default()},
        "Feather Ring" => return CraftingRequirements {silk: 3, iron: 2, gold: 2, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-ring.json"),..Default::default()},
        "Feather Boots" => return CraftingRequirements {silk: 6, iron: 4, gold: 4, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-boots.json"),..Default::default()},
        "Feather Trinket" => return CraftingRequirements {silk: 3, iron: 3, gold: 3, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-trinket.json"),..Default::default()},
        "Feather Tunic" => return CraftingRequirements {silk: 9, iron: 10, gold: 10, item: load::load_item("../../assets/items/attire/armour/caster/feather/feather-tunic.json"),..Default::default()},
        
        "Dragonskin Belt" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-belt.json"),..Default::default()},
        "Dragonskin Gloves" => return CraftingRequirements {silk: 9, gold: 5, dragonscale: 5, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-gloves.json"),..Default::default()},
        "Dragonskin Helmet" => return CraftingRequirements {silk: 18, gold: 7, dragonscale: 7, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-helmet.json"),..Default::default()},
        "Dragonskin Leggings" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-leggings.json"),..Default::default()},
        "Dragonskin Necklace" => return CraftingRequirements {silk: 9, gold: 3, dragonscale: 3, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-necklace.json"),..Default::default()},
        "Dragonskin Ring" => return CraftingRequirements {silk: 9, gold: 2, dragonscale: 2, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-ring.json"),..Default::default()},
        "Dragonskin Boots" => return CraftingRequirements {silk: 18, gold: 4, dragonscale: 4, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-boots.json"),..Default::default()},
        "Dragonskin Trinket" => return CraftingRequirements {silk: 9, gold: 3, dragonscale: 3, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-trinket.json"),..Default::default()},
        "Dragonskin Tunic" => return CraftingRequirements {silk: 27, gold: 10, dragonscale: 10, dragon: 1, item: load::load_item("../../assets/items/attire/armour/caster/dragonskin/dragonskin-tunic.json"),..Default::default()},
        

        // enemies
        "001 Tablet" => return CraftingRequirements {undead: 6, item: load::load_item("../../assets/items/summons/001.json"),..Default::default()},
        "002 Tablet" => return CraftingRequirements {undead: 18, beast: 7, item: load::load_item("../../assets/items/summons/002.json"),..Default::default()},
        "003 Tablet" => return CraftingRequirements {undead: 54, beast: 21, humanoid: 8, item: load::load_item("../../assets/items/summons/003.json"),..Default::default()},
        "004 Tablet" => return CraftingRequirements {undead: 162, beast: 63, humanoid: 24, elemental: 9, item: load::load_item("../../assets/items/summons/004.json"),..Default::default()},
        "005 Tablet" => return CraftingRequirements {undead: 486, beast: 189, humanoid: 72, elemental: 27, aquatic: 10, item: load::load_item("../../assets/items/summons/005.json"),..Default::default()},
        "006 Tablet" => return CraftingRequirements {undead: 1458, beast: 567, humanoid: 216, elemental: 81, aquatic: 30, demon: 11, item: load::load_item("../../assets/items/summons/006.json"),..Default::default()},
        "007 Tablet" => return CraftingRequirements {undead: 4374, beast: 1701, humanoid: 648, elemental: 243, aquatic: 90, demon: 33, dark: 12, item: load::load_item("../../assets/items/summons/007.json"),..Default::default()},
        "008 Tablet" => return CraftingRequirements {undead: 13122, beast: 5103, humanoid: 1944, elemental: 729, aquatic: 270, demon: 99, dark: 36, dragon: 13, item: load::load_item("../../assets/items/summons/008.json"),..Default::default()},

        // potions
        "Lesser Damage" => return CraftingRequirements {senna: 1, item: load::load_item("../../assets/items/potions/damage/lesser-damage.json"),..Default::default()},
        "Minor Damage" => return CraftingRequirements {senna: 1, yarrow: 1, item: load::load_item("../../assets/items/potions/damage/minor-damage.json"),..Default::default()},
        "Damage" => return CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, item: load::load_item("../../assets/items/potions/damage/damage.json"),..Default::default()},
        "Major Damage" => return CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, item: load::load_item("../../assets/items/potions/damage/major-damage.json"),..Default::default()},
        "Greater Damage" => return CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, item: load::load_item("../../assets/items/potions/damage/greater-damage.json"),..Default::default()},
        
        "Lesser Defence" => return CraftingRequirements {willow: 1, item: load::load_item("../../assets/items/potions/defence/lesser-defence.json"),..Default::default()},
        "Minor Defence" => return CraftingRequirements {willow: 1, sage: 1, item: load::load_item("../../assets/items/potions/defence/minor-defence.json"),..Default::default()},
        "Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, item: load::load_item("../../assets/items/potions/defence/defence.json"),..Default::default()},
        "Major Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, item: load::load_item("../../assets/items/potions/defence/major-defence.json"),..Default::default()},
        "Greater Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, mugwort: 1, item: load::load_item("../../assets/items/potions/defence/greater-defence.json"),..Default::default()},
        
        "Lesser Health" => return CraftingRequirements {chickweed: 1, item: load::load_item("../../assets/items/potions/health/lesser-health.json"),..Default::default()},
        "Minor Health" => return CraftingRequirements {chickweed: 1, mugwort: 1, item: load::load_item("../../assets/items/potions/health/minor-health.json"),..Default::default()},
        "Health" => return CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, item: load::load_item("../../assets/items/potions/health/health.json"),..Default::default()},
        "Major Health" => return CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, willow: 1, item: load::load_item("../../assets/items/potions/health/major-health.json"),..Default::default()},
        "Greater Health" => return CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, willow: 1, sage: 1, item: load::load_item("../../assets/items/potions/health/greater-health.json"),..Default::default()},
        
        "Lesser Magic Defence" => return CraftingRequirements {willow: 1, amethyst: 1, item: load::load_item("../../assets/items/potions/magic-defence/lesser-magic-defence.json"),..Default::default()},
        "Minor Magic Defence" => return CraftingRequirements {willow: 1, sage: 1, item: load::load_item("../../assets/items/potions/magic-defence/minor-magic-defence.json"),..Default::default()},
        "Magic Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, item: load::load_item("../../assets/items/potions/magic-defence/magic-defence.json"),..Default::default()},
        "Major Magic Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, item: load::load_item("../../assets/items/potions/magic-defence/major-magic-defence.json"),..Default::default()},
        "Greater Magic Defence" => return CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, mugwort: 1, item: load::load_item("../../assets/items/potions/magic-defence/greater-magic-defence.json"),..Default::default()},
        
        "Lesser Mana" => return CraftingRequirements {willow: 1, item: load::load_item("../../assets/items/potions/mana/lesser-mana.json"),..Default::default()},
        "Minor Mana" => return CraftingRequirements {willow: 1, sage: 1, item: load::load_item("../../assets/items/potions/mana/minor-mana.json"),..Default::default()},
        "Mana" => return CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, item: load::load_item("../../assets/items/potions/mana/mana.json"),..Default::default()},
        "Major Mana" => return CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, yarrow: 1, item: load::load_item("../../assets/items/potions/mana/major-mana.json"),..Default::default()},
        "Greater Mana" => return CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, yarrow: 1, senna: 1, item: load::load_item("../../assets/items/potions/mana/greater-mana.json"),..Default::default()},
        
        "Lesser Stamina" => return CraftingRequirements {sage: 1, item: load::load_item("../../assets/items/potions/stamina/lesser-stamina.json"),..Default::default()},
        "Minor Stamina" => return CraftingRequirements {sage: 1, willow: 1, item: load::load_item("../../assets/items/potions/stamina/minor-stamina.json"),..Default::default()},
        "Stamina" => return CraftingRequirements {sage: 1, willow: 1, thistle: 1, item: load::load_item("../../assets/items/potions/stamina/stamina.json"),..Default::default()},
        "Major Stamina" => return CraftingRequirements {sage: 1, willow: 1, thistle: 1, mugwort: 1, item: load::load_item("../../assets/items/potions/stamina/major-stamina.json"),..Default::default()},
        "Greater Stamina" => return CraftingRequirements {sage: 1, willow: 1, thistle: 1, mugwort: 1, chickweed: 1, item: load::load_item("../../assets/items/potions/stamina/greater-stamina.json"),..Default::default()},

        _ => return CraftingRequirements {item: load::load_item("../../assets/items/empty.json"),..Default::default()}
    };
}



fn apply_craft_bonus(mut item: Item, player: &Player) -> Item {

    let tier = items::get_item_tier(&item);

    let craft_bonus = match player.enhanced_stats.blacksmithing {
        1..=100 => 1 * tier,
        101..=200 => 2 * tier,
        201..=300 => 3 * tier,
        301..=400 => 4 * tier,
        401..=500 => 5 * tier,
        501..=600 => 6 * tier,
        601..=700 => 7 * tier,
        701..=800 => 8 * tier,
        801..=900 => 9 * tier,
        901..=1000 => 10 * tier,
        _ => 11 * tier
    };

    item.health += rand::thread_rng().gen_range(0..=craft_bonus);
    item.mana += rand::thread_rng().gen_range(0..=craft_bonus);
    item.stamina += rand::thread_rng().gen_range(0..=craft_bonus);

    item.physical_attack += rand::thread_rng().gen_range(0..=craft_bonus);
    item.physical_defence += rand::thread_rng().gen_range(0..=craft_bonus);
    item.magical_attack += rand::thread_rng().gen_range(0..=craft_bonus);
    item.magical_defence += rand::thread_rng().gen_range(0..=craft_bonus);
    item.resist += rand::thread_rng().gen_range(0..=craft_bonus as u16);

    item.vitality += rand::thread_rng().gen_range(0..=craft_bonus);
    item.wisdom += rand::thread_rng().gen_range(0..=craft_bonus);
    item.endurance += rand::thread_rng().gen_range(0..=craft_bonus);

    item.accuracy += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    item.magery += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    item.evasion += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    
    item.blacksmithing += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    item.alchemy += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    item.spellcrafting += rand::thread_rng().gen_range(0..=craft_bonus as u16);
    item.runecarving += rand::thread_rng().gen_range(0..=craft_bonus as u16);

    item
}


pub fn craft_ui(player: &mut Player, mut inventory: Inventory, mut required: CraftingRequirements ) -> (bool, String, String) {

    let mut notification_boolean: bool = false;
    let mut notification_title: String = String::new();
    let mut notification_message: String = String::new();

    // check sufficient resources
    if inventory.check_sufficient_resources(required.clone()) {

        let crafting_skill_requirement = craft::get_crafting_skill_requirement(&required.item);


        // check for minimum crafting skill requirement
        let player_meets_minimum_crafting_requirement = craft::check_for_minimum_skill_requirement(player.enhanced_stats.blacksmithing as u32, crafting_skill_requirement);

        if !player_meets_minimum_crafting_requirement {

            notification_message = format!("{} does not meet the minimum crafting requirements to craft {}. Player skill: {} | Required skill:{}.", player.name, required.item.name, player.enhanced_stats.blacksmithing, crafting_skill_requirement);
            notification_title = format!("{}","Craft was unsuccessful");
            
            return (false, notification_title, notification_message)
        }

        // attempt to craft the item
        let craft_is_successful = craft::check_craft_successful(player.enhanced_stats.blacksmithing as u32, crafting_skill_requirement);

        if !craft_is_successful {

            notification_message = format!("{} failed to craft {}.", player.name, required.item.name);
            notification_title = format!("{}","Craft was unsuccessful");

            inventory.consume_resources(required);

            skills::reward_crafting_skill_ui(player);

            return (false, notification_title, notification_message)
        }

        notification_message = format!("Crafted: {}", required.item.name);
        notification_title = format!("Craft was successful!");
        notification_boolean = true;

        // modify the stats of item relative to crafting skill. Only valid for weapons, armour and offhand. 
        if required.item.item_type == ItemType::Weapon || required.item.item_type == ItemType::Armour || required.item.item_type == ItemType::Offhand {
            required.item = items::stat_modification(required.item);
            required.item = apply_craft_bonus(required.item, &player);
        }

        inventory.insert_item(required.item.clone());
        inventory.consume_resources(required);

        skills::reward_crafting_skill_ui(player);

    }
    (notification_boolean, notification_title, notification_message)
}


pub fn apply_dismantle_conversion(mut crafting_requirements: CraftingRequirements) -> CraftingRequirements {

    // the resources returned from dismantle are 1/3 of the resources used to craft the item 
    crafting_requirements.cloth /= 3;
    crafting_requirements.silk /= 3;
    crafting_requirements.wood /= 3;
    crafting_requirements.leather /= 3;
    crafting_requirements.bronze /= 3;
    crafting_requirements.iron /= 3;
    crafting_requirements.gold /= 3;
    crafting_requirements.dragonscale /= 3;

    crafting_requirements.amethyst /= 3;
    crafting_requirements.jasper /= 3;
    crafting_requirements.lapis_lazuli /= 3;
    crafting_requirements.obsidian /= 3;
    crafting_requirements.peridot /= 3;
    crafting_requirements.quartz /= 3;
    crafting_requirements.sapphire /= 3;
    crafting_requirements.tigers_eye /= 3;

    crafting_requirements.bayleaf /= 3;
    crafting_requirements.chickweed /= 3;
    crafting_requirements.mugwort /= 3;
    crafting_requirements.sage /= 3;
    crafting_requirements.senna /= 3;
    crafting_requirements.thistle /= 3;
    crafting_requirements.willow /= 3;
    crafting_requirements.yarrow /= 3;

    crafting_requirements.undead /= 3;
    crafting_requirements.beast /= 3;
    crafting_requirements.humanoid /= 3;
    crafting_requirements.elemental /= 3;
    crafting_requirements.aquatic /= 3;
    crafting_requirements.demon /= 3;
    crafting_requirements.dark /= 3;
    crafting_requirements.dragon /= 3;

    crafting_requirements
}

pub fn dismantle_item_ui(player: &mut Player, mut inventory: Inventory, inventory_reference: u32) -> (bool, String, String) {

    let item_name = inventory.get_item(inventory_reference).unwrap().name.as_str();

    let notification_message = format!("{} has been dismantled", item_name);

    let dismantled_resources = get_crafting_requirements(item_name);

    let invent = inventory.clone();

    // the resources returned from dismantle are 1/3 of the resources used to craft the item 
    inventory.set_cloth( invent.get_cloth() + ( dismantled_resources.cloth /3 ) );
    inventory.set_silk( invent.get_silk() + ( dismantled_resources.silk /3 ) );
    inventory.set_wood( invent.get_wood() + ( dismantled_resources.wood /3 ) );
    inventory.set_leather( invent.get_leather() + ( dismantled_resources.leather /3 ) );
    inventory.set_bronze( invent.get_bronze() + ( dismantled_resources.bronze /3 ) );
    inventory.set_iron( invent.get_iron() + ( dismantled_resources.iron /3 ) );
    inventory.set_gold( invent.get_gold() + ( dismantled_resources.gold /3 ) );
    inventory.set_dragonscale( invent.get_dragonscale() + ( dismantled_resources.dragonscale /3 ) );

    inventory.set_amethyst( invent.get_amethyst() + ( dismantled_resources.amethyst /3 ) );
    inventory.set_jasper( invent.get_jasper() + ( dismantled_resources.jasper /3 ) );
    inventory.set_lapis_lazuli( invent.get_lapis_lazuli() + ( dismantled_resources.lapis_lazuli /3 ) );
    inventory.set_obsidian( invent.get_obsidian() + ( dismantled_resources.obsidian /3 ) );
    inventory.set_peridot( invent.get_peridot() + ( dismantled_resources.peridot /3 ) );
    inventory.set_quartz( invent.get_quartz() + ( dismantled_resources.quartz /3 ) );
    inventory.set_sapphire( invent.get_sapphire() + ( dismantled_resources.sapphire /3 ) );
    inventory.set_tigers_eye( invent.get_tigers_eye() + ( dismantled_resources.tigers_eye /3 ) );

    inventory.set_bayleaf( invent.get_cloth() + ( dismantled_resources.cloth /3 ) );
    inventory.set_chickweed( invent.get_chickweed() + ( dismantled_resources.chickweed /3 ) );
    inventory.set_mugwort( invent.get_mugwort() + ( dismantled_resources.mugwort /3 ) );
    inventory.set_sage( invent.get_sage() + ( dismantled_resources.sage /3 ) );
    inventory.set_senna( invent.get_senna() + ( dismantled_resources.senna /3 ) );
    inventory.set_thistle( invent.get_thistle() + ( dismantled_resources.thistle /3 ) );
    inventory.set_willow( invent.get_willow() + ( dismantled_resources.willow /3 ) );
    inventory.set_yarrow( invent.get_yarrow() + ( dismantled_resources.yarrow /3 ) );

    inventory.set_undead( invent.get_undead() + ( dismantled_resources.undead /3 ) );
    inventory.set_beast( invent.get_beast() + ( dismantled_resources.beast /3 ) );
    inventory.set_humanoid( invent.get_humanoid() + ( dismantled_resources.humanoid /3 ) );
    inventory.set_elemental( invent.get_elemental() + ( dismantled_resources.elemental /3 ) );
    inventory.set_aquatic( invent.get_aquatic() + ( dismantled_resources.aquatic /3 ) );
    inventory.set_demon( invent.get_demon() + ( dismantled_resources.demon /3 ) );
    inventory.set_dark( invent.get_dark() + ( dismantled_resources.dark /3 ) );
    inventory.set_dragon( invent.get_dragon() + ( dismantled_resources.dragon /3 ) );

    inventory.remove_item(inventory_reference);
    inventory.save_inventory();

    skills::reward_crafting_skill_ui(player);


    let notification_boolean: bool = true;
    let notification_title = format!("Dismantle successful!");

    (notification_boolean, notification_title, notification_message)

}

// Restrict the scrolls and runes that can be applied to different pieces of armour and weapons
//      - Weapons can be enchanted with Poison, Fire, Bleed, Mana Drain or Exhaust
//      - Shield > heal/recovery
//      - Armour cannot be enchanted yet.
fn check_enchant_is_valid(item: &Item, scroll: &Item) -> bool {

    let enchant_is_allowed = match item.item_type {

       ItemType::Weapon => {
            if scroll.name == "Fire Touch"
                || scroll.name == "Fire Dart"
                || scroll.name == "Fire Channel"
                || scroll.name == "Fire Fireball"
                || scroll.name == "Meteor"
                || scroll.name == "Explosion"

                || scroll.name == "Lesser Poison"
                || scroll.name == "Minor Poison"
                || scroll.name == "Poison"
                || scroll.name == "Major Poison"
                || scroll.name == "Greater Poison"

                || scroll.name == "Lesser Bleed"
                || scroll.name == "Minor Bleed"
                || scroll.name == "Bleed"
                || scroll.name == "Major Bleed"
                || scroll.name == "Greater Bleed"

                || scroll.name == "Lesser Exhaust"
                || scroll.name == "Minor Exhaust"
                || scroll.name == "Exhaust"
                || scroll.name == "Major Exhaust"
                || scroll.name == "Greater Exhaust"

                || scroll.name == "Lesser Mana Drain"
                || scroll.name == "Minor Mana Drain"
                || scroll.name == "Mana Drain"
                || scroll.name == "Major Mana Drain"
                || scroll.name == "Greater Mana Drain"
                {
                    true
                } else {
                    false
                }
        },
        ItemType::Offhand => {
            if scroll.name == "Lesser Heal"
                || scroll.name == "Minor Heal"
                || scroll.name == "Heal"
                || scroll.name == "Major Heal"
                || scroll.name == "Greater Heal"

                || scroll.name == "Lesser Recovery"
                || scroll.name == "Minor Recovery"
                || scroll.name == "Recovery"
                || scroll.name == "Major Recovery"
                || scroll.name == "Greater Recovery"
                {
                    true
                } else {
                    false
                }
        },
        _ => false
    };

    // let enchant_is_allowed = match item.slot.as_str() {

    //     "right_hand" => {
    //         if scroll.name == "Fire Touch"
    //             || scroll.name == "Fire Dart"
    //             || scroll.name == "Fire Channel"
    //             || scroll.name == "Fire Fireball"
    //             || scroll.name == "Meteor"
    //             || scroll.name == "Explosion"

    //             || scroll.name == "Lesser Poison"
    //             || scroll.name == "Minor Poison"
    //             || scroll.name == "Poison"
    //             || scroll.name == "Major Poison"
    //             || scroll.name == "Greater Poison"

    //             || scroll.name == "Lesser Bleed"
    //             || scroll.name == "Minor Bleed"
    //             || scroll.name == "Bleed"
    //             || scroll.name == "Major Bleed"
    //             || scroll.name == "Greater Bleed"

    //             || scroll.name == "Lesser Exhaust"
    //             || scroll.name == "Minor Exhaust"
    //             || scroll.name == "Exhaust"
    //             || scroll.name == "Major Exhaust"
    //             || scroll.name == "Greater Exhaust"

    //             || scroll.name == "Lesser Mana Drain"
    //             || scroll.name == "Minor Mana Drain"
    //             || scroll.name == "Mana Drain"
    //             || scroll.name == "Major Mana Drain"
    //             || scroll.name == "Greater Mana Drain"
    //             {
    //                 true
    //             } else {
    //                 false
    //             }
    //     },
    //     "left_hand" => {
    //         if scroll.name == "Lesser Heal"
    //             || scroll.name == "Minor Heal"
    //             || scroll.name == "Heal"
    //             || scroll.name == "Major Heal"
    //             || scroll.name == "Greater Heal"

    //             || scroll.name == "Lesser Recovery"
    //             || scroll.name == "Minor Recovery"
    //             || scroll.name == "Recovery"
    //             || scroll.name == "Major Recovery"
    //             || scroll.name == "Greater Recovery"
    //             {
    //                 true
    //             } else {
    //                 false
    //             }
    //     },
    //     _ => false
    // };

    enchant_is_allowed
}

pub fn enchant_item_ui(player: &mut Player, item_reference: u32, scroll_reference: u32 ) -> (bool, String, String) {

    let mut inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

    let mut item = inventory.get_item(item_reference).unwrap().clone();
    let scroll = inventory.get_item(scroll_reference).unwrap().clone();

    // Restrict the scrolls and runes that can be applied to different pieces of armour and weapons
    let enchant_is_allowed: bool = check_enchant_is_valid(&item, &scroll);

    if enchant_is_allowed {

        item.proc = scroll.name.clone();

        inventory.remove_item(item_reference);
        inventory.remove_item(scroll_reference);
        inventory.insert_item(item.clone());
        inventory.save_inventory();

        skills::reward_crafting_skill_ui(player);

        // notification window
        let notification_boolean = true;
        let notification_title = format!("Enchant successful!");
        let notification_message = format!("{} applied to {}", scroll.name, item.name);

        return (notification_boolean, notification_title, notification_message)
        
    } else {

        let notification_boolean: bool = false;
        let notification_title = format!("Enchant unsuccessful");
        let notification_message = format!("You cannot enchant {} with {}", item.name, scroll.name);
        
        return (notification_boolean, notification_title, notification_message)
    }    
}

// pub fn disenchant_item(inventory: std::sync::MutexGuard<Inventory>) {

// }