
use std::fs;
use rand::Rng;


// create variables to be used for map-xy-coordinates.txt
static mut _MAP_NAME: String = String::new();
static mut _NEXUS_X: String = String::new();
static mut _NEXUS_Y: String = String::new();
static mut _RACE_TYPE_X: String = String::new();
static mut _RACE_TYPE_Y: String = String::new();
static mut _BOTTOM_ROAD_X: String = String::new();
static mut _TOP_ROAD_X: String = String::new();

pub unsafe fn _create_map(create_river_walls: bool, map_name: &str) {

    // capture coordinates to static varibale for printing to xy-coordinates txt file
    _MAP_NAME = map_name.to_string();


    let mut map: [[char; 100]; 100] = [['_'; 100];100];

    // build basic walls or river walls
    if create_river_walls {
        map = _construct_outside_river_walls(map);
    } else {
        map = _construct_outside_stone_walls(map);
    }

    let (map, zone_entrance_tile, middle_road_tile_x) = _construct_zone_wall_road(map);
    let (mut map, dungeon_entrance_x, dungeon_entrance_y) = _construct_dungeon_road(map, middle_road_tile_x);

    map = _construct_zone_entrance(map, zone_entrance_tile);
    map = _construct_dungeon_entrance(map, dungeon_entrance_x, dungeon_entrance_y);

    map = _construct_nexus_portal(map);

    // add 25 tiles around the map so users do not see blackness at edge of the map
    let mut map_150x150 = _construct_visual_tiles_outside_map_wall(map);

    map_150x150 = _construct_2x2_decor(map_150x150);

    map_150x150 = _construct_basic_land_and_decor_tiles(map_150x150);


    // create the map txt file
    let string_data = _convert_2d_array_to_string(map_150x150);

    let save_map_file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/maps/".to_owned() + map_name.to_ascii_lowercase().as_str() + ".txt";

    fs::write(save_map_file_path, string_data).expect("Unable to write file");


    // create the xy-coordinates txt file
    let xy_coords_txt_file = format!("{}\n{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n\n", 
        format!("// {} coordinates", _MAP_NAME.to_ascii_lowercase().as_str()), 
        _NEXUS_X,
        _NEXUS_Y,
        _RACE_TYPE_X,
        _RACE_TYPE_Y,
        _BOTTOM_ROAD_X,
        _TOP_ROAD_X);

    let save_xy_file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/maps/xy-coords".to_owned() + map_name + ".txt";

    fs::write(save_xy_file_path, xy_coords_txt_file).expect("Unable to write file");

}


fn _construct_outside_stone_walls(mut data: [[char; 100]; 100]) -> [[char; 100]; 100] {

    for (row_index, row) in data.clone().iter().enumerate() {

        for (cell_index, _cell) in row.iter().enumerate() {

            // add wall tiles to top of map (row 0) and bottom of map (row 99)
            if row_index == 0 || row_index == 99 {
                data[row_index][cell_index] = '#';
                continue
            }

            // add wall tile to left-most and right-most tile.
            if cell_index == 0 || cell_index == 99{
                data[row_index][cell_index] = '#';
            }
        }
    }

    data
}

fn _construct_outside_river_walls(mut data: [[char; 100]; 100]) -> [[char; 100]; 100] {

    for (row_index, row) in data.clone().iter().enumerate() {

        for (cell_index, _cell) in row.iter().enumerate() {

            // add wall tiles: top-left, top-right, top, left-side, right-side, bottom-left, bottom-right and bottom
            if row_index == 0 {

                if cell_index == 0 {
                    data[row_index][cell_index] = '±';
                } else if cell_index == 99 {
                    data[row_index][cell_index] = '§';
                } else {
                    data[row_index][cell_index] = '∞'
                }
                
            } else if row_index == 99 {

                if cell_index == 0 {
                    data[row_index][cell_index] = '¡';
                } else if cell_index == 99 {
                    data[row_index][cell_index] = '€';
                } else {
                    data[row_index][cell_index] = '∞';
                }
            
            } else {

                // add wall tile to left-most and right-most tile.
                if cell_index == 0 || cell_index == 99{
                    data[row_index][cell_index] = '¢';
                }
            }
        }
    }

    data
}


