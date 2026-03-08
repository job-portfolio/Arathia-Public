use rand::{thread_rng, Rng};

use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;
use bevy::utils::Duration;
use bevy_inspector_egui::{Inspectable, RegisterInspectable};

use crate::ui::ui_constants::*;

use crate::ui_debug::ENABLE_INSPECTOR;
use crate::ui_graphics::{AnimatedSprite, FacingDirection, GraphicsHandles, PlayerAnimations};
use crate::world::logic::load_map::{TileCollider, WildSpawn}; // ExitToInventoryEvent, ExitEvent, Door, 
use crate::arathia::GameState;

use crate::world::collisions::nexus::nexus_portal_collisions;


#[derive(Clone, Inspectable)]
pub struct CombatEvent;

#[derive(Clone, Inspectable)]
pub struct InventoryEvent;

#[derive(Component, Inspectable)]
pub struct Player {
    pub current_direction: FacingDirection,
    speed: f32,
    pub hitbox_size: f32,
    just_moved: bool,
    pub active: bool,
}

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct EncounterTracker {
    timer: Timer,
    min_time: f32,
    max_time: f32,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_startup_system(spawn_player)
            .add_event::<CombatEvent>()
            .add_event::<InventoryEvent>()
            // .add_system(fadeout::<CombatEvent>)  // FIX: 5
            // .add_system(fadeout::<InventoryEvent>) // FIX: 6
            .add_system(start_combat)
            

            // -------------
            // --- Nexus
            // -------------
            
            .add_system_set(
                SystemSet::on_enter(GameState::Nexus)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Nexus)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )
            .add_system_set(
                SystemSet::on_update(GameState::Nexus)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(nexus_portal_collisions::realm_0_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_1_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_2_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_3_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_4_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_5_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_6_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_7_collision.after("movement"))
                    .with_system(nexus_portal_collisions::realm_8_collision.after("movement"))
                    // .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )


            // -----------------
            // --- Realm 0 Training Arena
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArena)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArena)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArena)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )


            // -----------------
            // --- Realm 1 Beast
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeast)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeast)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeast)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDark)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDark)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDark)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquatic)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquatic)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquatic)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElemental)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElemental)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElemental)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemon)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemon)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemon)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoid)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoid)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoid)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndead)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndead)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndead)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragon)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragon)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragon)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------------------------------------------------

            // -----------------
            // --- Realm 0 Training Arena RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 0 Training Arena RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 0 Training Arena RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 0 Training Arena RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 0 Training Arena RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )



            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 1 Beast RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmBeastFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmBeastFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmBeastFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )



            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 2 Dark RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDarkFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDarkFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDarkFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )
            


            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 3 Aquatic RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmAquaticFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmAquaticFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )



            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 4 Elemental RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )
            


            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDemonFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 5 Demon RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDemonFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDemonFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmAquaticFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )



            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 6 Humanoid RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmHumanoidFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmHumanoidFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmHumanoidFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )


            
            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 7 Undead RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmUndeadFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmUndeadFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmUndeadFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )



            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 1
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor1)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor1)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor1)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 2
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor2)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor2)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor2)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 3
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor3)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor3)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor3)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 4
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor4)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor4)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor4)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 5
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor5)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor5)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor5)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 6
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor6)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor6)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor6)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 7
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor7)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor7)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor7)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 8
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor8)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor8)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor8)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 9
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor9)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor9)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor9)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )

            // -----------------
            // --- Realm 8 Dragon RaceType Zone: Floor 10
            // -----------------

            .add_system_set(
                SystemSet::on_enter(GameState::RealmDragonFloor10)
                    .with_system(reset_input)
                    .with_system(show_player),
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDragonFloor10)
                    .with_system(basic_player_movement.label("movement"))
                    .with_system(grass_collision.after("movement"))
                    .with_system(camera_follow.after("movement"))
                    // .with_system(access_inventory.after("movement"))   // this actives keyboard command I (hold I key)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDragonFloor10)
                    .with_system(hide_player)
                    .with_system(reset_input),
            )
            ;

        if ENABLE_INSPECTOR {
            app.register_inspectable::<Player>()
                .register_inspectable::<CombatEvent>()
                .register_inspectable::<InventoryEvent>()
                .register_type::<EncounterTracker>();
        }
    }
}

