use crate::ui::crafting::crafting_logic::CraftingRequirements;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::Action;


pub fn consume_reagents(reagents: CraftingRequirements, mut inventory: std::sync::MutexGuard<Inventory>) -> bool {

    let have_sufficient_reagents = inventory.check_sufficient_resources(reagents.clone());

    let invent: Inventory = inventory.clone();

    if have_sufficient_reagents {
        
        inventory.set_bayleaf( invent.get_bayleaf() - reagents.get_bayleaf() );
        inventory.set_chickweed( invent.get_chickweed() - reagents.get_chickweed() );
        inventory.set_mugwort( invent.get_mugwort() - reagents.get_mugwort() );
        inventory.set_sage( invent.get_sage() - reagents.get_sage() );
        inventory.set_senna( invent.get_senna() - reagents.get_senna() );
        inventory.set_thistle( invent.get_thistle() - reagents.get_thistle() );
        inventory.set_willow( invent.get_willow() - reagents.get_willow() );
        inventory.set_yarrow( invent.get_yarrow() - reagents.get_yarrow() );

        inventory.save_inventory();

        false
    } else {
        true
    }
}

pub fn get_reagent_requirements(action: &Action) -> CraftingRequirements {

    match action {

        // Abilities
        Action::LesserFury => CraftingRequirements {senna: 1, chickweed: 1, ..Default::default()},
        Action::MinorFury => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, ..Default::default()},
        Action::Fury => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, ..Default::default()},
        Action::MajorFury => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::GreaterFury => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, sage: 1, willow: 1, ..Default::default()},

        Action::LesserCrush => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorCrush => CraftingRequirements {chickweed: 1, thistle: 1, ..Default::default()},
        Action::Crush => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::MajorCrush => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::GreaterCrush => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, yarrow: 1, ..Default::default()},

        Action::LesserBleed => CraftingRequirements {sage: 1, ..Default::default()},
        Action::MinorBleed => CraftingRequirements {bayleaf: 1, ..Default::default()},
        Action::Bleed => CraftingRequirements {sage: 1, bayleaf: 1, ..Default::default()},
        Action::MajorBleed => CraftingRequirements {sage: 1, bayleaf: 1, yarrow: 1, ..Default::default()},
        Action::GreaterBleed => CraftingRequirements {sage: 1, bayleaf: 1, yarrow: 1, senna: 1, ..Default::default()},

        Action::LesserFlurry => CraftingRequirements {willow: 1, ..Default::default()},
        Action::MinorFlurry => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::Flurry => CraftingRequirements {willow: 1, thistle: 1, ..Default::default()},
        Action::MajorFlurry => CraftingRequirements {willow: 1, thistle: 1, mugwort: 1, chickweed: 1, ..Default::default()},
        Action::GreaterFlurry => CraftingRequirements {thistle: 1, mugwort: 1, chickweed: 1, willow: 1, ..Default::default()},

        Action::LesserExhaust => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorExhaust => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::Exhaust => CraftingRequirements {chickweed: 1, mugwort: 1, ..Default::default()},
        Action::MajorExhaust => CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, ..Default::default()},
        Action::GreaterExhaust => CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, willow: 1, ..Default::default()},

        Action::LesserHeavyBlow => CraftingRequirements {yarrow: 1, ..Default::default()},
        Action::MinorHeavyBlow => CraftingRequirements {yarrow: 1, sage: 1, ..Default::default()},
        Action::HeavyBlow => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::MajorHeavyBlow => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::GreaterHeavyBlow => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, chickweed: 1, ..Default::default()},

        Action::LesserInterrupt => CraftingRequirements {willow: 1, ..Default::default()},
        Action::MinorInterrupt => CraftingRequirements {willow: 1, sage: 1, ..Default::default()},
        Action::Interrupt => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, yarrow: 1, mugwort: 1, chickweed: 1, senna: 1, ..Default::default()},
        Action::MajorInterrupt => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, yarrow: 1, mugwort: 1, chickweed: 1, senna: 1, ..Default::default()},
        Action::GreaterInterrupt => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, yarrow: 1, mugwort: 1, chickweed: 1, senna: 1, ..Default::default()},

        Action::LesserManaDrain => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::MinorManaDrain => CraftingRequirements {willow: 1, ..Default::default()},
        Action::ManaDrain => CraftingRequirements {thistle: 1, willow: 1, sage: 1, ..Default::default()},
        Action::MajorManaDrain => CraftingRequirements {thistle: 1, willow: 1, sage: 1, ..Default::default()},
        Action::GreaterManaDrain => CraftingRequirements {thistle: 1, willow: 1, sage: 1, bayleaf: 1, ..Default::default()},

        Action::LesserProtect => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::MinorProtect => CraftingRequirements {mugwort: 1, willow: 1, ..Default::default()},
        Action::Protect => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorProtect => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::GreaterProtect => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, senna: 1, ..Default::default()},

        Action::LesserProvoke => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::MinorProvoke => CraftingRequirements {mugwort: 1, willow: 1, ..Default::default()},
        Action::Provoke => CraftingRequirements {mugwort: 1, yarrow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorProvoke => CraftingRequirements {mugwort: 1, yarrow: 1, bayleaf: 1, ..Default::default()},
        Action::GreaterProvoke => CraftingRequirements {mugwort: 1, yarrow: 1, bayleaf: 1, senna: 1, ..Default::default()},

        Action::LesserSlash => CraftingRequirements {..Default::default()},
        Action::MinorSlash => CraftingRequirements {sage: 1, willow: 1, ..Default::default()},
        Action::Slash => CraftingRequirements {sage: 1, willow: 1, bayleaf: 1, thistle: 1, ..Default::default()},
        Action::MajorSlash => CraftingRequirements {sage: 1, willow: 1, bayleaf: 1, thistle: 1, yarrow: 1, mugwort: 1, ..Default::default()},
        Action::GreaterSlash => CraftingRequirements {sage: 1, willow: 1, bayleaf: 1, thistle: 1, yarrow: 1, mugwort: 1, senna: 1, chickweed: 1, ..Default::default()},

        // Spells
        Action::LesserAnger => CraftingRequirements {sage: 1, ..Default::default()},
        Action::MinorAnger => CraftingRequirements {willow: 1, ..Default::default()},
        Action::Anger => CraftingRequirements {sage: 1, willow: 1, ..Default::default()},
        Action::MajorAnger => CraftingRequirements {sage: 1, willow: 1, thistle: 1, ..Default::default()},
        Action::GreaterAnger => CraftingRequirements {sage: 1, willow: 1, thistle: 1, mugwort: 1, ..Default::default()},

        Action::LesserCalm => CraftingRequirements {senna: 1, ..Default::default()},
        Action::MinorCalm => CraftingRequirements {senna: 1, bayleaf: 1, ..Default::default()},
        Action::Calm => CraftingRequirements {senna: 1, bayleaf: 1, willow: 1, ..Default::default()},
        Action::MajorCalm => CraftingRequirements {senna: 1, bayleaf: 1, willow: 1, ..Default::default()},
        Action::GreaterCalm => CraftingRequirements {senna: 1, bayleaf: 1, willow: 1,  mugwort: 1, ..Default::default()},

        Action::LesserClarify => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::MinorClarify => CraftingRequirements {mugwort: 1, willow: 1, ..Default::default()},
        Action::Clarify => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorClarify => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::GreaterClarify => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, senna: 1, ..Default::default()},

        Action::LesserConfuse => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::MinorConfuse => CraftingRequirements {mugwort: 1, willow: 1, ..Default::default()},
        Action::Confuse => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorConfuse => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, ..Default::default()},
        Action::GreaterConfuse => CraftingRequirements {mugwort: 1, willow: 1, bayleaf: 1, senna: 1, ..Default::default()},
        
        Action::LesserCure => CraftingRequirements {willow: 1, ..Default::default()},
        Action::MinorCure => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::Cure => CraftingRequirements {willow: 1, thistle: 1, ..Default::default()},
        Action::MajorCure => CraftingRequirements {willow: 1, thistle: 1, mugwort: 1, ..Default::default()},
        Action::GreaterCure => CraftingRequirements {willow: 1, thistle: 1, bayleaf: 1, chickweed: 1, ..Default::default()},

        Action::LesserDampen => CraftingRequirements {yarrow: 1, ..Default::default()},
        Action::MinorDampen => CraftingRequirements {bayleaf: 1, ..Default::default()},
        Action::Dampen => CraftingRequirements {yarrow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorDampen => CraftingRequirements {yarrow: 1, bayleaf: 1, sage: 1, ..Default::default()},
        Action::GreaterDampen => CraftingRequirements {yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},

        Action::LesserDry => CraftingRequirements {yarrow: 1, ..Default::default()},
        Action::MinorDry => CraftingRequirements {bayleaf: 1, ..Default::default()},
        Action::Dry => CraftingRequirements {yarrow: 1, bayleaf: 1, ..Default::default()},
        Action::MajorDry => CraftingRequirements {yarrow: 1, bayleaf: 1, sage: 1, ..Default::default()},
        Action::GreaterDry => CraftingRequirements {yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},

        Action::FireTouch => CraftingRequirements {..Default::default()},
        Action::FireDart => CraftingRequirements {senna: 1, ..Default::default()},
        Action::FireChannel => CraftingRequirements {senna: 1, yarrow: 1, ..Default::default()},
        Action::Fireball => CraftingRequirements {senna: 1, yarrow: 1, ..Default::default()},
        Action::Meteor => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, ..Default::default()},
        Action::Explosion => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, ..Default::default()},

        Action::LesserFocus => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorFocus => CraftingRequirements {chickweed: 1, thistle: 1, ..Default::default()},
        Action::Focus => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::MajorFocus => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::GreaterFocus => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, yarrow: 1, ..Default::default()},

        Action::LesserForget => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorForget => CraftingRequirements {chickweed: 1, mugwort: 1, ..Default::default()},
        Action::Forget => CraftingRequirements {chickweed: 1, mugwort: 1, sage: 1, ..Default::default()},
        Action::MajorForget => CraftingRequirements {chickweed: 1, mugwort: 1, senna: 1, ..Default::default()},
        Action::GreaterForget => CraftingRequirements {chickweed: 1, mugwort: 1, sage: 1, senna: 1, ..Default::default()},

        Action::LesserHate => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::MinorHate => CraftingRequirements {thistle: 1, mugwort: 1, ..Default::default()},
        Action::Hate => CraftingRequirements {thistle: 1, mugwort: 1, ..Default::default()},
        Action::MajorHate => CraftingRequirements {thistle: 1, mugwort: 1, chickweed: 1, ..Default::default()},
        Action::GreaterHate => CraftingRequirements {thistle: 1, mugwort: 1, chickweed: 1, senna: 1, ..Default::default()},

        Action::LesserHeal => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorHeal => CraftingRequirements {mugwort: 1, ..Default::default()},
        Action::Heal => CraftingRequirements {chickweed: 1, mugwort: 1, ..Default::default()},
        Action::MajorHeal => CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, ..Default::default()},
        Action::GreaterHeal => CraftingRequirements {chickweed: 1, mugwort: 1, thistle: 1, willow: 1, ..Default::default()},

        Action::LesserKindness => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::MinorKindness => CraftingRequirements {thistle: 1, mugwort: 1, ..Default::default()},
        Action::Kindness => CraftingRequirements {thistle: 1, mugwort: 1, ..Default::default()},
        Action::MajorKindness => CraftingRequirements {thistle: 1, mugwort: 1, chickweed: 1, ..Default::default()},
        Action::GreaterKindness => CraftingRequirements {thistle: 1, mugwort: 1, chickweed: 1, senna: 1, ..Default::default()},

        Action::LesserMesmerise => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorMesmerise => CraftingRequirements {chickweed: 1, thistle: 1, ..Default::default()},
        Action::Mesmerise => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::MajorMesmerise => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::GreaterMesmerise => CraftingRequirements {chickweed: 1, thistle: 1, sage: 1, yarrow: 1, ..Default::default()},

        Action::LesserMobility => CraftingRequirements {yarrow: 1, ..Default::default()},
        Action::MinorMobility => CraftingRequirements {yarrow: 1, sage: 1, ..Default::default()},
        Action::Mobility => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::MajorMobility => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::GreaterMobility => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, chickweed: 1, ..Default::default()},

        Action::LesserPacify => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::MinorPacify => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::Pacify => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::MajorPacify => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::GreaterPacify => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},

        Action::LesserPoison => CraftingRequirements {sage: 1, ..Default::default()},
        Action::MinorPoison => CraftingRequirements {willow: 1, ..Default::default()},
        Action::Poison => CraftingRequirements {sage: 1, willow: 1, ..Default::default()},
        Action::MajorPoison => CraftingRequirements {sage: 1, willow: 1, thistle: 1, ..Default::default()},
        Action::GreaterPoison => CraftingRequirements {sage: 1, willow: 1, thistle: 1, mugwort: 1, ..Default::default()},

        Action::LesserRecover => CraftingRequirements {thistle: 1, ..Default::default()},
        Action::MinorRecover => CraftingRequirements {willow: 1, ..Default::default()},
        Action::Recover => CraftingRequirements {thistle: 1, willow: 1, ..Default::default()},
        Action::MajorRecover => CraftingRequirements {thistle: 1, willow: 1, sage: 1, ..Default::default()},
        Action::GreaterRecover => CraftingRequirements {thistle: 1, willow: 1, sage: 1, bayleaf: 1, ..Default::default()},

        Action::LesserReflection => CraftingRequirements {willow: 1, ..Default::default()},
        Action::MinorReflection => CraftingRequirements {willow: 1, sage: 1, ..Default::default()},
        Action::Reflection => CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, thistle: 1, ..Default::default()},
        Action::MajorReflection => CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, thistle: 1, yarrow: 1, mugwort: 1, ..Default::default()},
        Action::GreaterReflection => CraftingRequirements {willow: 1, sage: 1, bayleaf: 1, thistle: 1, yarrow: 1, mugwort: 1, senna: 1, chickweed: 1, ..Default::default()},

        Action::LesserRemember => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorRemember => CraftingRequirements {chickweed: 1, mugwort: 1, ..Default::default()},
        Action::Remember => CraftingRequirements {chickweed: 1, mugwort: 1, sage: 1, ..Default::default()},
        Action::MajorRemember => CraftingRequirements {chickweed: 1, mugwort: 1, senna: 1, ..Default::default()},
        Action::GreaterRemember => CraftingRequirements {chickweed: 1, mugwort: 1, sage: 1, senna: 1, ..Default::default()},

        Action::LesserResurrect => CraftingRequirements {senna: 1, chickweed: 1, ..Default::default()},
        Action::MinorResurrect => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, ..Default::default()},
        Action::Resurrect => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, ..Default::default()},
        Action::MajorResurrect => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, sage: 1, ..Default::default()},
        Action::GreaterResurrect => CraftingRequirements {senna: 1, chickweed: 1, yarrow: 1, mugwort: 1, bayleaf: 1, thistle: 1, sage: 1, willow: 1, ..Default::default()},

        Action::LesserRoot => CraftingRequirements {yarrow: 1, ..Default::default()},
        Action::MinorRoot => CraftingRequirements {yarrow: 1, sage: 1, ..Default::default()},
        Action::Root => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::MajorRoot => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, ..Default::default()},
        Action::GreaterRoot => CraftingRequirements {yarrow: 1, sage: 1, thistle: 1, chickweed: 1, ..Default::default()},

        Action::LesserSerum => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::MinorSerum => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::Serum => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::MajorSerum => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        Action::GreaterSerum => CraftingRequirements {senna: 1, yarrow: 1, bayleaf: 1, sage: 1, willow: 1, ..Default::default()},
        
        Action::LesserStun => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorStun => CraftingRequirements {chickweed: 1, senna: 1, ..Default::default()},
        Action::Stun => CraftingRequirements {chickweed: 1, senna: 1, ..Default::default()},
        Action::MajorStun => CraftingRequirements {chickweed: 1, senna: 1, yarrow: 1, ..Default::default()},
        Action::GreaterStun => CraftingRequirements {chickweed: 1, senna: 1, yarrow: 1, bayleaf: 1, ..Default::default()},

        Action::LesserPervade => CraftingRequirements {willow: 1, ..Default::default()},
        Action::MinorPervade => CraftingRequirements {willow: 1, sage: 1, ..Default::default()},
        Action::Pervade => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, ..Default::default()},
        Action::MajorPervade => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, yarrow: 1, mugwort: 1, ..Default::default()},
        Action::GreaterPervade => CraftingRequirements {willow: 1, sage: 1, thistle: 1, bayleaf: 1, yarrow: 1, mugwort: 1, senna: 1, chickweed: 1, ..Default::default()},

        Action::LesserVenom => CraftingRequirements {chickweed: 1, ..Default::default()},
        Action::MinorVenom => CraftingRequirements {chickweed: 1, senna: 1, ..Default::default()},
        Action::Venom => CraftingRequirements {chickweed: 1, senna: 1, ..Default::default()},
        Action::MajorVenom => CraftingRequirements {chickweed: 1, senna: 1, yarrow: 1, ..Default::default()},
        Action::GreaterVenom => CraftingRequirements {chickweed: 1, senna: 1, yarrow: 1, bayleaf: 1, ..Default::default()},

        // Potions
        Action::LesserHealth => CraftingRequirements {..Default::default()},
        Action::MinorHealth => CraftingRequirements {..Default::default()},
        Action::Health => CraftingRequirements {..Default::default()},
        Action::MajorHealth => CraftingRequirements {..Default::default()},
        Action::GreaterHealth => CraftingRequirements {..Default::default()},

        Action::LesserMana => CraftingRequirements {..Default::default()},
        Action::MinorMana => CraftingRequirements {..Default::default()},
        Action::Mana => CraftingRequirements {..Default::default()},
        Action::MajorMana => CraftingRequirements {..Default::default()},
        Action::GreaterMana => CraftingRequirements {..Default::default()},

        Action::LesserStamina => CraftingRequirements {..Default::default()},
        Action::MinorStamina => CraftingRequirements {..Default::default()},
        Action::Stamina => CraftingRequirements {..Default::default()},
        Action::MajorStamina => CraftingRequirements {..Default::default()},
        Action::GreaterStamina => CraftingRequirements {..Default::default()},

        Action::LesserDamage => CraftingRequirements {..Default::default()},
        Action::MinorDamage => CraftingRequirements {..Default::default()},
        Action::Damage => CraftingRequirements {..Default::default()},
        Action::MajorDamage => CraftingRequirements {..Default::default()},
        Action::GreaterDamage => CraftingRequirements {..Default::default()},

        Action::LesserDefence => CraftingRequirements {..Default::default()},
        Action::MinorDefence => CraftingRequirements {..Default::default()},
        Action::Defence => CraftingRequirements {..Default::default()},
        Action::MajorDefence => CraftingRequirements {..Default::default()},
        Action::GreaterDefence => CraftingRequirements {..Default::default()},

        Action::LesserMagicDefence => CraftingRequirements {..Default::default()},
        Action::MinorMagicDefence => CraftingRequirements {..Default::default()},
        Action::MagicDefence => CraftingRequirements {..Default::default()},
        Action::MajorMagicDefence => CraftingRequirements {..Default::default()},
        Action::GreaterMagicDefence => CraftingRequirements {..Default::default()},

        // Passive
        Action::Bandage => CraftingRequirements {..Default::default()},
        Action::Meditate => CraftingRequirements {..Default::default()},
        Action::Rest => CraftingRequirements {..Default::default()},

        Action::None => CraftingRequirements {..Default::default()},
    }
}