unsafe fn _construct_zone_wall_road(mut data: [[char; 100]; 100]) -> ([[char; 100]; 100], usize, usize) {

    let mut road_start_tile_x = rand::thread_rng().gen_range(15..=85); 
    let road_middle_tile_x = rand::thread_rng().gen_range(15..=85);
    let road_end_tile_x = rand::thread_rng().gen_range(15..=85);

    let entrance_tile_start_position = road_start_tile_x.clone();
    let mut true_middle_road_x_position = road_middle_tile_x.clone();

    // capture coordinates to static varibale for printing to xy-coordinates txt file
    _TOP_ROAD_X = format!("pub const {}_TOP_ROAD_X: f32 = {}.0 * TILE_SIZE;", _MAP_NAME, road_start_tile_x + 25);


    data[6][road_start_tile_x]= 'C';
    data[6][road_start_tile_x + 1]= 'D';

    // let straight_road = false;
    let mut skip_new_row = false;
    
    // add road | exclude row 0 and 99 (walls); exclude row 1-4 because entrance; exclude row 98 because row 97 write to row 98.
    for row_index in 6..=97 {

        // capture true x_position of middle_road_tile. Have to get this because something the road does not make it to the target middle x position
        if row_index == 49 {
            true_middle_road_x_position = road_start_tile_x.clone();
        }


        // skip row if row has already been built
        if skip_new_row == true {
            skip_new_row = false;
            continue
        }


        let current_tile = road_start_tile_x;

        // change target_tile depending on whether road placement is targetting road_middle_tile_x or road_end_tile_x.
        let target_tile = if row_index > 49 {
            road_end_tile_x
        } else {
            road_middle_tile_x
        };

        if current_tile < target_tile {

            data[row_index+1][road_start_tile_x] = 'A';
            data[row_index+1][road_start_tile_x + 1] = 'B';

            data[row_index+2][road_start_tile_x + 1] = 'C';
            data[row_index+2][road_start_tile_x + 2] = 'D';

            road_start_tile_x += 1;

            skip_new_row = true;

        } else if current_tile > target_tile {

            data[row_index+1][road_start_tile_x] = 'A';
            data[row_index+1][road_start_tile_x + 1 ] = 'B';

            data[row_index+2][road_start_tile_x - 1] = 'C';
            data[row_index+2][road_start_tile_x ] = 'D';

            road_start_tile_x -= 1;

            skip_new_row = true;


        } else {

            data[row_index+1][road_start_tile_x] = 'L';
            data[row_index+1][road_start_tile_x + 1]= 'R';
        }
    }

    // add zone wall exit character
    for x in 0..=99 {

        if data[98][x] == 'L' {
            data[98][x] = 'Ù'
        } else if data[98][x] == 'A' {
            data[98][x] = '˘'
        } else if data[98][x] == 'C' {
            data[98][x] = '¿'
        }
    }

    // capture coordinates to static varibale for printing to xy-coordinates txt file
    _BOTTOM_ROAD_X = format!("pub const {}_BOTTOM_ROAD_X: f32 = {}.0 * TILE_SIZE;", _MAP_NAME, road_start_tile_x + 25);


    (data, entrance_tile_start_position, true_middle_road_x_position)
}


