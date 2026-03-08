use serde::{Serialize, Deserialize};
use std::fs::File;

use bevy::prelude::*;

use crate::Action;
use crate::items::Equipment;
use crate::items::Item;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::generators::creature_generator::SoulType;

use crate::battle::battle_feed::Colour;
use crate::ui::battle::windows::player_sprites::CharacterType;

use crate::FEED;



#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, Component)]
pub struct Player {

    pub name: String,
    pub symbol: String,
    pub description: String,
    pub image: String,

    pub level: u8,
    pub experience: u32,
    pub soul: SoulType,
    pub special: Speciality, 

    pub base_stats: Stats,
    pub enhanced_stats: Stats,

    pub action: Action,

    // maximums
    pub max_health: u32,
    pub max_mana: u32,
    pub max_stamina: u32,

    // trackers - battle
    pub magical_damage: u32,
    pub magical_hits: u32,
    pub physical_damage: u32,
    pub physical_hits: u32,
    pub healed_damage: u32,
    pub healed_hits: u32,
    pub absorbed_damage: u32,

    // trackers - crafting
    pub blacksmithing_count: u32,
    pub alchemy_count: u32,
    pub spellcrafting_count: u32,
    pub runecarving_count: u32,

    // effects
    pub root: (Action, u32, u32, u32),             // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub stun: (Action, u32, u32, u32),             // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub mesmerise: (Action, u32, u32, u32),        // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    
    pub reflection: (Action, u32, u32, u32),       // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 

    pub dampen: (Action, u32, u32, u32),           // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub anger: (Action, u32, u32, u32),            // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub serum: (Action, u32, u32, u32),            // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub hate: (Action, u32, u32, u32),             // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub forget: (Action, u32, u32, u32),           // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub confuse: (Action, u32, u32, u32),          // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 

    pub poison: (Action, u32, u32),                 // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage 
    pub recover: (Action, u32, u32),                // Element 1: Spell_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage 

    pub crush: (Action, u32, u32, u32),                     // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage  |  Element 4: Counter_To_Next_Use_Allowed 
    pub interrupt: (Action, u32, u16, u32),                 // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Debuff  |  Element 4: Counter_To_Next_Use_Allowed 
    pub fury: (Action, u32, u32, u32, u32),                 // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage Increase  |  Element 4: Defence Decrease  |  Element 5: Counter_To_Next_Use_Allowed 
    pub protect: (Action, u32, CharacterType, u32),         // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Protector CharacterType  |  Element 5: Counter_To_Next_Use_Allowed 

    pub bleed: (Action, u32, u32),            // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage 
    pub exhaust: (Action, u32, u32),          // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage 
    pub mana_drain: (Action, u32, u32),       // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage 

    pub flurry: u32,                // Element 1: Counter_To_Next_Use_Allowed
    pub heavy_blow: u32,            // Element 1: Counter_To_Next_Use_Allowed
    pub resurrect: u32,             // Element 1: Counter_To_Next_Use_Allowed

    // potions
    pub damage_potion: (Action, u32, u32, u32),            // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Damage Increase          |  Element 4: Counter_To_Next_Use_Allowed 
    pub defence_potion: (Action, u32, u32, u32),           // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Defence Increase         |  Element 4: Counter_To_Next_Use_Allowed 
    pub magic_defence_potion: (Action, u32, u32, u32),     // Element 1: Ability_Level (1=Lesser to 5=Greater)  |  Element 2: Duration  |  Element 3: Magic Defence Increase   |  Element 4: Counter_To_Next_Use_Allowed 

    // equipment
    pub left_hand: Equipment,
    pub right_hand: Equipment,
    pub head: Equipment,
    pub chest: Equipment,
    pub hands: Equipment,
    pub legs: Equipment,
    pub feet: Equipment,
    pub ring: Equipment,
    pub necklace: Equipment,
    pub belt: Equipment,
    pub trinket: Equipment,

    // character type
    pub character_type: CharacterType
}


// function used to create a static variable in main.rs
pub const fn new_player() -> Player {

    Player {

        name: String::new(),
        symbol: String::new(),
        description: String::new(),
        image: String::new(),
        
        level: 1,
        experience: 0,
        soul: SoulType::Humanoid,
        special: Speciality::Normal, 

        base_stats: new_stats(),
        enhanced_stats: new_stats(),

        action: Action::None,

        // base stats
        max_health: 30,
        max_mana: 30,
        max_stamina: 30,

        // trackers - battle
        magical_damage: 0,
        magical_hits: 0,
        physical_damage: 0,
        physical_hits: 0,
        healed_damage: 0,
        healed_hits: 0,
        absorbed_damage: 0,

        // trackers - crafting
        blacksmithing_count: 0,
        alchemy_count: 0,
        spellcrafting_count: 0,
        runecarving_count: 0,

        // effects
        root: (Action::None, 0, 0, 0),
        stun: (Action::None, 0, 0, 0),
        mesmerise: (Action::None, 0, 0, 0),
        
        reflection: (Action::None, 0, 0, 0),

        dampen: (Action::None, 0, 0, 0),
        anger: (Action::None, 0, 0, 0),
        serum: (Action::None, 0, 0, 0),
        hate: (Action::None, 0, 0, 0),
        forget: (Action::None, 0, 0, 0),
        confuse: (Action::None, 0, 0, 0),

        poison: (Action::None, 0, 0),
        recover: (Action::None, 0, 0),

        crush: (Action::None, 0, 0, 0),
        interrupt: (Action::None, 0, 0, 0),
        fury: (Action::None, 0, 0, 0, 0),
        protect: (Action::None, 0, CharacterType::None, 0),

        bleed: (Action::None, 0, 0),
        exhaust: (Action::None, 0, 0),
        mana_drain: (Action::None, 0, 0),

        flurry: 0,
        heavy_blow: 0,
        resurrect: 0,

        // potions
        damage_potion: (Action::None, 0, 0, 0),       
        defence_potion: (Action::None, 0, 0, 0),      
        magic_defence_potion: (Action::None, 0, 0, 0),

        // equipment
        left_hand: Equipment::None,
        right_hand: Equipment::None,
        head: Equipment::None,
        chest: Equipment::None,
        hands: Equipment::None,
        legs: Equipment::None,
        feet: Equipment::None,
        ring: Equipment::None,
        necklace: Equipment::None,
        belt: Equipment::None,
        trinket: Equipment::None,

        // character type
        character_type: CharacterType::None
    }
}

