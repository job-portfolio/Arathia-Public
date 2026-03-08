
// use std::collections::HashMap;
// use phf;
// use phf::phf_map;



mod board;
mod arathia;
mod constants;
mod generators;         // This should be removed before game release?
mod ui;

mod ui_ascii;
mod ui_audio;
mod ui_debug;
mod ui_graphics;
mod ui_nine_sprite;
mod ui_player;
mod ui_screen_fadeout;


mod world;

use crate::world::maps::nexus;
use crate::world::maps::training_arena;
use crate::world::maps::beast;
use crate::world::maps::dark;
use crate::world::maps::aquatic;
use crate::world::maps::elemental;
use crate::world::maps::demon;
use crate::world::maps::humanoid;
use crate::world::maps::undead;
use crate::world::maps::dragon;

use crate::world::maps::training_arena::realm_0_training_arena;
use crate::world::maps::beast::realm_1_beast;
use crate::world::maps::dark::realm_2_dark;
use crate::world::maps::aquatic::realm_3_aquatic;
use crate::world::maps::elemental::realm_4_elemental;
use crate::world::maps::demon::realm_5_demon;
use crate::world::maps::humanoid::realm_6_humanoid;
use crate::world::maps::undead::realm_7_undead;
use crate::world::maps::dragon::realm_8_dragon;

use crate::world::logic::load_map::ZoneEnterType;

mod core;
use crate::core::character;
use crate::core::items;
use crate::core::animation;
use crate::core::load;
use crate::core::skills;
use crate::core::spellbook;
use crate::core::runebook;
use crate::core::summons;

use crate::core::action::actions;
use crate::core::action::actions::Action;
use crate::core::action::take_turn;
use crate::core::action::take_turn_on_self;
use crate::core::action::check_deaths;
use crate::core::action::check_prevention;
use crate::core::action::procs;


use crate::ui::battle;
use crate::ui::crafting;
use crate::ui::overlay;
use crate::ui::shop;
use crate::ui::rewards;
use crate::ui::profile;
use crate::ui::options;
use crate::ui::learn;
use crate::ui::inventory;
use crate::ui::splash_screen;
// use crate::ui::character_creation;

use crate::core::character::Player;
use crate::core::character::Speciality;
use crate::spellbook::SpellBook;
use crate::spellbook::SpellType;
use crate::runebook::RuneBook;
use crate::runebook::AbilityType;
use crate::summons::SummonsBook;
// use crate::constants::keyboard::LocalKeyCode;
// use crate::constants::hotbar::Hotbar;
// use inventory::Inventory;
use crate::generators::creature_generator::SoulType;
use crate::animation::ActiveAction;

use crate::battle::battle_feed;
use crate::battle::battle_feed::Feed;

use crate::battle::battle_system::Target;
use crate::battle::battle_system::TargetType;

use crate::ui::battle::windows::player_sprites::CharacterType;


use crate::ui::battle::battle_intelligence::core::determine_battle_intelligence;
use crate::ui::battle::battle_intelligence::core::passive_skill_operating;
use crate::ui::battle::battle_intelligence::core::defence_intelligence;
use crate::ui::battle::battle_intelligence::core::magic_offense_intelligence;
use crate::ui::battle::battle_intelligence::core::melee_offense_intelligence;

use crate::ui::battle::battle_intelligence::battle_intelligence_support;
use crate::ui::battle::battle_intelligence::battle_intelligence_warlord;
use crate::ui::battle::battle_intelligence::battle_intelligence_warrior;
use crate::ui::battle::battle_intelligence::battle_intelligence_wizard;

use crate::ui::character_creation::windows::background;
use crate::ui::character_creation::windows::creation;
use crate::ui::character_creation::windows::display_stats;
use crate::ui::character_creation::systems::stat_alteration_system;
use crate::ui::character_creation::systems::finish_button_system;

