
use serde::{Serialize, Deserialize};

use bevy::prelude::*;

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, Component)]
pub enum Colour {
    White,
    Yellow,
    Red,
    Blue,
    Purple,
    Orange,
    Gray,
    Green,
    Turquoise
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, Component)]
pub struct Feed {
    pub line_1: String,
    pub line_2: String,
    pub line_3: String,
    pub line_4: String,
    pub line_5: String,
    pub line_6: String,
    pub line_7: String,
    pub line_8: String,
    pub line_9: String,
    pub line_10: String,
    pub line_11: String,
    pub line_12: String,
    pub line_13: String,
    pub line_14: String,
    pub line_15: String,
    pub line_16: String,
    pub line_17: String,
    pub line_18: String,
    pub line_19: String,
    pub line_20: String,
    pub line_21: String,
    pub line_22: String,
    pub line_23: String,
    pub line_24: String,
    pub line_25: String,
    pub line_26: String,
    pub line_27: String,
    pub line_28: String,
    pub line_29: String,
    pub line_30: String,
    pub line_31: String,
    pub line_32: String,
    pub line_33: String,
    pub line_34: String,
    pub line_35: String,

    pub colour_1: Colour,
    pub colour_2: Colour,
    pub colour_3: Colour,
    pub colour_4: Colour,
    pub colour_5: Colour,
    pub colour_6: Colour,
    pub colour_7: Colour,
    pub colour_8: Colour,
    pub colour_9: Colour,
    pub colour_10: Colour,
    pub colour_11: Colour,
    pub colour_12: Colour,
    pub colour_13: Colour,
    pub colour_14: Colour,
    pub colour_15: Colour,
    pub colour_16: Colour,
    pub colour_17: Colour,
    pub colour_18: Colour,
    pub colour_19: Colour,
    pub colour_20: Colour,
    pub colour_21: Colour,
    pub colour_22: Colour,
    pub colour_23: Colour,
    pub colour_24: Colour,
    pub colour_25: Colour,
    pub colour_26: Colour,
    pub colour_27: Colour,
    pub colour_28: Colour,
    pub colour_29: Colour,
    pub colour_30: Colour,
    pub colour_31: Colour,
    pub colour_32: Colour,
    pub colour_33: Colour,
    pub colour_34: Colour,
    pub colour_35: Colour,
}

// function used to create a static variable in main.rs
pub const fn new_feed() -> Feed {
    Feed {
        line_1: String::new(),
        line_2: String::new(),
        line_3: String::new(),
        line_4: String::new(),
        line_5: String::new(),
        line_6: String::new(),
        line_7: String::new(),
        line_8: String::new(),
        line_9: String::new(),
        line_10: String::new(),
        line_11: String::new(),
        line_12: String::new(),
        line_13: String::new(),
        line_14: String::new(),
        line_15: String::new(),
        line_16: String::new(),
        line_17: String::new(),
        line_18: String::new(),
        line_19: String::new(),
        line_20: String::new(),
        line_21: String::new(),
        line_22: String::new(),
        line_23: String::new(),
        line_24: String::new(),
        line_25: String::new(),
        line_26: String::new(),
        line_27: String::new(),
        line_28: String::new(),
        line_29: String::new(),
        line_30: String::new(),
        line_31: String::new(),
        line_32: String::new(),
        line_33: String::new(),
        line_34: String::new(),
        line_35: String::new(),

        colour_1: Colour::White,
        colour_2: Colour::White,
        colour_3: Colour::White,
        colour_4: Colour::White,
        colour_5: Colour::White,
        colour_6: Colour::White,
        colour_7: Colour::White,
        colour_8: Colour::White,
        colour_9: Colour::White,
        colour_10: Colour::White,
        colour_11: Colour::White,
        colour_12: Colour::White,
        colour_13: Colour::White,
        colour_14: Colour::White,
        colour_15: Colour::White,
        colour_16: Colour::White,
        colour_17: Colour::White,
        colour_18: Colour::White,
        colour_19: Colour::White,
        colour_20: Colour::White,
        colour_21: Colour::White,
        colour_22: Colour::White,
        colour_23: Colour::White,
        colour_24: Colour::White,
        colour_25: Colour::White,
        colour_26: Colour::White,
        colour_27: Colour::White,
        colour_28: Colour::White,
        colour_29: Colour::White,
        colour_30: Colour::White,
        colour_31: Colour::White,
        colour_32: Colour::White,
        colour_33: Colour::White,
        colour_34: Colour::White,
        colour_35: Colour::White,
    }
}

