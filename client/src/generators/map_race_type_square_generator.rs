
use std::fs;
use rand::Rng;

// #[derive(Clone, Eq, PartialEq, Hash)]
#[derive(Debug, Clone, Eq, PartialEq, Hash)]

#[allow(dead_code)]
enum Direction {
    Up,
    Left,
    Right,
    None
}

pub fn _create_race_type_map_square_version(map_name: &str) {

    let mut map: [[char; 200]; 200] = [['_'; 200];200];

    let mut x = 100;
    let mut y = 199;

    let mut map_finished = false;
    let mut last_direction = Direction::None;


    // ------------------------
    // add doors to previous zone and walls at start of zone
    // ------------------------

    (map, x, y) = _place_walls_and_door_at_start_of_map(map, x, y);


    while !map_finished {
        // println!("X: {} || Y: {}", x, y);

        // ------------------------
        // roll for building a room
        // ------------------------

        if y > 32 {                         // assure there will be no negative Y. Building the largest room will have build_a_room() consume 30 Y tiles.
            
            if x >= 17 && x <= 188 {        // largest room can be 10 tiles left or right from x position. So avoid this.

                match rand::thread_rng().gen_range(1..=10) {
                    1 => {
                        (map, x, y) = _build_a_room(map, x, y);
                        last_direction = Direction::Up;
                        continue
                    },
                    _ => {}
                }
            }
        }

        // ------------------------
        // choose directions to place tile
        // ------------------------

        let direction = _get_direction(&last_direction);
        
        (map, x, y) = _place_tiles(map, &direction, last_direction, x, y);
        
        // update last direction for next iteration
        last_direction = direction;

        // end map if wall hits edge of array
        if y <= 2 {

            // ------------------------
            // add doors to next zone and walls at end of zone
            // ------------------------

            (map, x, y) = _place_walls_and_door_at_end_of_map(map, x, y);


            // end
            map_finished = true;
        }
    }

    
    // ------------------------
    // add decor to '.' tiles
    // ------------------------

    map = _construct_2x2_decor(map);
    map = _construct_basic_land_and_decor_tiles(map);
    

    // ------------------------
    // create map txt file
    // ------------------------

    let string_data = _convert_2d_array_to_string(map);

    let save_map_file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/maps/".to_owned() + map_name.to_ascii_lowercase().as_str() + ".txt";

    fs::write(save_map_file_path, string_data).expect("Unable to write file");


    // ------------------------
    // create coordinates txt file
    // ------------------------

    let end_of_map_x_value = format!("pub const {}_NEXT_DOOR_X: f32 = {}.0 * TILE_SIZE;", map_name, x);

    let save_map_file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/maps/xy-coords-".to_owned() + map_name.to_ascii_lowercase().as_str() + ".txt";

    fs::write(save_map_file_path, end_of_map_x_value).expect("Unable to write file");

}


fn _place_walls_and_door_at_start_of_map(mut map: [[char; 200]; 200], x: usize, mut y: usize) -> ([[char; 200]; 200], usize, usize) {

    map[y][x] = '#';        // place wall
    map[y][x-1] = '#';      // place wall
    map[y][x-2] = '#';      // place wall
    map[y][x-3] = '#';      // place wall
    map[y][x-4] = '#';      // place wall
    map[y][x-5] = '#';      // place wall

    y -=1;

    map[y][x] = '#';        // place right-side wall
    map[y][x-1] = '.';      // place decor
    map[y][x-2] = 'P';      // place door (previous zone)
    map[y][x-3] = '.';      // place decor
    map[y][x-4] = '.';      // place decor
    map[y][x-5] = '#';      // place left-side wall
    
    y -=1;

    (map, x, y)
}