use crate::ui::books::books_ui::BookWindow;
use crate::ui::books::books_logic;
use crate::ui::books::windows::book_menu_window;
use crate::ui::books::windows::book_menu_window::BookType;
use crate::ui::books::windows::book_menu_window::BookButtons;
use crate::ui::books::windows::player_1_spellbook_window;
use crate::ui::books::windows::player_2_spellbook_window;
use crate::ui::books::windows::player_3_spellbook_window;
use crate::ui::books::windows::player_1_runebook_window;
use crate::ui::books::windows::player_2_runebook_window;
use crate::ui::books::windows::player_3_runebook_window;
use crate::ui::books::systems::book_menu_button_system;

use crate::ui_ascii::AsciiPlugin;
use crate::ui_debug::DebugPlugin;
use crate::ui_graphics::GraphicsPlugin;
use crate::ui_nine_sprite::NineSpritePlugin;
use crate::ui_player::PlayerPlugin;

use crate::nexus::nexus::NexusPlugin;
use crate::realm_0_training_arena::Realm0Plugin;
use crate::realm_1_beast::Realm1Plugin;
use crate::realm_2_dark::Realm2Plugin;
use crate::realm_3_aquatic::Realm3Plugin;
use crate::realm_4_elemental::Realm4Plugin;
use crate::realm_5_demon::Realm5Plugin;
use crate::realm_6_humanoid::Realm6Plugin;
use crate::realm_7_undead::Realm7Plugin;
use crate::realm_8_dragon::Realm8Plugin;

use crate::training_arena::floor_1::Realm0Floor1Plugin;
use crate::training_arena::floor_2::Realm0Floor2Plugin;
use crate::training_arena::floor_3::Realm0Floor3Plugin;
use crate::training_arena::floor_4::Realm0Floor4Plugin;
use crate::training_arena::floor_5::Realm0Floor5Plugin;

use crate::beast::floor_1::Realm1Floor1Plugin;
use crate::beast::floor_2::Realm1Floor2Plugin;
use crate::beast::floor_3::Realm1Floor3Plugin;
use crate::beast::floor_4::Realm1Floor4Plugin;
use crate::beast::floor_5::Realm1Floor5Plugin;
use crate::beast::floor_6::Realm1Floor6Plugin;
use crate::beast::floor_7::Realm1Floor7Plugin;
use crate::beast::floor_8::Realm1Floor8Plugin;
use crate::beast::floor_9::Realm1Floor9Plugin;
use crate::beast::floor_10::Realm1Floor10Plugin;

use crate::dark::floor_1::Realm2Floor1Plugin;
use crate::dark::floor_2::Realm2Floor2Plugin;
use crate::dark::floor_3::Realm2Floor3Plugin;
use crate::dark::floor_4::Realm2Floor4Plugin;
use crate::dark::floor_5::Realm2Floor5Plugin;
use crate::dark::floor_6::Realm2Floor6Plugin;
use crate::dark::floor_7::Realm2Floor7Plugin;
use crate::dark::floor_8::Realm2Floor8Plugin;
use crate::dark::floor_9::Realm2Floor9Plugin;
use crate::dark::floor_10::Realm2Floor10Plugin;

use crate::aquatic::floor_1::Realm3Floor1Plugin;
use crate::aquatic::floor_2::Realm3Floor2Plugin;
use crate::aquatic::floor_3::Realm3Floor3Plugin;
use crate::aquatic::floor_4::Realm3Floor4Plugin;
use crate::aquatic::floor_5::Realm3Floor5Plugin;
use crate::aquatic::floor_6::Realm3Floor6Plugin;
use crate::aquatic::floor_7::Realm3Floor7Plugin;
use crate::aquatic::floor_8::Realm3Floor8Plugin;
use crate::aquatic::floor_9::Realm3Floor9Plugin;
use crate::aquatic::floor_10::Realm3Floor10Plugin;