impl Default for Player {

    fn default() -> Player {

        Player {

            name: String::new(),
            symbol: String::from("AVATAR"),
            description: String::from("Game character NFT."),
            image: String::from("https://upload.wikimedia.org/wikipedia/en/thumb/3/3b/SpongeBob_SquarePants_character.svg/640px-SpongeBob_SquarePants_character.svg.png"),
            
            level: 1,
            experience: 0,
            soul: SoulType::Humanoid,
            special: Speciality::Normal, 

            base_stats: new_stats(),
            enhanced_stats: new_stats(),

            action: Action::None,

            // base stats
            max_health: new_stats().health,
            max_mana: new_stats().mana,
            max_stamina: new_stats().stamina,

            // trackers - battle
            magical_damage: 0,
            magical_hits: 0,
            physical_damage: 0,
            physical_hits: 0,
            healed_damage: 0,
            healed_hits: 0,
            absorbed_damage: 0,

            // trackers - crafting
            blacksmithing_count: 0,
            alchemy_count: 0,
            spellcrafting_count: 0,
            runecarving_count: 0,

            // effects
            root: (Action::None, 0, 0, 0),
            stun: (Action::None, 0, 0, 0),
            mesmerise: (Action::None, 0, 0, 0),
            
            reflection: (Action::None, 0, 0, 0),

            dampen: (Action::None, 0, 0, 0),
            anger: (Action::None, 0, 0, 0),
            serum: (Action::None, 0, 0, 0),
            hate: (Action::None, 0, 0, 0),
            forget: (Action::None, 0, 0, 0),
            confuse: (Action::None, 0, 0, 0),

            poison: (Action::None, 0, 0),
            recover: (Action::None, 0, 0),

            crush: (Action::None, 0, 0, 0),
            interrupt: (Action::None, 0, 0, 0),
            fury: (Action::None, 0, 0, 0, 0),
            protect: (Action::None, 0, CharacterType::None, 0),

            bleed: (Action::None, 0, 0),
            exhaust: (Action::None, 0, 0),
            mana_drain: (Action::None, 0, 0),

            flurry: 0,
            heavy_blow: 0,
            resurrect: 0,

            // potions
            damage_potion: (Action::None, 0, 0, 0),       
            defence_potion: (Action::None, 0, 0, 0),      
            magic_defence_potion: (Action::None, 0, 0, 0),

            // equipment
            left_hand: Equipment::None,
            right_hand: Equipment::None,
            head: Equipment::None,
            chest: Equipment::None,
            hands: Equipment::None,
            legs: Equipment::None,
            feet: Equipment::None,
            ring: Equipment::None,
            necklace: Equipment::None,
            belt: Equipment::None,
            trinket: Equipment::None,

            // character type
            character_type: CharacterType::None
        }
    }
}

impl Player {
    pub fn health(& self) -> u32 {
        self.enhanced_stats.health
    }
    pub fn mana(& self) -> u32 {
        self.enhanced_stats.mana
    }
    pub fn stamina(& self) -> u32 {
        self.enhanced_stats.stamina
    }
    pub fn action(& self) -> Action {
        self.action
    }
    pub fn level(& self) -> u8 {
        self.level
    }
    pub fn set_level(& mut self, level: u8) {
        self.level = level
    }
    pub fn set_experience(& mut self, experience: u32) {
        self.experience = experience
    }
    pub fn set_action(& mut self, action: Action) {

        self.action = action;

        unsafe {
            FEED.add_feed_element( format!("{} action set to {:?}", self.name, action) , Colour::Orange );
        }
    }
    pub fn set_damage(&mut self, damage: u32) {
        if self.enhanced_stats.health != 0 {
            if self.enhanced_stats.health < damage {
                self.enhanced_stats.health = 0;
            } else {
                self.enhanced_stats.health -= damage;
            }
        }
    }
}


