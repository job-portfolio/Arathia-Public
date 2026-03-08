
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::labels;

use crate::FEED;



#[derive(Component, Inspectable)]
pub struct FeedWindow;

#[derive(Component)]
struct FeedTextfield;





// ----------------------------------------------
// Function builds Battle feed

pub fn build_feed_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH + 170.0), Val::Px(INVENTORY_PANEL_HEIGHT_NEW + 10.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + 100.0 + 10.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("FeedWindow"))
        .insert(FeedWindow)


        .with_children(|parent| {

            // Feed Panel: Fill background
            parent  
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {
                    
                    let font_size = 15.0;
                    
                    let button_absolute_left = 5.0;
                    let mut button_absolute_bottom = 5.0;

                    unsafe {

                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_35.as_str(), &FEED.colour_35, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_34.as_str(), &FEED.colour_34, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                        button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_33.as_str(), &FEED.colour_33, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_32.as_str(), &FEED.colour_32, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_31.as_str(), &FEED.colour_31, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_30.as_str(), &FEED.colour_30, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_29.as_str(), &FEED.colour_29, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_28.as_str(), &FEED.colour_28, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_27.as_str(), &FEED.colour_27, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                    
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_26.as_str(), &FEED.colour_26, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_25.as_str(), &FEED.colour_25, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_24.as_str(), &FEED.colour_24, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_23.as_str(), &FEED.colour_23, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_22.as_str(), &FEED.colour_22, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_21.as_str(), &FEED.colour_21, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_20.as_str(), &FEED.colour_20, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_19.as_str(), &FEED.colour_19, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                    
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_18.as_str(), &FEED.colour_18, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_17.as_str(), &FEED.colour_17, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_16.as_str(), &FEED.colour_16, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_15.as_str(), &FEED.colour_15, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_14.as_str(), &FEED.colour_14, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_13.as_str(), &FEED.colour_13, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_12.as_str(), &FEED.colour_12, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_11.as_str(), &FEED.colour_11, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                    
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_10.as_str(), &FEED.colour_10, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_9.as_str(), &FEED.colour_9, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_8.as_str(), &FEED.colour_8, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_7.as_str(), &FEED.colour_7, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;

                        
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_6.as_str(), &FEED.colour_6, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_5.as_str(), &FEED.colour_5, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                            
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_4.as_str(), &FEED.colour_4, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_3.as_str(), &FEED.colour_3, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;

                    
                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_2.as_str(), &FEED.colour_2, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                            .insert(FeedTextfield);
                        
                            button_absolute_bottom += 15.0;


                        parent.spawn_bundle(labels::construct_feed_text(FEED.line_1.as_str(), &FEED.colour_1, &asset_server, button_absolute_left, button_absolute_bottom, font_size))
                                .insert(FeedTextfield);
                    }
                });
        });      
}

pub fn despawn_feed_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<FeedWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}