fn start_combat(mut combat_event: EventReader<CombatEvent>, mut state: ResMut<State<GameState>>) {
    if let Some(_event) = combat_event.iter().next() {
        state
            .set(GameState::Battle).expect("start_combat failed to change GameState to Battle");
    }
}


// fn access_inventory(
//     keyboard: Res<Input<KeyCode>>, 
//     mut player_query: Query<(&mut Player, &mut Transform)>,
//     mut commands: Commands,
//     ascii: Res<AsciiSheet>,
//     mut inventory_event: EventReader<InventoryEvent>, 
//     mut state: ResMut<State<GameState>>
// ) {
//     if keyboard.pressed(KeyCode::I) {
        
//         let (mut player, _player_transform) = player_query.single_mut();
//         player.active = false;

//         if let Some(_event) = inventory_event.iter().next() {
//             state
//                 .set(GameState::Inventory)
//                 .expect("Failed to change state");
//         }
//         create_fadeout(&mut commands, ascii.clone(), InventoryEvent, 0.3);
//     }
// }


fn basic_player_movement(
    keyboard: Res<Input<KeyCode>>,
    time: Res<Time>,
    mut player_query: Query<(&mut Player, &mut Transform)>,
    wall_query: Query<&Transform, (Without<Player>, With<TileCollider>)>,
) {
    let (mut player, mut transform) = player_query.single_mut();

    player.just_moved = false;
    
    if !player.active {
        return;
    }

    let to_move = player.speed * time.delta_seconds() * TILE_SIZE;

    let mut target_y = 0.0;
    if keyboard.pressed(KeyCode::W) {
        player.current_direction = FacingDirection::Up;
        target_y = to_move;
    }
    if keyboard.pressed(KeyCode::S) {
        player.current_direction = FacingDirection::Down;
        target_y = -to_move;
    }

    let mut target_x = 0.0;
    if keyboard.pressed(KeyCode::A) {
        player.current_direction = FacingDirection::Left;
        target_x = -to_move;
    }
    if keyboard.pressed(KeyCode::D) {
        player.current_direction = FacingDirection::Right;
        target_x = to_move;
    }

    //Check if x movement is valid
    let target = transform.translation + Vec3::new(target_x, 0.0, 0.0);
    if wall_collision_check(target, &player, &wall_query) {
        transform.translation = target;
        if target_x != 0.0 {
            player.just_moved = true;
        }
    }

    //Check if y movement is valid
    let target = transform.translation + Vec3::new(0.0, target_y, 0.0);
    if wall_collision_check(target, &player, &wall_query) {
        transform.translation = target;
        if target_y != 0.0 {
            player.just_moved = true;
        }
    }
}

//Hack : https://github.com/bevyengine/bevy/issues/1700#issuecomment-803356041
// https://bevy-cheatbook.github.io/programming/states.html#with-input
fn reset_input(mut keyboard_input: ResMut<Input<KeyCode>>) {
    keyboard_input.clear();
}

fn wall_collision_check(
    target_player_pos: Vec3,
    player: &Player,
    wall_query: &Query<&Transform, (Without<Player>, With<TileCollider>)>,
) -> bool {
    for wall_trans in wall_query.iter() {
        let collision = collide(
            target_player_pos,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            wall_trans.translation,
            Vec2::splat(TILE_SIZE),
        );
        if collision.is_some() {
            return false;
        }
    }
    true
}