// spell-related functions
impl Player {
    pub fn poisoned(& mut self){
        
        let poison_duration = self.poison.1;
        let poison_damage = self.poison.2;

        if poison_duration > 0 {
            
            if self.enhanced_stats.health != 0 {
                if self.enhanced_stats.health < poison_damage {
                    self.enhanced_stats.health = 0;
                } else {
                    self.enhanced_stats.health = self.enhanced_stats.health - poison_damage;
                }
            }
        
            self.poison = (self.poison.0, poison_duration -1, poison_damage);

            unsafe {
                FEED.add_feed_element( format!("{} took {} poison damage | hp now {}", self.name, poison_damage.to_string(), self.enhanced_stats.health.to_string()) , Colour::Green );
            }
        }
    }
    pub fn recovering(& mut self){
        
        let recovery_duration = self.recover.1;
        let recovered_health = self.recover.2;

        if recovery_duration > 0 {
            
            if self.enhanced_stats.health < self.max_health {
                
                let diff_from_max_hp = self.max_health - self.enhanced_stats.health;

                if diff_from_max_hp > recovered_health {
                    self.enhanced_stats.health = self.enhanced_stats.health + recovered_health;
                } else {
                    self.enhanced_stats.health = self.enhanced_stats.health + recovered_health;

                    unsafe {
                        FEED.add_feed_element( format!("{} is back to full health", self.name) , Colour::Purple );
                    }
                }
            }
    
            self.recover = (self.recover.0, recovery_duration - 1, recovered_health);

            unsafe {
                FEED.add_feed_element( format!("{} recovered {} health | hp now {}", self.name, recovered_health.to_string(), self.enhanced_stats.health.to_string()) , Colour::Purple );
            }
        }
    }
    pub fn set_root(& mut self, root: (Action, u32, u32, u32) ) {
        self.root = root;
    }
    pub fn set_stun(& mut self, stun: (Action, u32, u32, u32) ) {
        self.stun = stun;
    }
    pub fn heal(& mut self, recovery: u32){

        if self.enhanced_stats.health < self.max_health {

                        

            let health_proposal = self.enhanced_stats.health + recovery;

            if health_proposal > self.max_health {
                self.enhanced_stats.health = self.max_health;

                unsafe {
                    FEED.add_feed_element( format!("{} healed to full health | health now {}", self.name, self.enhanced_stats.health.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.health = health_proposal;

                unsafe {
                    FEED.add_feed_element( format!("{} | Heal recovers {} health | Health now {}", self.name, recovery.to_string(), self.enhanced_stats.health.to_string()) , Colour::Purple );
                }
            }
        }
    }
    pub fn replenish(& mut self, recovery: u32){

        if self.enhanced_stats.mana < self.max_mana {

                        

            let mana_proposal = self.enhanced_stats.mana + recovery;

            if mana_proposal > self.max_mana {
                self.enhanced_stats.mana = self.max_mana;
                
                unsafe {
                    FEED.add_feed_element( format!("{} replenished to full mana | Mana now {}", self.name, self.enhanced_stats.mana.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.mana = mana_proposal;

                unsafe {
                    FEED.add_feed_element( format!("{} | Replenish recovers {} mana | Mana now {}", self.name, recovery.to_string(), self.enhanced_stats.mana.to_string()) , Colour::Purple );
                }
            }
        }
    }
    pub fn endure(& mut self, recovery: u32){

        if self.enhanced_stats.stamina < self.max_stamina {

                        

            let stamina_proposal = self.enhanced_stats.stamina + recovery;

            if stamina_proposal > self.max_stamina {
                self.enhanced_stats.stamina = self.max_stamina;
                
                unsafe {
                    FEED.add_feed_element( format!("{} replenished to full stamina | Stamina now {}", self.name, self.enhanced_stats.stamina.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.stamina = stamina_proposal;

                unsafe {
                    FEED.add_feed_element( format!("{} | Replenish recovers {} stamina | Stamina now {}", self.name, recovery.to_string(), self.enhanced_stats.stamina.to_string()) , Colour::Purple );
                }
            }
        }
    }
}



// ability-related function
impl Player {
    pub fn bleeding(& mut self){
        
        let bleed_duration = self.bleed.1;
        let bleed_damage = self.bleed.2;

        if bleed_duration > 0 {
            
            if self.enhanced_stats.health != 0 {
                if self.enhanced_stats.health < bleed_damage {
                    self.enhanced_stats.health = 0;
                } else {
                    self.enhanced_stats.health = self.enhanced_stats.health - bleed_damage;
                }
            }
    
            self.bleed = (self.bleed.0, bleed_duration - 1, bleed_damage);

            unsafe {
                FEED.add_feed_element( format!("{} took {} health damage from bleed | hp now {}", self.name, bleed_damage.to_string(), self.enhanced_stats.health.to_string()) , Colour::Green );
            }
        }
    }

    pub fn exhausting(& mut self){
        
        let exhaust_duration = self.exhaust.1;
        let exhaust_damage = self.exhaust.2;

        if exhaust_duration > 0 {
            
            if self.enhanced_stats.stamina != 0 {
                if self.enhanced_stats.stamina < exhaust_damage {
                    self.enhanced_stats.stamina = 0;
                } else {
                    self.enhanced_stats.stamina = self.enhanced_stats.stamina - exhaust_damage;
                }
            }
    
            self.exhaust = (self.exhaust.0, exhaust_duration - 1, exhaust_damage);

            unsafe {
                FEED.add_feed_element( format!("{} took {} stamina damage from exhaust | hp now {}", self.name, exhaust_damage.to_string(), self.enhanced_stats.health.to_string()) , Colour::Green );
            }
        }
    }

    pub fn mana_draining(& mut self){
        
        let mana_drain_duration = self.mana_drain.1;
        let mana_drain_damage = self.mana_drain.2;

        if mana_drain_duration > 0 {
            
            if self.enhanced_stats.mana != 0 {
                if self.enhanced_stats.mana < mana_drain_damage {
                    self.enhanced_stats.mana = 0;
                } else {
                    self.enhanced_stats.mana = self.enhanced_stats.mana - mana_drain_damage;
                }
            }
    
            self.mana_drain = (self.mana_drain.0, mana_drain_duration - 1, mana_drain_damage);

            unsafe {
                FEED.add_feed_element( format!("{} took {} mana damage from mana drain | hp now {}", self.name, mana_drain_damage.to_string(), self.enhanced_stats.health.to_string()) , Colour::Green );
            }
        }
    }
}



// passive-related function
impl Player {
    pub fn bandage(& mut self, recovery: u32){

        if self.enhanced_stats.health < self.max_health {

            
            
            let health_proposal = self.enhanced_stats.health + recovery;

            if health_proposal > self.max_health {
                self.enhanced_stats.health = self.max_health;

                unsafe {
                    FEED.add_feed_element( format!("{} bandaged to full health | health now {}", self.name, self.enhanced_stats.health.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.health = health_proposal;
                
                unsafe {
                    FEED.add_feed_element( format!("{} | Bandage recovers {} health | health now {}", self.name,recovery.to_string(), self.enhanced_stats.health.to_string()) , Colour::Purple );
                }
            }
        }
    }
    pub fn meditate(& mut self, recovery: u32){

        if self.enhanced_stats.mana < self.max_mana {

            
            
            let mana_proposal = self.enhanced_stats.mana + recovery;

            if mana_proposal > self.max_mana {
                self.enhanced_stats.mana = self.max_mana;

                unsafe {
                    FEED.add_feed_element( format!("{} meditated to full mana | Mana now {}", self.name, self.enhanced_stats.mana.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.mana = mana_proposal;

                unsafe {
                    FEED.add_feed_element( format!("{} healed to full health | health now {}", self.name, self.enhanced_stats.health.to_string()) , Colour::Purple );
                }
            }
        }
    }
    pub fn rest(& mut self, recovery: u32){

        if self.enhanced_stats.stamina < self.max_stamina {

            
            
            let stamina_proposal = self.enhanced_stats.stamina + recovery;

            if stamina_proposal > self.max_stamina {
                self.enhanced_stats.stamina = self.max_stamina;

                unsafe {
                    FEED.add_feed_element( format!("{} rested to full stamina | Stamina now {}", self.name, self.enhanced_stats.stamina.to_string()) , Colour::Purple );
                }
            } else {
                self.enhanced_stats.stamina = stamina_proposal;

                unsafe {
                    FEED.add_feed_element( format!("{} | Rest recovers {} mana | Stamina now {}", self.name, recovery.to_string(), self.enhanced_stats.stamina.to_string()) , Colour::Purple );
                }
            }
        }
    }
    pub fn regenerate(&mut self, health: u32, mana: u32, stamina: u32) {

        if self.enhanced_stats.health < self.max_health {

            let hp_proposal = self.enhanced_stats.health + health;

            if hp_proposal > self.max_health {
                self.enhanced_stats.health = self.max_health;
            } else {
                self.enhanced_stats.health = hp_proposal;
            }
        }

        if self.enhanced_stats.mana < self.max_mana {

            let mp_proposal = self.enhanced_stats.mana + mana;

            if mp_proposal > self.max_mana {
                self.enhanced_stats.mana = self.max_mana;
            } else {
                self.enhanced_stats.mana = mp_proposal;
            }
        }

        if self.enhanced_stats.stamina < self.max_stamina {
            
            let stamina_proposal = self.enhanced_stats.stamina + stamina;

            if stamina_proposal > self.max_stamina {
                self.enhanced_stats.stamina = self.max_stamina;
            } else {
                self.enhanced_stats.stamina = stamina_proposal;
            }
        }
    }
}


// potion-related funtions
impl Player {
    // Function: Reduced the duration of potion effects by 1 each turn and removed the effects when duration is 0.
    pub fn potion_tick_down(&mut self) {

        let damage_potion_duration = self.damage_potion.1;
        let defence_potion_duration = self.defence_potion.1;
        let magic_defence_potion_duration = self.magic_defence_potion.1;

        let damage_potion_next_use_countdown = self.damage_potion.3;
        let defence_potion_next_use_countdown = self.defence_potion.3;
        let magic_defence_potion_next_use_countdown = self.magic_defence_potion.3;

        // reduce tick on damage potion if it is currently active.
        if damage_potion_duration != 0 {
            let (potion, mut duration, damage, next_use_countdown) = self.damage_potion;

            duration -= 1;

            // when duration is reduce to 0, remove the stat bonuses and reset damage_potion variable
            if duration == 0 {
                self.damage_potion = (Action::None, 0, 0, next_use_countdown);
                self.enhanced_stats.physical_attack -= damage;
                self.enhanced_stats.magical_attack -= damage;
            } else {
                self.damage_potion = (potion, duration, damage, next_use_countdown);
            }
        }

        // reduce tick on defence potion if it is currently active.
        if defence_potion_duration != 0 {
            let (potion, mut duration, defence, next_use_countdown) = self.defence_potion;

            duration -= 1;

            // when duration is reduce to 0, remove the stat bonuses and reset defence_potion variable
            if duration == 0 {
                self.defence_potion = (Action::None, 0, 0, next_use_countdown);
                self.enhanced_stats.physical_defence -= defence;
            } else {
                self.defence_potion = (potion, duration, defence, next_use_countdown);
            }
        }

        // reduce tick on magic_defence potion if it is currently active.
        if magic_defence_potion_duration != 0 {
            let (potion, mut duration, defence, next_use_countdown) = self.magic_defence_potion;

            duration -= 1;

            // when duration is reduce to 0, remove the stat bonuses and reset magic_defence_potion variable
            if duration == 0 {
                self.magic_defence_potion = (Action::None, 0, 0, next_use_countdown);
                self.enhanced_stats.magical_defence -= defence;
            } else {
                self.magic_defence_potion = (potion, duration, defence, next_use_countdown);
            }
        }

        // reduce tick on damage potion if it is currently active.
        if damage_potion_next_use_countdown != 0 {
            let (potion, duration, damage, mut next_use_countdown) = self.damage_potion;

            next_use_countdown -= 1;

            // when next_use_countdown is reduce to 0, remove the stat bonuses and reset damage_potion variable
            if next_use_countdown == 0 {
                self.damage_potion = (Action::None, 0, 0, 0);
                self.enhanced_stats.physical_attack -= damage;
                self.enhanced_stats.magical_attack -= damage;
            } else {
                self.damage_potion = (potion, duration, damage, next_use_countdown);
            }
        }

        // reduce tick on defence potion if it is currently active.
        if defence_potion_next_use_countdown != 0 {
            let (potion, duration, damage, mut next_use_countdown) = self.damage_potion;

            next_use_countdown -= 1;

            // when next_use_countdown is reduce to 0, remove the stat bonuses and reset damage_potion variable
            if next_use_countdown == 0 {
                self.damage_potion = (Action::None, 0, 0, 0);
                self.enhanced_stats.physical_defence -= damage;
            } else {
                self.damage_potion = (potion, duration, damage, next_use_countdown);
            }
        }

        // reduce tick on magic defence potion if it is currently active.
        if magic_defence_potion_next_use_countdown != 0 {
            let (potion, duration, damage, mut next_use_countdown) = self.damage_potion;

            next_use_countdown -= 1;

            // when next_use_countdown is reduce to 0, remove the stat bonuses and reset damage_potion variable
            if next_use_countdown == 0 {
                self.damage_potion = (Action::None, 0, 0, 0);
                self.enhanced_stats.magical_defence -= damage;
            } else {
                self.damage_potion = (potion, duration, damage, next_use_countdown);
            }
        }

    }
    // Function: Reduced the duration and next_use of spell effects by 1 each turn. Remove the effect when duration is 0. 
    pub fn spell_effect_tick_down(&mut self) {

        let is_stunned = self.check_stun();
        let is_mesmerised = self.check_mesmerise();
        let is_rooted = self.check_root();
        let is_reflection = self.check_reflection();
        let is_confused = self.check_confuse();
        let is_dampened = self.check_dampen();
        let is_angered = self.check_anger();
        let is_serum = self.check_serum();
        let is_hateful = self.check_hate();
        let is_forgetful = self.check_forget();

        let stunned_next_use_counter_is_active = self.check_stun_next_use_counter();
        let mesmerised_next_use_counter_is_active = self.check_mesmerise_next_use_counter();
        let rooted_next_use_counter_is_active = self.check_root_next_use_counter();
        let reflection_next_use_counter_is_active = self.check_reflection_next_use_counter();
        let confused_next_use_counter_is_active = self.check_confuse_next_use_counter();
        let dampened_next_use_counter_is_active = self.check_dampen_next_use_counter();
        let angered_next_use_counter_is_active = self.check_anger_next_use_counter();
        let serum_next_use_counter_is_active = self.check_serum_next_use_counter();
        let hateful_next_use_counter_is_active = self.check_hate_next_use_counter();
        let forgetful_next_use_counter_is_active = self.check_forget_next_use_counter();
        let resurrect_next_use_counter_is_active = self.check_resurrect_next_use_counter();
        
        // reduce stun duration by 1
        if is_stunned {
            let (action, duration, damage, next_use_counter) = self.stun;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.stun = (Action::None, 0, 0, next_use_counter)
            } else {
                self.stun = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce stun next_use_counter by 1
        if stunned_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.stun;

            self.stun = (action, duration, damage, next_use_counter -1)
        }


        // reduce mesmerise duration by 1
        if is_mesmerised {
            let (action, duration, damage, next_use_counter) = self.mesmerise;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.mesmerise = (Action::None, 0, 0, next_use_counter)
            } else {
                self.mesmerise = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce mesmerise next_use_counter by 1
        if mesmerised_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.mesmerise;

            self.mesmerise = (action, duration, damage, next_use_counter -1)
        }


        // reduce root duration by 1
        if is_rooted {
            let (action, duration, damage, next_use_counter) = self.root;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.root = (Action::None, 0, 0, next_use_counter)
            } else {
                self.root = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce root next_use_counter by 1
        if rooted_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.root;

            self.root = (action, duration, damage, next_use_counter -1)
        }


        // reduce reflection duration by 1
        if is_reflection {
            let (action, duration, damage, next_use_counter) = self.reflection;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.reflection = (Action::None, 0, 0, next_use_counter)
            } else {
                self.reflection = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce reflection next_use_counter by 1
        if reflection_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.reflection;

            self.reflection = (action, duration, damage, next_use_counter -1)
        }


        // reduce confuse duration by 1
        if is_confused {
            let (action, duration, damage, next_use_counter) = self.confuse;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.confuse = (Action::None, 0, 0, next_use_counter)
            } else {
                self.confuse = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce confuse next_use_counter by 1
        if confused_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.confuse;

            self.confuse = (action, duration, damage, next_use_counter -1)
        }


        // reduce dampen duration by 1
        if is_dampened {
            let (action, duration, damage, next_use_counter) = self.dampen;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.dampen = (Action::None, 0, 0, next_use_counter)
            } else {
                self.dampen = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce dampen next_use_counter by 1
        if dampened_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.dampen;

            self.dampen = (action, duration, damage, next_use_counter -1)
        }


        // reduce anger duration by 1
        if is_angered {
            let (action, duration, damage, next_use_counter) = self.anger;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.anger = (Action::None, 0, 0, next_use_counter)
            } else {
                self.anger = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce anger next_use_counter by 1
        if angered_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.anger;

            self.anger = (action, duration, damage, next_use_counter -1)
        }


        // reduce serum duration by 1
        if is_serum {
            let (action, duration, damage, next_use_counter) = self.serum;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.serum = (Action::None, 0, 0, next_use_counter)
            } else {
                self.serum = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce serum next_use_counter by 1
        if serum_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.serum;

            self.serum = (action, duration, damage, next_use_counter -1)
        }


        // reduce hate duration by 1
        if is_hateful {
            let (action, duration, damage, next_use_counter) = self.hate;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.hate = (Action::None, 0, 0, next_use_counter)
            } else {
                self.hate = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce hate next_use_counter by 1
        if hateful_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.hate;

            self.hate = (action, duration, damage, next_use_counter -1)
        }


        // reduce forget duration by 1
        if is_forgetful {
            let (action, duration, damage, next_use_counter) = self.forget;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.forget = (Action::None, 0, 0, next_use_counter)
            } else {
                self.forget = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce forget next_use_counter by 1
        if forgetful_next_use_counter_is_active {

            let (action, duration, damage, next_use_counter) = self.forget;

            self.forget = (action, duration, damage, next_use_counter -1)
        }


        // reduce resurrect next_use_counter by 1
        if resurrect_next_use_counter_is_active {
            self.resurrect -= 1
        }
    }

    pub fn ability_effect_tick_down(&mut self) {

        let is_crushed = self.check_crush();
        let is_interrupted = self.check_interrupt();
        let is_fury = self.check_fury();
        let is_protected = self.check_protect();
        
        let crush_next_use_counter_is_active = self.check_crush_next_use_counter();
        let interrupt_next_use_counter_is_active = self.check_interrupt_next_use_counter();
        let fury_next_use_counter_is_active = self.check_fury_next_use_counter();
        let protect_next_use_counter_is_active = self.check_protect_next_use_counter();

        let flurry_next_use_counter_is_active = self.check_flurry_next_use_counter();
        let heavy_blow_next_use_counter_is_active = self.check_heavy_blow_next_use_counter();
        
    
        // reduce crush duration by 1
        if is_crushed {
            let (action, duration, damage, next_use_counter) = self.crush;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {
                self.crush = (Action::None, 0, 0, next_use_counter)
            } else {
                self.crush = (action, duration - 1, damage, next_use_counter);
            }
        }
        // reduce crush next_use_counter by 1
        if crush_next_use_counter_is_active {
    
            let (action, duration, damage, next_use_counter) = self.crush;
    
            self.crush = (action, duration, damage, next_use_counter -1)
        }


        // reduce interrupt duration by 1
        if is_interrupted {
            let (action, duration, debuff, next_use_counter) = self.interrupt;
            
            // when duration is 1, remove the stat bonuses and reset interrupt variable
            if duration == 1 {
                let magery_reduction: u16 = self.interrupt.2;
                self.enhanced_stats.magery += magery_reduction;
                
                self.interrupt = (Action::None, 0, 0, next_use_counter)
            } else {
                self.interrupt = (action, duration - 1, debuff, next_use_counter);
            }
        }
        // reduce interrupt next_use_counter by 1
        if interrupt_next_use_counter_is_active {
    
            let (action, duration, debuff, next_use_counter) = self.interrupt;
    
            self.interrupt = (action, duration, debuff, next_use_counter -1)
        }


        // reduce fury duration by 1
        if is_fury {
            let (action, duration, damage_increase, defence_decrease, next_use_counter) = self.fury;
            
            // when duration is 1, remove the stat bonuses and reset damage_potion variable
            if duration == 1 {

                self.enhanced_stats.physical_attack -= damage_increase;
                self.enhanced_stats.physical_defence -= defence_decrease;

                self.fury = (Action::None, 0, 0, 0, next_use_counter)
            } else {
                self.fury = (action, duration - 1, damage_increase, defence_decrease, next_use_counter);
            }
        }
        // reduce fury next_use_counter by 1
        if fury_next_use_counter_is_active {
    
            let (action, duration, damage_increase, defence_decrease, next_use_counter) = self.fury;
    
            self.fury = (action, duration, damage_increase, defence_decrease, next_use_counter -1)
        }


        // reduce protect duration by 1
        if is_protected {
            let (ability_level, duration, character_type, next_use_counter) = self.protect;
            
            // when duration is 1, reset CharacterType to None
            if duration == 1 {

                self.protect = (Action::None, 0, CharacterType::None, next_use_counter)
            } else {
                self.protect = (ability_level, duration - 1, character_type, next_use_counter);
            }
        }
        // reduce protect next_use_counter by 1
        if protect_next_use_counter_is_active {
    
            let (ability_level, duration, character_type, next_use_counter) = self.protect;
    
            self.protect = (ability_level, duration, character_type, next_use_counter -1)
        }


        // reduce heavy blow duration by 1
        if flurry_next_use_counter_is_active {
    
            self.flurry -= 1;
        }


        // reduce heavy blow duration by 1
        if heavy_blow_next_use_counter_is_active {
    
            self.heavy_blow -= 1;
        }
    }
}


// check for active duration on passive effects
impl Player {
    pub fn check_bandage(&self) -> bool {
        if self.action == Action::Bandage {
            return true
        } else {
            return false
        }
    }
    pub fn check_meditate(&self) -> bool {
        if self.action == Action::Meditate {
            return true
        } else {
            return false
        }
    }
    pub fn check_rest(&self) -> bool {
        if self.action == Action::Rest {
            return true
        } else {
            return false
        }
    }
}


// check for active duration on spell effects
impl Player {
    pub fn check_stun(&self) -> bool {
        if self.stun.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_mesmerise(&self) -> bool {
        if self.mesmerise.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_root(&self) -> bool {
        if self.root.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_confuse(&self) -> bool {
        if self.confuse.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_dampen(&self) -> bool {
        if self.dampen.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_anger(&self) -> bool {
        if self.anger.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_serum(&self) -> bool {
        if self.serum.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_hate(&self) -> bool {
        if self.hate.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_forget(&self) -> bool {
        if self.forget.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_reflection(&self) -> bool {
        if self.reflection.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_poison(&self) -> bool {
        if self.poison.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_recover(&self) -> bool {
        if self.recover.1 != 0 {
            return true
        } else {
            return false
        }
    }
}


// check for active duration on ability effects
impl Player {
    pub fn check_bleed(&self) -> bool {
        if self.bleed.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_exhaust(&self) -> bool {
        if self.exhaust.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_mana_drain(&self) -> bool {
        if self.mana_drain.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_crush(&self) -> bool {
        if self.crush.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_interrupt(&self) -> bool {
        if self.interrupt.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_fury(&self) -> bool {
        if self.fury.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_protect(&self) -> bool {
        if self.protect.1 != 0 {
            return true
        } else {
            return false
        }
    }
}


// check for active duration on potion effects
impl Player {
    pub fn check_damage_potion(&self) -> bool {
        if self.damage_potion.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_defence_potion(&self) -> bool {
        if self.defence_potion.1 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_magic_defence_potion(&self) -> bool {
        if self.magic_defence_potion.1 != 0 {
            return true
        } else {
            return false
        }
    }
}


// check for next_use_counter on spells effects
impl Player {
    pub fn check_stun_next_use_counter(&self) -> bool {
        if self.stun.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_mesmerise_next_use_counter(&self) -> bool {
        if self.mesmerise.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_root_next_use_counter(&self) -> bool {
        if self.root.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_confuse_next_use_counter(&self) -> bool {
        if self.confuse.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_dampen_next_use_counter(&self) -> bool {
        if self.dampen.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_anger_next_use_counter(&self) -> bool {
        if self.anger.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_serum_next_use_counter(&self) -> bool {
        if self.serum.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_hate_next_use_counter(&self) -> bool {
        if self.hate.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_forget_next_use_counter(&self) -> bool {
        if self.forget.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_reflection_next_use_counter(&self) -> bool {
        if self.reflection.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_resurrect_next_use_counter(&self) -> bool {
        if self.resurrect != 0 {
            return true
        } else {
            return false
        }
    }
}


// check for next_use_counter on ability effects
impl Player {
    // pub fn check_bleed_next_use_counter(&self) -> bool {
    //     if self.bleed[3] != 0 {
    //         return true
    //     } else {
    //         return false
    //     }
    // }
    // pub fn check_exhaust_next_use_counter(&self) -> bool {
    //     if self.exhaust[3] != 0 {
    //         return true
    //     } else {
    //         return false
    //     }
    // }
    // pub fn check_mana_drain_next_use_counter(&self) -> bool {
    //     if self.mana_drain[3] != 0 {
    //         return true
    //     } else {
    //         return false
    //     }
    // }
    pub fn check_crush_next_use_counter(&self) -> bool {
        if self.crush.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_interrupt_next_use_counter(&self) -> bool {
        if self.interrupt.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_fury_next_use_counter(&self) -> bool {
        if self.fury.4 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_protect_next_use_counter(&self) -> bool {
        if self.protect.3 != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_flurry_next_use_counter(&self) -> bool {
        if self.flurry != 0 {
            return true
        } else {
            return false
        }
    }
    pub fn check_heavy_blow_next_use_counter(&self) -> bool {
        if self.heavy_blow != 0 {
            return true
        } else {
            return false
        }
    }
}

impl Player {
    pub fn save_player(&self, file_name: &str) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/".to_owned() + file_name + ".json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
    pub fn _save_generated_creature(&self, file_path: String) {
        println!("FILEPATH: {}", file_path);
        ::serde_json::to_writer(&File::create(file_path).unwrap(), self).unwrap();
    }
}



impl Player {

    pub fn add_stats_from_items(& mut self, item: Item) {
        
        // base stats
        self.enhanced_stats.health += item.health;
        self.enhanced_stats.mana += item.mana;
        self.enhanced_stats.stamina += item.stamina;

        // max stats
        self.max_health = self.enhanced_stats.health;
        self.max_mana = self.enhanced_stats.mana;
        self.max_stamina = self.enhanced_stats.stamina;
    
        // battle stats
        self.enhanced_stats.physical_attack += item.physical_attack;
        self.enhanced_stats.physical_defence += item.physical_defence;
        self.enhanced_stats.magical_attack += item.magical_attack;
        self.enhanced_stats.magical_defence += item.magical_defence;
    
        // recovery stats
        self.enhanced_stats.vitality += item.vitality;
        self.enhanced_stats.wisdom += item.wisdom;
        self.enhanced_stats.endurance += item.endurance;
    
        // hit chance stats
        self.enhanced_stats.accuracy += item.accuracy;
        self.enhanced_stats.magery += item.magery;
    
        // miss chance stats
        self.enhanced_stats.evasion += item.evasion;
        self.enhanced_stats.resist += item.resist;
    
        // non-battle stats
        self.enhanced_stats.blacksmithing += item.blacksmithing;
        self.enhanced_stats.alchemy += item.alchemy;
        self.enhanced_stats.spellcrafting += item.spellcrafting;
        self.enhanced_stats.runecarving += item.runecarving;

    }


    pub fn recalculate_stats(& mut self) {

        // base stats
        self.enhanced_stats.health = self.base_stats.health;
        self.enhanced_stats.mana = self.base_stats.mana;
        self.enhanced_stats.stamina = self.base_stats.stamina;

        self.enhanced_stats.strength = self.base_stats.strength;
        self.enhanced_stats.intellect = self.base_stats.intellect;
        self.enhanced_stats.dexterity = self.base_stats.dexterity;

        // max stats
        self.max_health = self.base_stats.health;
        self.max_mana = self.base_stats.mana;
        self.max_stamina = self.base_stats.stamina;

        // battle stats
        self.enhanced_stats.physical_attack = self.base_stats.physical_attack;
        self.enhanced_stats.physical_defence = self.base_stats.physical_defence;
        self.enhanced_stats.magical_attack = self.base_stats.magical_attack;
        self.enhanced_stats.magical_defence = self.base_stats.magical_defence;
        self.enhanced_stats.speed = self.base_stats.speed;
        self.enhanced_stats.critical = self.base_stats.critical;
    
        // recovery stats
        self.enhanced_stats.vitality = self.base_stats.vitality;
        self.enhanced_stats.wisdom = self.base_stats.wisdom;
        self.enhanced_stats.endurance = self.base_stats.endurance;
    
        // hit chance stats
        self.enhanced_stats.accuracy = self.base_stats.accuracy;
        self.enhanced_stats.magery = self.base_stats.magery;
    
        // miss chance stats
        self.enhanced_stats.evasion = self.base_stats.evasion;
        self.enhanced_stats.resist = self.base_stats.resist;
    
        // non-battle stats
        self.enhanced_stats.blacksmithing = self.base_stats.blacksmithing;
        self.enhanced_stats.alchemy = self.base_stats.alchemy;
        self.enhanced_stats.spellcrafting = self.base_stats.spellcrafting;
        self.enhanced_stats.runecarving = self.base_stats.runecarving;
        


        // -- apply stat bonuses from equipment
        match self.left_hand.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.right_hand.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.head.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.chest.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.hands.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.legs.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.feet.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.ring.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.necklace.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.belt.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.trinket.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
    }

    // Function recalculates stats during battle. This function does not overwrite enhanced_stats.health, enhanced_stats.mana and enhanced_stats.stamina so player health is not changed unexpectedly during battle
    pub fn recalculate_stats_during_battle(& mut self) {

        // base stats
        // self.enhanced_stats.health = self.base_stats.health;
        // self.enhanced_stats.mana = self.base_stats.mana;
        // self.enhanced_stats.stamina = self.base_stats.stamina;

        self.enhanced_stats.strength = self.base_stats.strength;
        self.enhanced_stats.intellect = self.base_stats.intellect;
        self.enhanced_stats.dexterity = self.base_stats.dexterity;

        // max stats
        self.max_health = self.base_stats.health;
        self.max_mana = self.base_stats.mana;
        self.max_stamina = self.base_stats.stamina;

        // battle stats
        self.enhanced_stats.physical_attack = self.base_stats.physical_attack;
        self.enhanced_stats.physical_defence = self.base_stats.physical_defence;
        self.enhanced_stats.magical_attack = self.base_stats.magical_attack;
        self.enhanced_stats.magical_defence = self.base_stats.magical_defence;
        self.enhanced_stats.speed = self.base_stats.speed;
        self.enhanced_stats.critical = self.base_stats.critical;
    
        // recovery stats
        self.enhanced_stats.vitality = self.base_stats.vitality;
        self.enhanced_stats.wisdom = self.base_stats.wisdom;
        self.enhanced_stats.endurance = self.base_stats.endurance;
    
        // hit chance stats
        self.enhanced_stats.accuracy = self.base_stats.accuracy;
        self.enhanced_stats.magery = self.base_stats.magery;
    
        // miss chance stats
        self.enhanced_stats.evasion = self.base_stats.evasion;
        self.enhanced_stats.resist = self.base_stats.resist;
    
        // non-battle stats
        self.enhanced_stats.blacksmithing = self.base_stats.blacksmithing;
        self.enhanced_stats.alchemy = self.base_stats.alchemy;
        self.enhanced_stats.spellcrafting = self.base_stats.spellcrafting;
        self.enhanced_stats.runecarving = self.base_stats.runecarving;
        


        // -- apply stat bonuses from equipment
        match self.left_hand.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.right_hand.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.head.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.chest.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.hands.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.legs.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.feet.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.ring.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.necklace.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.belt.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
        match self.trinket.clone() {
            Equipment::Item {item} => self.add_stats_from_items(item),
            Equipment::None => {},
        };
    }
}

impl Player {

    pub fn get_equipped_item(&self, slot_reference: u32) -> Item {
        let equipped_item = match slot_reference {
            0 => { self.left_hand.clone() },
            1 => { self.right_hand.clone() },
            2 => { self.head.clone() },
            3 => { self.chest.clone() },
            4 => { self.hands.clone() },
            5 => { self.legs.clone() },
            6 => { self.feet.clone() },
            7 => { self.ring.clone() },
            8 => { self.necklace.clone() },
            9 => { self.belt.clone() },
            10 => { self.trinket.clone() },
            _ => { Equipment::None },
        };

        match equipped_item {
            Equipment::Item {item} => item,
            Equipment::None => Item::empty_item()
        }
    }

    // pub fn unequip_item_ui(& mut self, mut inventory: Inventory, slot_reference: u32) -> (Player, Inventory) {
    pub fn unequip_item_ui(& mut self, mut inventory: Inventory, slot_reference: u32) {

        let equipment = match slot_reference {
            0 => { self.left_hand.clone() },
            1 => { self.right_hand.clone() },
            2 => { self.head.clone() },
            3 => { self.chest.clone() },
            4 => { self.legs.clone() },
            5 => { self.hands.clone() },
            6 => { self.feet.clone() },
            7 => { self.ring.clone() },
            8 => { self.necklace.clone() },
            9 => { self.belt.clone() },
            10 => { self.trinket.clone() },
            _ => { Equipment::None },
        };

        match equipment {
            Equipment::Item {item} => inventory.insert_item(item),
            Equipment::None => {}
        }

        // unequip item from slot
        match slot_reference {
            0 => { self.left_hand = Equipment::None },
            1 => { self.right_hand = Equipment::None },
            2 => { self.head = Equipment::None },
            3 => { self.chest = Equipment::None },
            4 => { self.legs = Equipment::None },
            5 => { self.hands = Equipment::None },
            6 => { self.feet = Equipment::None },
            7 => { self.ring = Equipment::None },
            8 => { self.necklace = Equipment::None },
            9 => { self.belt = Equipment::None },
            10 => { self.trinket = Equipment::None },
            _ => {}
        };

        self.recalculate_stats();
        self.save_player(self.name.as_str());
        // inventory
        // (self.clone(), inventory)
    }
}

impl Player {
    pub fn get_left_hand(&self) -> Item {
        if let Equipment::Item{item} = self.left_hand.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_right_hand(&self) -> Item {
        if let Equipment::Item{item} = self.right_hand.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_head(&self) -> Item {
        if let Equipment::Item{item} = self.head.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_chest(&self) -> Item {
        if let Equipment::Item{item} = self.chest.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_hands(&self) -> Item {
        if let Equipment::Item{item} = self.hands.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_legs(&self) -> Item {
        if let Equipment::Item{item} = self.legs.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_feet(&self) -> Item {
        if let Equipment::Item{item} = self.feet.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_ring(&self) -> Item {
        if let Equipment::Item{item} = self.ring.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_necklace(&self) -> Item {
        if let Equipment::Item{item} = self.necklace.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_belt(&self) -> Item {
        if let Equipment::Item{item} = self.belt.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
    pub fn get_trinket(&self) -> Item {
        if let Equipment::Item{item} = self.trinket.clone() {
            item
        } else {
            Item::empty_item()
        }
    }
}


// procs
impl Player {
    pub fn check_item_for_proc(&self, slot: &str) -> bool {

        match slot {
            "left_hand" => match self.left_hand.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "right_hand" => match self.right_hand.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "head" => match self.head.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "chest" => match self.chest.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "hands" => match self.hands.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "legs" => match self.legs.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "feet" => match self.feet.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "ring" => match self.ring.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "necklace" => match self.necklace.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "belt" => match self.belt.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            },
            "trinket" => match self.trinket.clone() {
                Equipment::None => false,
                Equipment::Item {item} => {
                    if item.proc.as_str() != "" {
                        true
                    } else {
                        false
                    }
                }
            }
            _ => false
        }
    }

    pub fn _get_equipped_item_using_slot_str(&self, slot: &str) -> Item {

        match slot {
            "left_hand" => match self.left_hand.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "right_hand" => match self.right_hand.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "head" => match self.head.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "chest" => match self.chest.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "hands" => match self.hands.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "legs" => match self.legs.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "feet" => match self.feet.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "ring" => match self.ring.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "necklace" => match self.necklace.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "belt" => match self.belt.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            },
            "trinket" => match self.trinket.clone() {
                Equipment::None => Item::empty_item(),
                Equipment::Item {item} => item
            }
            _ => Item::empty_item()
        }
    }
}


#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq, Hash)]
pub struct Stats {
    
    // main stats
    pub health: u32,
    pub mana: u32,
    pub stamina: u32,

    pub strength: u16,
    pub intellect: u16,
    pub dexterity: u16,

    // battle stats
    pub physical_attack: u32,
    pub physical_defence: u32,
    pub magical_attack: u32,
    pub magical_defence: u32,
    pub speed: u32,
    pub critical: u16,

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

    // non-battle stats
    pub blacksmithing: u16,
    pub alchemy: u16,
    pub spellcrafting: u16,
    pub runecarving: u16
}


// function used to create a static variable in main.rs
pub const fn new_stats() -> Stats {

    Stats {

        // main stats
        health: 30,
        mana: 30,
        stamina: 30,

        strength: 10,
        intellect: 10,
        dexterity: 10,

        // battle stats
        physical_attack: 1,
        physical_defence: 1,
        magical_attack: 1,
        magical_defence: 1,
        speed: 1,
        critical: 100,

        // recovery stats
        vitality: 1,
        wisdom: 1,
        endurance: 1,

        // hit chance stats
        accuracy: 500,
        magery: 500,

        // miss chance stats
        evasion: 100,
        resist: 100,

        // non-battle stats
        blacksmithing: 200,
        alchemy: 10,
        spellcrafting: 10,
        runecarving: 10
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, Component)]
pub enum Speciality {
    Normal,
    Wizard,
    Warrior,
    Warlord
}