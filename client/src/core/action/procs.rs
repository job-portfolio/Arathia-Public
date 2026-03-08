
use crate::character::Player;
use crate::core::items::Equipment;





pub fn assign_weapon_proc(player: Player) -> (String, String, u32) {

    let (proc, item_name) = match player.right_hand.clone() {
        Equipment::Item {item} => (item.proc, item.name),
        Equipment::None => ( String::from(""), String::from("") ),
    };

    let proc_damage = match proc.as_str() {
        "Fire Touch" => 3,
        "Fire Dart" => 9,
        "Fire Channel" => 27,
        "Fireball" => 81,
        "Meteor" => 243,
        "Explosion" => 729,
        _ => 0
    };

    (item_name, proc, proc_damage)
}


pub fn assign_shield_proc(player: Player) -> (String, String, u32) {

    let (proc, item_name) = match player.left_hand.clone() {
        Equipment::Item {item} => (item.proc, item.name),
        Equipment::None => ( String::from(""), String::from("") ),
    };

    let proc_heal = match proc.as_str() {
        "Lesser Heal" => 6,
        "Minor Heal" => 24,
        "Heal" => 96,
        "Major Heal" => 384,
        "Greater Heal" => 1536,
        _ => 0
    };

    (item_name, proc, proc_heal)
}