fn _place_walls_and_door_at_end_of_map(mut map: [[char; 200]; 200], x: usize, mut y: usize) -> ([[char; 200]; 200], usize, usize) {

    map[y][x] = '#';        // place right-side wall
    map[y][x-1] = '.';      // place decor
    map[y][x-2] = 'N';      // place door (next zone)
    map[y][x-3] = '.';      // place decor
    map[y][x-4] = '.';      // place decor
    map[y][x-5] = '#';      // place left-side wall
    
    y -=1;

    map[y][x] = '#';        // place wall
    map[y][x-1] = '#';      // place wall
    map[y][x-2] = '#';      // place wall
    map[y][x-3] = '#';      // place wall
    map[y][x-4] = '#';      // place wall
    map[y][x-5] = '#';      // place wall

    (map, x, y)
}

fn _build_a_room(mut map: [[char; 200]; 200], mut x: usize, mut y: usize) -> ([[char; 200]; 200], usize, usize) {

    let room_width = rand::thread_rng().gen_range(6..=10);
    let room_height = rand::thread_rng().gen_range(6..=20);

    let mut left_wall = x.clone() -5;
    let mut right_wall = x.clone();


    // build bottom room wall row
    for _width_increase in 1..=room_width {

        map[y][left_wall] = '#';
        map[y][right_wall] = '#';

        left_wall -= 1;
        right_wall += 1;
    }

    map[y][left_wall] = '#';
    map[y][right_wall] = '#';

    // build side walls
    for _height_increase in 1..=room_height {

        y -= 1;

        map[y][left_wall] = '#';
        map[y][right_wall] = '#';

        // change the character of tiles between walls, ready for decor placing
        for temp_x in left_wall+1 ..= right_wall-1 {
            map[y][temp_x] = '.'
        }
    }

    // build top room wall row
    for _width_increase in (1..=room_width).rev() {

        left_wall += 1;
        right_wall -= 1;

        map[y][left_wall] = '#';
        map[y][right_wall] = '#';
    }

    // -----------------------
    // modify room if there is a side exit
    // -----------------------

    // check for side exit
    //      if x < 20 only allow Direction::Right and Direction::Up
    //      if x > 180 only allow Direction::Left and Direction::Up
    let room_exit_direction= if x <= 20 {
        match rand::thread_rng().gen_range(1..=2) {
            1 => Direction::Up,
            _ => Direction::Right
        }
    } else if x >= 180 {
        match rand::thread_rng().gen_range(1..=2) {
            1 => Direction::Up,
            _ => Direction::Left,
        }
    } else {
        match rand::thread_rng().gen_range(1..=3) {
            1 => Direction::Up,
            2 => Direction::Left,
            _ => Direction::Right
        }
    };
    

    if room_exit_direction == Direction::Up {
        // do nothing
    } else if room_exit_direction == Direction::Right {

        // fill in the gap at the top
        map[y][left_wall+1] = '#';
        map[y][left_wall+2] = '#';
        map[y][left_wall+3] = '#';
        map[y][left_wall+4] = '#';
        map[y][left_wall+5] = '#';

        // cut a hole out the right side
        let bottom_room_tile_y = y + room_height;
        let bottom_exit_tile_y = bottom_room_tile_y - (room_height - 5) /2;

        right_wall += room_width;


        map[bottom_exit_tile_y][right_wall] = '.';
        map[bottom_exit_tile_y-1][right_wall] = '.';
        map[bottom_exit_tile_y-2][right_wall] = '.';
        map[bottom_exit_tile_y-3][right_wall] = '.';
        map[bottom_exit_tile_y-4][right_wall] = '.';

        // -----------------------
        // create L corridor
        // -----------------------

        // build the corridor sideways
        let corridor_width = rand::thread_rng().gen_range(1..=199-right_wall-5);

        for _corridor in 1..=corridor_width {
            
            right_wall += 1;

            map[bottom_exit_tile_y+1][right_wall] = '#';
            map[bottom_exit_tile_y][right_wall] = '.';
            map[bottom_exit_tile_y-1][right_wall] = '.';
            map[bottom_exit_tile_y-2][right_wall] = '.';
            map[bottom_exit_tile_y-3][right_wall] = '.';
            map[bottom_exit_tile_y-4][right_wall] = '.';
            map[bottom_exit_tile_y-5][right_wall] = '#';
        }

        // build the corridor corner
        for _corridor_corner in 1..=4 {

            right_wall += 1;

            map[bottom_exit_tile_y+1][right_wall] = '#';
            map[bottom_exit_tile_y][right_wall] = '.';
            map[bottom_exit_tile_y-1][right_wall] = '.';
            map[bottom_exit_tile_y-2][right_wall] = '.';
            map[bottom_exit_tile_y-3][right_wall] = '.';
            map[bottom_exit_tile_y-4][right_wall] = '.';
            map[bottom_exit_tile_y-5][right_wall] = '.';
        }

        // build end of the corridor
        right_wall += 1;

        map[bottom_exit_tile_y+1][right_wall] = '#';
        map[bottom_exit_tile_y][right_wall] = '#';
        map[bottom_exit_tile_y-1][right_wall] = '#';
        map[bottom_exit_tile_y-2][right_wall] = '#';
        map[bottom_exit_tile_y-3][right_wall] = '#';
        map[bottom_exit_tile_y-4][right_wall] = '#';
        map[bottom_exit_tile_y-5][right_wall] = '#';

        y = bottom_exit_tile_y -5;

        // build corridor up room_height/2
        for _corridor_up in 1..=room_height/2 {

            y-=1;

            map[y][right_wall] = '#';
            map[y][right_wall-1] = '.';
            map[y][right_wall-2] = '.';
            map[y][right_wall-3] = '.';
            map[y][right_wall-4] = '.';
            map[y][right_wall-5] = '#';
        }

        x = right_wall;

    } else {

        // fill in the gap at the top
        map[y][left_wall+1] = '#';
        map[y][left_wall+2] = '#';
        map[y][left_wall+3] = '#';
        map[y][left_wall+4] = '#';
        map[y][left_wall+5] = '#';

        // cut a hole out the right side
        let bottom_room_tile_y = y + room_height;
        let bottom_exit_tile_y = bottom_room_tile_y - (room_height - 5) /2;

        left_wall -= room_width;

        map[bottom_exit_tile_y][left_wall] = '.';
        map[bottom_exit_tile_y-1][left_wall] = '.';
        map[bottom_exit_tile_y-2][left_wall] = '.';
        map[bottom_exit_tile_y-3][left_wall] = '.';
        map[bottom_exit_tile_y-4][left_wall] = '.';

        // -----------------------
        // create L corridor
        // -----------------------

        // build the corridor sideways
        let corridor_width = rand::thread_rng().gen_range(1..=left_wall-5);

        for _corridor in 1..=corridor_width {
            
            left_wall -= 1;

            map[bottom_exit_tile_y+1][left_wall] = '#';
            map[bottom_exit_tile_y][left_wall] = '.';
            map[bottom_exit_tile_y-1][left_wall] = '.';
            map[bottom_exit_tile_y-2][left_wall] = '.';
            map[bottom_exit_tile_y-3][left_wall] = '.';
            map[bottom_exit_tile_y-4][left_wall] = '.';
            map[bottom_exit_tile_y-5][left_wall] = '#';
        }

        // build the corridor corner
        for _corridor_corner in 1..=4 {

            left_wall -= 1;

            map[bottom_exit_tile_y+1][left_wall] = '#';
            map[bottom_exit_tile_y][left_wall] = '.';
            map[bottom_exit_tile_y-1][left_wall] = '.';
            map[bottom_exit_tile_y-2][left_wall] = '.';
            map[bottom_exit_tile_y-3][left_wall] = '.';
            map[bottom_exit_tile_y-4][left_wall] = '.';
            map[bottom_exit_tile_y-5][left_wall] = '.';
        }

        // build end of the corridor
        left_wall -= 1;

        map[bottom_exit_tile_y][left_wall] = '#';
        map[bottom_exit_tile_y-1][left_wall] = '#';
        map[bottom_exit_tile_y-2][left_wall] = '#';
        map[bottom_exit_tile_y-3][left_wall] = '#';
        map[bottom_exit_tile_y-4][left_wall] = '#';
        map[bottom_exit_tile_y-5][left_wall] = '#';

        y = bottom_exit_tile_y -5;

        // build corridor up room_height/2
        for _corridor_up in 1..=room_height/2 {

            y-=1;

            map[y][left_wall] = '#';
            map[y][left_wall+1] = '.';
            map[y][left_wall+2] = '.';
            map[y][left_wall+3] = '.';
            map[y][left_wall+4] = '.';
            map[y][left_wall+5] = '#';
        }

        x = left_wall+5;

    }

    (map, x, y)
}