unsafe fn _construct_dungeon_road(mut data: [[char; 100]; 100], middle_road_x: usize) -> ([[char; 100]; 100], usize, usize) {

    // ----------------------------------
    // --- Build X-Axis Dungeon Road
    // ----------------------------------

    let middle_road_y = 49;
    let mut dungeon_entrance_x = rand::thread_rng().gen_range(6..=94); 


    // ensure dungeon_entrance_x is at least 10 squares away from road
    if dungeon_entrance_x > middle_road_x {
        if dungeon_entrance_x - middle_road_x < 10 {

            // move dungeon entrance 10 tiles right from middle of road
            dungeon_entrance_x = middle_road_x + 10;
        }
    } else {
        if middle_road_x - dungeon_entrance_x < 10 {

            // move dungeon entrance 10 tiles right from middle of road
            dungeon_entrance_x = middle_road_x - 10;
        }
    };


    // get distance between dungeon_entrance and middle_of_road on X-Axis
    let number_of_tile_between_road_and_dungeon = if dungeon_entrance_x > middle_road_x {
        dungeon_entrance_x - middle_road_x
    } else {
        middle_road_x - dungeon_entrance_x
    };


    // place stepping stone travelling along X axis 
    for column in 3..=number_of_tile_between_road_and_dungeon {

        let choose_stepping_stone_tile = match rand::thread_rng().gen_range(1..=6) {
            1 => '√',
            2 => '∫',
            3 => '™',
            4 => 'µ',
            5 => '≤',
            _ => '≥',
        };

        if dungeon_entrance_x > middle_road_x {
            data[middle_road_y][middle_road_x + column]= choose_stepping_stone_tile;
        } else {
            data[middle_road_y][middle_road_x - column]= choose_stepping_stone_tile;
        }
    }

    // ----------------------------------
    // --- Build Y-Axis Dungeon Road
    // ----------------------------------

    let mut dungeon_entrance_y = rand::thread_rng().gen_range(5..=50); 

    // ensure no road near the entrance. If there is a road, alter the placement of the dungeon entrance
    if     data[dungeon_entrance_y -2 ][dungeon_entrance_x] != '_' 
        || data[dungeon_entrance_y -1 ][dungeon_entrance_x] != '_'
        || data[dungeon_entrance_y    ][dungeon_entrance_x] != '_'
        || data[dungeon_entrance_y +1 ][dungeon_entrance_x] != '_'
        || data[dungeon_entrance_y +2 ][dungeon_entrance_x] != '_'
        || data[dungeon_entrance_y +3 ][dungeon_entrance_x] != '_' {

            // move dungeon entrance down 4
            dungeon_entrance_y -= 4;
    }


    let number_of_tile_between_road_and_dungeon_y_axis = 50 - dungeon_entrance_y;

    // place stepping stone travelling along Y axis to create a bend in the road that points to the entrance 
    for column in 1..=number_of_tile_between_road_and_dungeon_y_axis {

        let choose_stepping_stone_tile = match rand::thread_rng().gen_range(1..=6) {
            1 => '√',
            2 => '∫',
            3 => '™',
            4 => 'µ',
            5 => '≤',
            _ => '≥',
        };

        if dungeon_entrance_x > middle_road_x {
            data[middle_road_y - column][dungeon_entrance_x]= choose_stepping_stone_tile;
        } else {
            data[middle_road_y - column][dungeon_entrance_x]= choose_stepping_stone_tile;
        }
    }

    _RACE_TYPE_X = format!("pub const {}_RACETYPE_X: f32 = ({}.0 * TILE_SIZE) + POSITION_ADJUSTMENT;", _MAP_NAME, dungeon_entrance_x +25);       // +25 to take account of tiles outside of zone wall
    _RACE_TYPE_Y = format!("pub const {}_RACETYPE_Y: f32 = -{}.0 * TILE_SIZE;", _MAP_NAME, dungeon_entrance_y +25);                            // +25 to take account of tiles outside of zone wall

    (data, dungeon_entrance_x, dungeon_entrance_y)
}


fn _construct_zone_entrance(mut data: [[char; 100]; 100], zone_entrance_tile: usize) -> [[char; 100]; 100] {

    data[1][zone_entrance_tile -2] = 'Q';
    data[1][zone_entrance_tile -1] = 'W';
    data[1][zone_entrance_tile] = 'E';
    data[1][zone_entrance_tile +1] = 'ª';
    data[1][zone_entrance_tile +2] = 'T';
    data[1][zone_entrance_tile +3] = 'Y';

    data[2][zone_entrance_tile -2] = 'U';
    data[2][zone_entrance_tile -1] = 'I';
    data[2][zone_entrance_tile] = 'O';
    data[2][zone_entrance_tile +1] = 'P';
    data[2][zone_entrance_tile +2] = '{';
    data[2][zone_entrance_tile +3] = '}';

    data[3][zone_entrance_tile -2] = 'q';
    data[3][zone_entrance_tile -1] = 'w';
    data[3][zone_entrance_tile] = 'e';
    data[3][zone_entrance_tile +1] = 'r';
    data[3][zone_entrance_tile +2] = 't';
    data[3][zone_entrance_tile +3] = 'y';

    data[4][zone_entrance_tile -2] = 'u';
    data[4][zone_entrance_tile -1] = 'i';
    data[4][zone_entrance_tile] = 'o';
    data[4][zone_entrance_tile +1] = 'p';
    data[4][zone_entrance_tile +2] = '[';
    data[4][zone_entrance_tile +3] = ']';

    data
}