use crate::elemental::floor_1::Realm4Floor1Plugin;
use crate::elemental::floor_2::Realm4Floor2Plugin;
use crate::elemental::floor_3::Realm4Floor3Plugin;
use crate::elemental::floor_4::Realm4Floor4Plugin;
use crate::elemental::floor_5::Realm4Floor5Plugin;
use crate::elemental::floor_6::Realm4Floor6Plugin;
use crate::elemental::floor_7::Realm4Floor7Plugin;
use crate::elemental::floor_8::Realm4Floor8Plugin;
use crate::elemental::floor_9::Realm4Floor9Plugin;
use crate::elemental::floor_10::Realm4Floor10Plugin;

use crate::demon::floor_1::Realm5Floor1Plugin;
use crate::demon::floor_2::Realm5Floor2Plugin;
use crate::demon::floor_3::Realm5Floor3Plugin;
use crate::demon::floor_4::Realm5Floor4Plugin;
use crate::demon::floor_5::Realm5Floor5Plugin;
use crate::demon::floor_6::Realm5Floor6Plugin;
use crate::demon::floor_7::Realm5Floor7Plugin;
use crate::demon::floor_8::Realm5Floor8Plugin;
use crate::demon::floor_9::Realm5Floor9Plugin;
use crate::demon::floor_10::Realm5Floor10Plugin;

use crate::humanoid::floor_1::Realm6Floor1Plugin;
use crate::humanoid::floor_2::Realm6Floor2Plugin;
use crate::humanoid::floor_3::Realm6Floor3Plugin;
use crate::humanoid::floor_4::Realm6Floor4Plugin;
use crate::humanoid::floor_5::Realm6Floor5Plugin;
use crate::humanoid::floor_6::Realm6Floor6Plugin;
use crate::humanoid::floor_7::Realm6Floor7Plugin;
use crate::humanoid::floor_8::Realm6Floor8Plugin;
use crate::humanoid::floor_9::Realm6Floor9Plugin;
use crate::humanoid::floor_10::Realm6Floor10Plugin;

use crate::undead::floor_1::Realm7Floor1Plugin;
use crate::undead::floor_2::Realm7Floor2Plugin;
use crate::undead::floor_3::Realm7Floor3Plugin;
use crate::undead::floor_4::Realm7Floor4Plugin;
use crate::undead::floor_5::Realm7Floor5Plugin;
use crate::undead::floor_6::Realm7Floor6Plugin;
use crate::undead::floor_7::Realm7Floor7Plugin;
use crate::undead::floor_8::Realm7Floor8Plugin;
use crate::undead::floor_9::Realm7Floor9Plugin;
use crate::undead::floor_10::Realm7Floor10Plugin;

use crate::dragon::floor_1::Realm8Floor1Plugin;
use crate::dragon::floor_2::Realm8Floor2Plugin;
use crate::dragon::floor_3::Realm8Floor3Plugin;
use crate::dragon::floor_4::Realm8Floor4Plugin;
use crate::dragon::floor_5::Realm8Floor5Plugin;
use crate::dragon::floor_6::Realm8Floor6Plugin;
use crate::dragon::floor_7::Realm8Floor7Plugin;
use crate::dragon::floor_8::Realm8Floor8Plugin;
use crate::dragon::floor_9::Realm8Floor9Plugin;
use crate::dragon::floor_10::Realm8Floor10Plugin;


use crate::crafting::crafting_ui::CraftingPlugin;
use crate::overlay::overlay_ui::OverlayPlugin;
use crate::shop::shop_ui::ShopPlugin;
use crate::rewards::rewards_ui::RewardPlugin;
use crate::profile::profile_ui::ProfilePlugin;
use crate::options::options_ui::OptionsPlugin;
use crate::learn::learn_ui::LearnPlugin;
use crate::inventory::inventory_ui::InventoryPlugin;
use crate::battle::battle_ui::BattlePlugin;
use crate::splash_screen::splash_ui::SplashScreenPlugin;
use crate::ui::character_creation::create_character_ui::CharacterCreationPlugin;
use crate::ui::books::books_ui::BooksPlugin;