fn grass_collision(
    mut player_query: Query<(&Player, &mut EncounterTracker, &Transform)>,
    wall_query: Query<(&Transform, &WildSpawn), Without<Player>>,
    time: Res<Time>,
    mut game_state: ResMut<State<GameState>>,
    // mut commands: Commands,
    // ascii: Res<AsciiSheet>,
    // mut exit_event: EventWriter<ExitEvent>,
    // mut state: ResMut<State<GameState>>,
) {
    let (player, mut encounter, player_transform) = player_query.single_mut();
    if !player.just_moved {
        return;
    }

    for (spawn_transform, _) in wall_query.iter() {
        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            spawn_transform.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {
            encounter.timer.tick(time.delta());
            break;
        }
    }

    if encounter.timer.just_finished() {
        encounter.timer.reset();

        //Get random time for next spawn
        let mut rng = thread_rng();
        let next_time: f32 = rng.gen_range(encounter.min_time..encounter.max_time);
        encounter
            .timer
            .set_duration(Duration::from_secs_f32(next_time));
        
        // enter battle
        if game_state.current().clone() != GameState::Battle {
            game_state.set(GameState::Battle).expect("grass_collision failed to change GameState to Battle");
        }
        // create_fadeout(&mut commands, ascii.clone(), CombatEvent, 0.3);

    }
}

fn hide_player(
    mut player_query: Query<&mut Visibility, With<Player>>,
    //Seperate children query to handle players without children
    player_children_query: Query<&Children, With<Player>>,
    mut child_query: Query<&mut Visibility, Without<Player>>,
) {
    let mut visibility = player_query.single_mut();

    visibility.is_visible = false;
    for children in player_children_query.iter() {
        for child in children.iter() {
            if let Ok(mut child_visibility) = child_query.get_mut(*child) {
                child_visibility.is_visible = false;
            }
        }
    }
}

fn show_player(
    mut player_query: Query<&mut Visibility, With<Player>>,
    //Seperate children query to handle players without children
    player_children_query: Query<&Children, With<Player>>,
    mut child_query: Query<&mut Visibility, Without<Player>>,
) {
    let mut visibility = player_query.single_mut();
    visibility.is_visible = true;

    for children in player_children_query.iter() {
        for child in children.iter() {
            if let Ok(mut child_visibility) = child_query.get_mut(*child) {
                child_visibility.is_visible = true;
            }
        }
    }
}


pub fn spawn_player(
    mut commands: Commands,
    graphics: Res<GraphicsHandles>,
    animations: Res<PlayerAnimations>,
) {
    let mut sprite = TextureAtlasSprite::new(animations.walk_down[0]);
    sprite.custom_size = Some(Vec2::splat(TILE_SIZE));

    commands
        .spawn_bundle(SpriteSheetBundle {
            sprite: sprite,
            texture_atlas: graphics.characters.clone(),
            transform: Transform {
                // translation: Vec3::new(12.0 * TILE_SIZE, -2.0 * TILE_SIZE, 900.0),
                // translation: Vec3::new(12.0 * TILE_SIZE, -5.0 * TILE_SIZE, 900.0),
                translation: Vec3::new(3.0 * TILE_SIZE, -5.0 * TILE_SIZE, 900.0),
                ..Default::default()
            },
            ..Default::default()
        })
        .insert(Name::new("Player"))
        .insert(Player {
            current_direction: FacingDirection::Down,
            // speed: 6.0,
            // speed: 20.0,
            speed: 10.0,
            hitbox_size: 0.90,
            just_moved: false,
            active: true,
        })
        .insert(AnimatedSprite {
            current_frame: 0,
            timer: Timer::from_seconds(0.2, true),
        })
        .insert(EncounterTracker {
            timer: Timer::from_seconds(1.0, true),
            min_time: 0.5,
            max_time: 2.5,
        });
}

fn camera_follow(
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    player_query: Query<(&Player, &Transform)>,
) {
    let mut cam_transform = camera_query.single_mut();
    let (_, player_transform) = player_query.single();

    cam_transform.translation.x = player_transform.translation.x;
    cam_transform.translation.y = player_transform.translation.y;

    // println!("X: {} || Y: {}", player_transform.translation.x, player_transform.translation.y);
}