fn _construct_dungeon_entrance(mut data: [[char; 100]; 100], dungeon_entrance_x: usize, mut dungeon_entrance_y: usize) -> [[char; 100]; 100] {

    dungeon_entrance_y -= 1;

    data[dungeon_entrance_y][dungeon_entrance_x -2] = 'œ';
    data[dungeon_entrance_y][dungeon_entrance_x -1] = '∑';
    data[dungeon_entrance_y][dungeon_entrance_x] = '®';
    data[dungeon_entrance_y][dungeon_entrance_x +1] = '†';
    data[dungeon_entrance_y][dungeon_entrance_x +2] = '¥';
    data[dungeon_entrance_y][dungeon_entrance_x +3] = '¨';

    data[dungeon_entrance_y +1][dungeon_entrance_x -2] = '÷';
    data[dungeon_entrance_y +1][dungeon_entrance_x -1] = 'ø';
    data[dungeon_entrance_y +1][dungeon_entrance_x] = 'π';
    data[dungeon_entrance_y +1][dungeon_entrance_x +1] = 'å';
    data[dungeon_entrance_y +1][dungeon_entrance_x +2] = 'ß';
    data[dungeon_entrance_y +1][dungeon_entrance_x +3] = '∂';

    data[dungeon_entrance_y +2][dungeon_entrance_x -2] = 'ƒ';
    data[dungeon_entrance_y +2][dungeon_entrance_x -1] = '©';
    data[dungeon_entrance_y +2][dungeon_entrance_x] = '˙';
    data[dungeon_entrance_y +2][dungeon_entrance_x +1] = '∆';
    data[dungeon_entrance_y +2][dungeon_entrance_x +2] = '˚';
    data[dungeon_entrance_y +2][dungeon_entrance_x +3] = '¬';

    data[dungeon_entrance_y +3][dungeon_entrance_x -2] = '…';
    data[dungeon_entrance_y +3][dungeon_entrance_x -1] = 'æ';
    data[dungeon_entrance_y +3][dungeon_entrance_x] = '«';
    data[dungeon_entrance_y +3][dungeon_entrance_x +1] = '⁄';
    data[dungeon_entrance_y +3][dungeon_entrance_x +2] = '≈';
    data[dungeon_entrance_y +3][dungeon_entrance_x +3] = 'ç';

    data
}