static mut PLAYER_ONE: Player = character::new_player();
static mut PLAYER_TWO: Player = character::new_player();
static mut PLAYER_THREE: Player = character::new_player();
static mut CREATURE_ONE: Player = character::new_player();
static mut CREATURE_TWO: Player = character::new_player();
static mut CREATURE_THREE: Player = character::new_player();

static mut PLAYER_ONE_SPELLBOOK: SpellBook = spellbook::_new_spellbook();
static mut PLAYER_TWO_SPELLBOOK: SpellBook = spellbook::_new_spellbook();
static mut PLAYER_THREE_SPELLBOOK: SpellBook = spellbook::_new_spellbook();

static mut PLAYER_ONE_RUNEBOOK: RuneBook = runebook::_new_runebook();
static mut PLAYER_TWO_RUNEBOOK: RuneBook = runebook::_new_runebook();
static mut PLAYER_THREE_RUNEBOOK: RuneBook = runebook::_new_runebook();

static mut PLAYER_ONE_ACTION: Action = Action::None;
static mut PLAYER_TWO_ACTION: Action = Action::None;
static mut PLAYER_THREE_ACTION: Action = Action::None;
static mut CREATURE_ONE_ACTION: Action = Action::None;
static mut CREATURE_TWO_ACTION: Action = Action::None;
static mut CREATURE_THREE_ACTION: Action = Action::None;

static mut PLAYER_ONE_TARGET: Target = Target { chosen_target: TargetType::None };
static mut PLAYER_TWO_TARGET: Target = Target { chosen_target: TargetType::None };
static mut PLAYER_THREE_TARGET: Target = Target { chosen_target: TargetType::None };
static mut CREATURE_ONE_TARGET: Target = Target { chosen_target: TargetType::None };
static mut CREATURE_TWO_TARGET: Target = Target { chosen_target: TargetType::None };
static mut CREATURE_THREE_TARGET: Target = Target { chosen_target: TargetType::None };

static mut NULL_PLAYER: Player = character::new_player();
static mut NULL_SPELLBOOK: SpellBook = spellbook::_new_spellbook();
static mut NULL_RUNEBOOK: RuneBook = runebook::_new_runebook();

static mut _GLOBAL_SUMMONSBOOK: SummonsBook = summons::_new_summonsbook();

// static _GLOBAL_INVENTORY: Inventory = inventory::_new_inventory();

// static keyboard_conf: HashMap<LocalKeyCode, Action> = constants::keyboard::new_keyboard_configuration();

// static hotbar_conf: Hotbar = constants::hotbar::load_new_hotbar_configuration();

static mut ACTIVE_ACTION_SPRITES: Vec<ActiveAction> = Vec::new();


static mut FEED: Feed = battle_feed::new_feed();

static mut USER_FRIENDLY_ACTOR_NAME: String = String::new();
static mut USER_FRIENDLY_TARGET_NAME: String = String::new();

static mut OVERWORLD_ZONE: SoulType = SoulType::Humanoid;

static mut WARLORD_HAS_SPAWNED: bool = false;
static mut CREATURE_ONE_IS_A_WARLORD: bool = false;
static mut CREATURE_TWO_IS_A_WARLORD: bool = false;
static mut CREATURE_THREE_IS_A_WARLORD: bool = false;

static mut END_OF_BATTLE: bool = false;

static mut ENTERING_REALM: ZoneEnterType = ZoneEnterType::Enter;


// ------------------------------------------------------------------------------------
// -------------------------------- CHARACTER CREATION --------------------------------
// ------------------------------------------------------------------------------------

// static mut CHARACTER_ONE_STATS: Stats = character::new_stats();
// static mut CHARACTER_TWO_STATS: Stats = character::new_stats();
// static mut CHARACTER_THREE_STATS: Stats = character::new_stats();