fn _place_tiles(mut map: [[char; 200]; 200], direction: &Direction, last_direction: Direction,mut x: usize, mut y: usize) -> ([[char; 200]; 200], usize, usize) {

    match direction {
        Direction::Up => {

            y -=1;

            map[y][x] = '#';        // place right-side wall
            map[y][x-5] = '#';      // place left-side wall

            // change the character of tiles between walls, ready for decor placing
            for temp_x in x-5+1 ..= x-1 {
                map[y][temp_x] = '.'
            }

            // this code prevents the wall going from SIDEWAYS direction to UP then other SIDEWAYS causing a complexity with -5 wall placement
            if last_direction == Direction::Left || last_direction == Direction::Right {

                // change the character of tiles between walls, ready for decor placing
                for temp_x in x-5+1 ..= x-1 {
                    map[y][temp_x] = '.'
                }

                y -=1;

                map[y][x] = '#';        // place right-side wall
                map[y][x-5] = '#';      // place left-side wall

                // change the character of tiles between walls, ready for decor placing
                for temp_x in x-5+1 ..= x-1 {
                    map[y][temp_x] = '.'
                }
            }
            
            (map, x, y)
        },
        Direction::Left => {
            x -=1;

            if last_direction == Direction::Left {
                y -= 1;
            }

            map[y][x] = '#';        // place right-side wall
            map[y][x-5] = '#';      // place left-side wall

            // change the character of tiles between walls, ready for decor placing
            for temp_x in x-5+1 ..= x-1 {
                map[y][temp_x] = '.'
            }

            (map, x, y)
        },
        Direction::Right => {
            x +=1;

            if last_direction == Direction::Right {
                y -= 1;
            }

            map[y][x] = '#';        // place right-side wall
            map[y][x-5] = '#';      // place left-side wall

            // change the character of tiles between walls, ready for decor placing
            for temp_x in x-5+1 ..= x-1 {
                map[y][temp_x] = '.'
            }

            (map, x, y)
        },
        Direction::None => {(map, x, y)},
    }
}