unsafe fn _construct_nexus_portal(mut data: [[char; 100]; 100]) -> [[char; 100]; 100] {

    let mut portal_has_been_created = false;

    while !portal_has_been_created {

        // randomise x,y coordinate
        let x = rand::thread_rng().gen_range(1..=98);
        let y = rand::thread_rng().gen_range(1..=98);

        // check 6x6 area from chosen x,y coordinate are empty tiles. I create the 2x2 nexus portal and a 2 tile border around it to fill with grass.
        if data[y][x] == '_'
            && data[y][x+1] == '_'
            && data[y][x+2] == '_'
            && data[y][x+3] == '_'
            && data[y][x+4] == '_'
            && data[y][x+5] == '_'

            && data[y+1][x] == '_'
            && data[y+1][x+1] == '_'
            && data[y+1][x+2] == '_'
            && data[y+1][x+3] == '_'
            && data[y+1][x+4] == '_'
            && data[y+1][x+5] == '_'

            && data[y+2][x] == '_'
            && data[y+2][x+1] == '_'
            && data[y+2][x+2] == '_'
            && data[y+2][x+3] == '_'
            && data[y+2][x+4] == '_'
            && data[y+2][x+5] == '_'

            && data[y+3][x] == '_'
            && data[y+3][x+1] == '_'
            && data[y+3][x+2] == '_'
            && data[y+3][x+3] == '_'
            && data[y+3][x+4] == '_'
            && data[y+3][x+5] == '_'

            && data[y+4][x] == '_'
            && data[y+4][x+1] == '_'
            && data[y+4][x+2] == '_'
            && data[y+4][x+3] == '_'
            && data[y+4][x+4] == '_'
            && data[y+4][x+5] == '_'

            && data[y+5][x] == '_'
            && data[y+5][x+1] == '_'
            && data[y+5][x+2] == '_'
            && data[y+5][x+3] == '_'
            && data[y+5][x+4] == '_'
            && data[y+5][x+5] == '_' {

                data[y][x] = '.';
                data[y][x+1] = '.';
                data[y][x+2] = '.';
                data[y][x+3] = '.';
                data[y][x+4] = '.';
                data[y][x+5] = '.';

                data[y+1][x] = '.';
                data[y+1][x+1] = '.';
                data[y+1][x+2] = '.';
                data[y+1][x+3] = '.';
                data[y+1][x+4] = '.';
                data[y+1][x+5] = '.';

                data[y+2][x] = '.';
                data[y+2][x+1] = '.';
                data[y+2][x+2] = 'Ÿ';       // portal top-left tile
                data[y+2][x+3] = '¯';       // portal top-right tile
                data[y+2][x+4] = '.';
                data[y+2][x+5] = '.';

                data[y+3][x] = '.';
                data[y+3][x+1] = '.';
                data[y+3][x+2] = 'Û';       // portal bottom-left tile
                data[y+3][x+3] = 'Ç';       // portal bottom-right tile
                data[y+3][x+4] = '.';
                data[y+3][x+5] = '.';

                data[y+4][x] = '.';
                data[y+4][x+1] = '.';
                data[y+4][x+2] = '.';
                data[y+4][x+3] = '.';
                data[y+4][x+4] = '.';
                data[y+4][x+5] = '.';

                data[y+5][x] = '.';
                data[y+5][x+1] = '.';
                data[y+5][x+2] = '.';
                data[y+5][x+3] = '.';
                data[y+5][x+4] = '.';
                data[y+5][x+5] = '.';

                portal_has_been_created = true;

                // capture coordinates to static varibale for printing to xy-coordinates txt file
                _NEXUS_X = format!("pub const {}_NEXUS_X: f32 = ({}.0 * TILE_SIZE) + POSITION_ADJUSTMENT;", _MAP_NAME, x +2 +25);       // +25 to take account of tiles outside of zone wall
                _NEXUS_Y = format!("pub const {}_NEXUS_Y: f32 = -{}.0 * TILE_SIZE;", _MAP_NAME, y +2 +25);                            // +25 to take account of tiles outside of zone wall
        } else {
            continue
        }
    }

    data
}

fn _construct_visual_tiles_outside_map_wall(data: [[char; 100]; 100]) -> [[char; 150]; 150] {

    let mut new_map: [[char; 150]; 150] = [['_'; 150];150];

    // populate all the tile with the outside wall decoration (avoiding the first and last row of Y and last and column of X)
    for y in 1..=149 {
        for x in 1..=149 {

            if x%2 == 1 && y%2 == 1 {
                new_map[y][x] = 'Í';
            } else if x%2 == 0 && y%2 == 1 {
                new_map[y][x] = 'Ô';
            } else if x%2 == 1 && y%2 == 0 {
                new_map[y][x] = 'Ì';
            } else if x%2 == 0 && y%2 == 0 {
                new_map[y][x] = '';
            }
            // // when x %2 == 0 and y%2 == 0 do char A
            // // when x %2 == 0 and y%2 == 1 do char B
            // // when x %2 == 1 and y%2 == 0 do char C
            // // when x %2 == 1 and y%2 == 1 do char D

            // Í
            // Ì
            // Ô
            // 


        }
    }

    // place 100x100 map in the middle of the new 150x150 map, overwriting the outside wall decoration.
    for y in 0..=99 {

        for x in 0..=99 {

            new_map[y+25][x+25] = data[y][x];
        }
    }



    new_map
}


