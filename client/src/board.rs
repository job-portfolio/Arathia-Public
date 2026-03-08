
// use crate::character::Player;


// #[derive(Debug)]
// pub struct Terrain {
//     pub board: [[Tile; 8]; 2],
// }

// impl Terrain {
//     pub fn start_game() -> [[Tile;8]; 2] {

//         // CREATE CHARACTERS
    
//         println!("\nEXAMPLE: To move from A1 to B2, please type: A1B2");
//         println!("================ Enjoy your game ================\n");
    
//         let game = Terrain {
//             board: [
//                 [
//                     Tile::Occupied(Player::Computer),
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                 ],
//                 [
//                     Tile::Occupied(Player::Player1),
//                     Tile::Occupied(Player::Player2),
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                     Tile::Empty,
//                 ],
//             ],
//         };
//         game.board
//     }

//     // pub fn draw_map(board : &[[Tile;8]; 2]) {
    
//     //     let mut index = 0;
    
//     //     println!(" | A| B| C| D| E| F| G| H|");
//     //     println!("===========================");
        
//     //     for row in board.iter() {
//     //         index += 1;
//     //         print!("{:?}|", index);
//     //         for tile in row {
//     //             print!("{} ", tile.tile_state());
//     //         }
//     //         print!("|\n");
//     //     }
//     //     println!("===========================\n");
//     // }
    
//     // pub fn check_victory(board : &[[Tile;8]; 2]) -> bool {
//     // // pub fn check_victory(human: Player, computer: Player) -> bool {
//     //     // if human.health == 0 {
//     //     //     true;
//     //     // }
//     //     // else if computer.health == 0 {
//     //     //     true;
//     //     // }
//     //     // else {
//     //     //     false
//     //     // }
//     //     false
//     // }
// }

// #[derive(Clone, Copy, Debug, PartialEq)]
// pub enum Tile {
//     Empty,
//     Occupied(Player),
// }

// impl Tile {
//     fn tile_state(&self) -> &'static str {
//         match self {
//             Tile::Occupied(Player::Player1) => "P1",
//             Tile::Occupied(Player::Player1) => "P2",
//             Tile::Occupied(Player::Computer) => "En",
//             _ => "  ",
//         }
//     }
    
//     // pub fn select_character(&self) -> Player {
//     //     match self {
//     //         Tile::Occupied(Player::Computer) => Player::Computer,  
//     //         Tile::Occupied(Player::Human) => Player::Human,  
//     //         Tile::Empty => Player::Empty,
//     //     }
//     // }
// }