fn _get_direction(last_direction: &Direction) -> Direction {

    match last_direction {

        Direction::Up => {
            match rand::thread_rng().gen_range(1..=3) {
                1 => Direction::Up,
                2 => Direction::Left,
                _ => Direction::Right,            
            } 
        },
        Direction::Left => {
            match rand::thread_rng().gen_range(1..=2) {
                1 => Direction::Up,
                _ => Direction::Left,
            } 
        },
        Direction::Right => {
            match rand::thread_rng().gen_range(1..=3) {
                1 => Direction::Up,
                _ => Direction::Right,            
            } 
        },
        Direction::None => {
            match rand::thread_rng().gen_range(1..=4) {
                1 => Direction::Up,
                3 => Direction::Left,            
                _ => Direction::Right,            
            } 
        },
    }
}

fn _convert_2d_array_to_string(data: [[char; 200]; 200]) -> String {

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

fn _construct_2x2_decor(mut map: [[char; 200]; 200]) -> [[char; 200]; 200] {

    // loop through all tiles searching for '.'
    for y in 0..=199 {

        for x in 0..=199 {

            // only modify tiles within the walls
            match map[y][x] {
                '.' => {
                    
                    // roll for chance of land tile becoming 2x2 decor ( 1/17 chance )
                    if 1 == rand::thread_rng().gen_range(1..=17) {

                        // check cell below is not a wall or road
                        let cell_below = map[y +1 ][x].clone();
                        let cell_right = map[y][x +1].clone();
                        let cell_below_right = map[y +1][x +1].clone();

                        let check_one_is_successful = match cell_below {
                            '.' => {
                                true
                            },
                            _ => false
                        };

                        let check_two_is_successful = match cell_right {
                            '.' => {
                                true
                            },
                            _ => false
                        };

                        let check_three_is_successful = match cell_below_right {
                            '.' => {
                                true
                            },
                            _ => false
                        };

                        if check_one_is_successful && check_two_is_successful && check_three_is_successful {

                            // change the cells to decor
                            let choice_of_decor = rand::thread_rng().gen_range(1..=6);

                            match choice_of_decor {
                                1 => {
                                    map[y][x] = 'a';
                                    map[y +1 ][x] = 's';
                                    map[y][x +1] = 'd';
                                    map[y +1][x +1] = 'f';
                                },
                                2 => {
                                    map[y][x] = 'g';
                                    map[y +1 ][x] = 'h';
                                    map[y][x +1] = 'j';
                                    map[y +1][x +1] = 'k';
                                },
                                3 => {
                                    map[y][x] = 'l';
                                    map[y +1 ][x] = 'z';
                                    map[y][x +1] = 'x';
                                    map[y +1][x +1] = 'c';
                                },
                                4 => {
                                    map[y][x] = 'v';
                                    map[y +1 ][x] = 'b';
                                    map[y][x +1] = 'n';
                                    map[y +1][x +1] = 'm';
                                },
                                5 => {
                                    map[y][x] = '`';
                                    map[y +1 ][x] = '~';
                                    map[y][x +1] = '/';
                                    map[y +1][x +1] = '?';
                                },
                                _ => {
                                    map[y][x] = '|';
                                    map[y +1 ][x] = '"';
                                    map[y][x +1] = ':';
                                    map[y +1][x +1] = ';';
                                }
                            }
                        }
                    }
                },
                _ => {}
            }
        }
    }

    map
}


fn _construct_basic_land_and_decor_tiles(mut map: [[char; 200]; 200]) -> [[char; 200]; 200] {

    // randomise tiles
    for (row_index, row) in map.clone().iter().enumerate() {

        for (cell_index, cell) in row.iter().enumerate() {

            // only modify cells that have NOT been assigned a tile.
            if *cell == '.' {

                // randomly place decor tile or basic land tile
                let roll = rand::thread_rng().gen_range(1..=33);

                if roll == 1 {
                    map[row_index][cell_index]= '!';
                } else if roll == 2 {
                    map[row_index][cell_index]= '@';
                } else if roll == 3 {
                    map[row_index][cell_index]= '£';
                } else if roll == 4 {
                    map[row_index][cell_index]= '$';
                } else if roll == 5 {
                    map[row_index][cell_index]= '%';
                } else if roll == 6 {
                    map[row_index][cell_index]= '^';
                } else if roll == 7 {
                    map[row_index][cell_index]= '&';
                } else if roll == 8 {
                    map[row_index][cell_index]= '*';
                } else if roll == 9 {
                    map[row_index][cell_index]= '(';
                } else if roll == 10 {
                    map[row_index][cell_index]= ')';
                } else if roll == 11 {
                    map[row_index][cell_index]= '-';
                } else if roll == 12 {
                    map[row_index][cell_index]= 'ß';
                } else if roll == 13 {
                    map[row_index][cell_index]= '+';
                } else if roll == 14 {
                    map[row_index][cell_index]= '=';
                } else if roll == 15 {
                    map[row_index][cell_index]= '¶';
                } else if roll == 16 {
                    map[row_index][cell_index]= '•';
                } else if roll >= 17 && roll <= 22 {
                    map[row_index][cell_index]= ',';
                } else {
                    map[row_index][cell_index]= '.';
                }
            }
        }
    }

    map
}