fn _construct_2x2_decor(mut data: [[char; 150]; 150]) -> [[char; 150]; 150] {

    // randomise tiles
    for y in 0..=99 {

        for x in 0..=99 {

            // only modify cells unallocated tiles
            match data[y][x] {
                '_' => {
                    
                    // roll for chance of land tile becoming 2x2 decor ( 1/17 chance )
                    if 1 == rand::thread_rng().gen_range(1..=17) {

                        // check cell below is not a wall or road
                        let cell_below = data[y +1 ][x].clone();
                        let cell_right = data[y][x +1].clone();
                        let cell_below_right = data[y +1][x +1].clone();

                        let check_one_is_successful = match cell_below {
                            '_' => {
                                true
                            },
                            _ => false
                        };

                        let check_two_is_successful = match cell_right {
                            '_' => {
                                true
                            },
                            _ => false
                        };

                        let check_three_is_successful = match cell_below_right {
                            '_' => {
                                true
                            },
                            _ => false
                        };

                        if check_one_is_successful && check_two_is_successful && check_three_is_successful {

                            // change the cells to decor
                            let choice_of_decor = rand::thread_rng().gen_range(1..=6);

                            match choice_of_decor {
                                1 => {
                                    data[y][x] = 'a';
                                    data[y +1 ][x] = 's';
                                    data[y][x +1] = 'd';
                                    data[y +1][x +1] = 'f';
                                },
                                2 => {
                                    data[y][x] = 'g';
                                    data[y +1 ][x] = 'h';
                                    data[y][x +1] = 'j';
                                    data[y +1][x +1] = 'k';
                                },
                                3 => {
                                    data[y][x] = 'l';
                                    data[y +1 ][x] = 'z';
                                    data[y][x +1] = 'x';
                                    data[y +1][x +1] = 'c';
                                },
                                4 => {
                                    data[y][x] = 'v';
                                    data[y +1 ][x] = 'b';
                                    data[y][x +1] = 'n';
                                    data[y +1][x +1] = 'm';
                                },
                                5 => {
                                    data[y][x] = '`';
                                    data[y +1 ][x] = '~';
                                    data[y][x +1] = '/';
                                    data[y +1][x +1] = '?';
                                },
                                _ => {
                                    data[y][x] = '|';
                                    data[y +1 ][x] = '"';
                                    data[y][x +1] = ':';
                                    data[y +1][x +1] = ';';
                                }
                            }
                        }
                    }
                },
                _ => {}
            }
        }
    }

    data
}


fn _construct_basic_land_and_decor_tiles(mut data: [[char; 150]; 150]) -> [[char; 150]; 150] {

    // randomise tiles
    for (row_index, row) in data.clone().iter().enumerate() {

        for (cell_index, cell) in row.iter().enumerate() {

            // only modify cells that have NOT been assigned a tile.
            if *cell == '_' {

                // randomly place decor tile or basic land tile
                let roll = rand::thread_rng().gen_range(1..=33);

                if roll == 1 {
                    data[row_index][cell_index]= '!';
                } else if roll == 2 {
                    data[row_index][cell_index]= '@';
                } else if roll == 3 {
                    data[row_index][cell_index]= '£';
                } else if roll == 4 {
                    data[row_index][cell_index]= '$';
                } else if roll == 5 {
                    data[row_index][cell_index]= '%';
                } else if roll == 6 {
                    data[row_index][cell_index]= '^';
                } else if roll == 7 {
                    data[row_index][cell_index]= '&';
                } else if roll == 8 {
                    data[row_index][cell_index]= '*';
                } else if roll == 9 {
                    data[row_index][cell_index]= '(';
                } else if roll == 10 {
                    data[row_index][cell_index]= ')';
                } else if roll == 11 {
                    data[row_index][cell_index]= '-';
                } else if roll == 12 {
                    data[row_index][cell_index]= '_';
                } else if roll == 13 {
                    data[row_index][cell_index]= '+';
                } else if roll == 14 {
                    data[row_index][cell_index]= '=';
                } else if roll == 15 {
                    data[row_index][cell_index]= '¶';
                } else if roll == 16 {
                    data[row_index][cell_index]= '•';
                } else if roll >= 17 && roll <= 22 {
                    data[row_index][cell_index]= ',';
                } else {
                    data[row_index][cell_index]= '.';
                }
            }
        }
    }

    data
}

fn _convert_2d_array_to_string(data: [[char; 150]; 150]) -> String {

    let mut string_data = String::new();

    for row in data {
        for cell in row {
            string_data.push(cell);
        }

        // start new line in text file
        string_data.push('\n');
    }

    string_data
}