impl Default for Feed {
    fn default() -> Feed {
        Feed {
            line_1: String::from(""),
            line_2: String::from(""),
            line_3: String::from(""),
            line_4: String::from(""),
            line_5: String::from(""),
            line_6: String::from(""),
            line_7: String::from(""),
            line_8: String::from(""),
            line_9: String::from(""),
            line_10: String::from(""),
            line_11: String::from(""),
            line_12: String::from(""),
            line_13: String::from(""),
            line_14: String::from(""),
            line_15: String::from(""),
            line_16: String::from(""),
            line_17: String::from(""),
            line_18: String::from(""),
            line_19: String::from(""),
            line_20: String::from(""),
            line_21: String::from(""),
            line_22: String::from(""),
            line_23: String::from(""),
            line_24: String::from(""),
            line_25: String::from(""),
            line_26: String::from(""),
            line_27: String::from(""),
            line_28: String::from(""),
            line_29: String::from(""),
            line_30: String::from(""),
            line_31: String::from(""),
            line_32: String::from(""),
            line_33: String::from(""),
            line_34: String::from(""),
            line_35: String::from(""),

            colour_1: Colour::White,
            colour_2: Colour::White,
            colour_3: Colour::White,
            colour_4: Colour::White,
            colour_5: Colour::White,
            colour_6: Colour::White,
            colour_7: Colour::White,
            colour_8: Colour::White,
            colour_9: Colour::White,
            colour_10: Colour::White,
            colour_11: Colour::White,
            colour_12: Colour::White,
            colour_13: Colour::White,
            colour_14: Colour::White,
            colour_15: Colour::White,
            colour_16: Colour::White,
            colour_17: Colour::White,
            colour_18: Colour::White,
            colour_19: Colour::White,
            colour_20: Colour::White,
            colour_21: Colour::White,
            colour_22: Colour::White,
            colour_23: Colour::White,
            colour_24: Colour::White,
            colour_25: Colour::White,
            colour_26: Colour::White,
            colour_27: Colour::White,
            colour_28: Colour::White,
            colour_29: Colour::White,
            colour_30: Colour::White,
            colour_31: Colour::White,
            colour_32: Colour::White,
            colour_33: Colour::White,
            colour_34: Colour::White,
            colour_35: Colour::White,
        }
    }
}


impl Feed {

    pub fn add_feed_element(&mut self, text: String, colour: Colour) {

        self.line_1 = self.line_2.clone();
        self.line_2 = self.line_3.clone();
        self.line_3 = self.line_4.clone();
        self.line_4 = self.line_5.clone();
        self.line_5 = self.line_6.clone();
        self.line_6 = self.line_7.clone();
        self.line_7 = self.line_8.clone();
        self.line_8 = self.line_9.clone();
        self.line_9 = self.line_10.clone();
        self.line_10 = self.line_11.clone();
        self.line_11 = self.line_12.clone();
        self.line_12 = self.line_13.clone();
        self.line_13 = self.line_14.clone();
        self.line_14 = self.line_15.clone();
        self.line_15 = self.line_16.clone();
        self.line_16 = self.line_17.clone();
        self.line_17 = self.line_18.clone();
        self.line_18 = self.line_19.clone();
        self.line_19 = self.line_20.clone();
        self.line_20 = self.line_21.clone();
        self.line_21 = self.line_22.clone();
        self.line_22 = self.line_23.clone();
        self.line_23 = self.line_24.clone();
        self.line_24 = self.line_25.clone();
        self.line_25 = self.line_26.clone();
        self.line_26 = self.line_27.clone();
        self.line_27 = self.line_28.clone();
        self.line_28 = self.line_29.clone();
        self.line_29 = self.line_30.clone();
        self.line_30 = self.line_31.clone();
        self.line_31 = self.line_32.clone();
        self.line_32 = self.line_33.clone();
        self.line_33 = self.line_34.clone();
        self.line_34 = self.line_35.clone();

        self.line_35 = text;

        self.colour_1 = self.colour_2.clone();
        self.colour_2 = self.colour_3.clone();
        self.colour_3 = self.colour_4.clone();
        self.colour_4 = self.colour_5.clone();
        self.colour_5 = self.colour_6.clone();
        self.colour_6 = self.colour_7.clone();
        self.colour_7 = self.colour_8.clone();
        self.colour_8 = self.colour_9.clone();
        self.colour_9 = self.colour_10.clone();
        self.colour_10 = self.colour_11.clone();
        self.colour_11 = self.colour_12.clone();
        self.colour_12 = self.colour_13.clone();
        self.colour_13 = self.colour_14.clone();
        self.colour_14 = self.colour_15.clone();
        self.colour_15 = self.colour_16.clone();
        self.colour_16 = self.colour_17.clone();
        self.colour_17 = self.colour_18.clone();
        self.colour_18 = self.colour_19.clone();
        self.colour_19 = self.colour_20.clone();
        self.colour_20 = self.colour_21.clone();
        self.colour_21 = self.colour_22.clone();
        self.colour_22 = self.colour_23.clone();
        self.colour_23 = self.colour_24.clone();
        self.colour_24 = self.colour_25.clone();
        self.colour_25 = self.colour_26.clone();
        self.colour_26 = self.colour_27.clone();
        self.colour_27 = self.colour_28.clone();
        self.colour_28 = self.colour_29.clone();
        self.colour_29 = self.colour_30.clone();
        self.colour_30 = self.colour_31.clone();
        self.colour_31 = self.colour_32.clone();
        self.colour_32 = self.colour_33.clone();
        self.colour_33 = self.colour_34.clone();
        self.colour_34 = self.colour_35.clone();

        self.colour_35 = colour;

    }
}

pub fn feed_colour_conversion(colour: &Colour) -> Color {
    match colour {
        Colour::White => Color::WHITE,
        Colour::Yellow => Color::YELLOW,
        Colour::Red => Color::RED,
        Colour::Blue => Color::BLUE,
        Colour::Purple => Color::FUCHSIA,
        Colour::Orange => Color::ORANGE,
        Colour::Gray => Color::GRAY,
        Colour::Green => Color::GREEN,
        Colour::Turquoise => Color::TURQUOISE
    }
}