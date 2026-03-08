use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

// use crate::ui_ascii::{spawn_ascii_sprite, AsciiSheet};
use crate::ui_player::Player;

#[derive(Component, Inspectable)]
pub struct ScreenFade<T> {
    pub alpha: f32,
    pub sent: bool,
    //Fires when screen is completely black
    pub event: T,
}

// //XXX how to assert that T has a system registered to match the fadeout
// pub fn create_fadeout<T: 'static + std::marker::Send + std::marker::Sync + Clone>(
//     commands: &mut Commands,
//     ascii: AsciiSheet,
//     event: T,
//     _fade_time: f32,
// ) {
//     let screen_fade = spawn_ascii_sprite(
//         commands,
//         &ascii,
//         0,
//         Color::rgba(0.0, 0.0, 0.0, 0.0),
//         Vec3::new(0.0, 0.0, 999.9),
//         Vec3::splat(100.0),
//     );
//     commands
//         .entity(screen_fade)
//         .insert(ScreenFade {
//             alpha: 0.0,
//             sent: false,
//             event: event,
//         })
//         .insert(Name::new("Fadeout"));
// }

//T is the event to fire when the screen is compeletly black
pub fn _fadeout<T: 'static + std::marker::Send + std::marker::Sync + Clone>(
    mut commands: Commands,
    mut player_query: Query<&mut Player>,
    mut fade_query: Query<(
        Entity,
        &mut ScreenFade<T>,
        &mut TextureAtlasSprite,
    )>,
    _time: Res<Time>,
    mut event: EventWriter<T>,
) {
    let mut player = player_query.single_mut();
    
    for (entity, mut fade, mut _sprite) in fade_query.iter_mut() {

        player.active = false;

        // ----
        // code replaced the below to bypass the timer. Fadeout was not working due to timer not incrementing.
        event.send(fade.event.clone());
        fade.sent = true;

        commands.entity(entity).despawn_recursive();
        player.active = true;
        // ----

        // let mut timer = timer.time.clone();     // Fix 15 C

        // timer.tick(time.delta());

        // if timer.percent() < 0.5 {
        //     fade.alpha = timer.percent() * 2.0;
        // } else {
        //     fade.alpha = timer.percent_left() * 2.0;
        // }
        // sprite.color.set_a(fade.alpha);

        // if timer.percent() > 0.5 && !fade.sent {
        //     event.send(fade.event.clone());
        //     fade.sent = true;
        // }

        // if timer.just_finished() {
        //     commands.entity(entity).despawn_recursive();
        //     player.active = true;
        // }
    }
}