static mut CHARACTER_ONE_UNSPENT_POINTS: u8 = 10;
static mut CHARACTER_TWO_UNSPENT_POINTS: u8 = 10;
static mut CHARACTER_THREE_UNSPENT_POINTS: u8 = 10;

// ------------------------------------------------------------------------------------
// -------------------------- INVESTIGATING STATIC HASHMAPS ---------------------------
// ------------------------------------------------------------------------------------
// pub const Countries: HashMap<&str, &str> = [
//     ("UK", "United Kingdom"),
//     ("US", "United States")
// ].iter().cloned().collect();

// static COUNTRIES: phf::Map<&'static str, &'static str> = phf_map! {
//     "US" => "United States",
//     "UK" => "United Kingdom",
// };

// #[derive(Clone)]
// pub enum Keyword {
//     Loop,
//     Continue,
//     Break,
//     Fn,
//     Extern,
// }

// static KEYWORDS: phf::Map<&'static str, Keyword> = phf_map! {
//     "loop" => Keyword::Loop,
//     "continue" => Keyword::Continue,
//     "break" => Keyword::Break,
//     "fn" => Keyword::Fn,
//     "extern" => Keyword::Extern,
// };
// ------------------------------------------------------------------------------------

fn main() {
    arathia::start_game();
}


// // Main for race_type map generators
// fn main() {

//     use crate::generators::map_race_type_square_generator;

//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("BEAST_REALM_FLOOR_10");

    
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DARK_REALM_FLOOR_10");

//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("AQUATIC_REALM_FLOOR_10");

//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("ELEMENTAL_REALM_FLOOR_10");

//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DEMON_REALM_FLOOR_10");

//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("HUMANOID_REALM_FLOOR_10");


//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("UNDEAD_REALM_FLOOR_10");


//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_5");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_6");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_7");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_8");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_9");
//     // map_race_type_square_generator::_create_race_type_map_square_version("DRAGON_REALM_FLOOR_10");

//     // map_race_type_square_generator::_create_race_type_map_square_version("TRAINING_ARENA_FLOOR_1");
//     // map_race_type_square_generator::_create_race_type_map_square_version("TRAINING_ARENA_FLOOR_2");
//     // map_race_type_square_generator::_create_race_type_map_square_version("TRAINING_ARENA_FLOOR_3");
//     // map_race_type_square_generator::_create_race_type_map_square_version("TRAINING_ARENA_FLOOR_4");
//     // map_race_type_square_generator::_create_race_type_map_square_version("TRAINING_ARENA_FLOOR_5");

// }


// // Main for map generators
// fn main() {
//     use crate::generators::map_generator;

//     unsafe {
//         // map_generator::_create_map(false, "test");

//         // map_generator::_create_map(true, "BEAST_REALM");
//         // map_generator::_create_map(true, "DARK_REALM");
//         // map_generator::_create_map(true, "AQUATIC_REALM");
//         // map_generator::_create_map(true, "ELEMENTAL_REALM");
//         // map_generator::_create_map(true, "DEMON_REALM");
//         // map_generator::_create_map(true, "HUMANOID_REALM");
//         // map_generator::_create_map(true, "UNDEAD_REALM");
//         map_generator::_create_map(true, "DRAGON_REALM");
//     }
// }


// // Main for creature generators
// fn main() {
//     use crate::generators::creature_generator;
//     creature_generator::_generate_creatures( creature_generator::_get_creature_list() );
//     creature_generator::_generate_all_creature_variants();
// }

// // main for item generators
// fn main() {
//     use crate::generators::item_generator;
//     use crate::constants::item;
//     let item_store = item::_get_all_items();
//     item_generator::_update_items( item_store );
//     // item_generator::_generate_all_creature_variants();
// }

// // main for file operations
// fn main() {
//     use crate::generators::file_operations;
//     file_operations::_create_4_copies_of_idle000_and_rename()
// }