
use crate::Action;

// .png counts for each action
pub const BLEED_PNG_COUNT: usize = 7;
pub const CRUSH_PNG_COUNT: usize = 19;
pub const EXHAUST_PNG_COUNT: usize = 9;
pub const FLURRY_PNG_COUNT: usize = 10;
pub const FURY_PNG_COUNT: usize = 16;
pub const HEAVY_BLOW_PNG_COUNT: usize = 10;
pub const INTERRUPT_PNG_COUNT: usize = 16;
pub const MANA_DRAIN_PNG_COUNT: usize = 18;
pub const PROTECT_PNG_COUNT: usize = 10;
pub const PROVOKE_PNG_COUNT: usize = 20;
pub const SLASH_PNG_COUNT: usize = 10;

// Spells
pub const ANGER_PNG_COUNT: usize = 10;
pub const CALM_PNG_COUNT: usize = 10;
pub const CLARIFY_PNG_COUNT: usize = 13;
pub const CONFUSE_PNG_COUNT: usize = 11;
pub const CURE_PNG_COUNT: usize = 10;
pub const DAMPEN_PNG_COUNT: usize = 11;
pub const DRY_PNG_COUNT: usize = 8;
pub const FIRE_PNG_COUNT: usize = 14;
pub const FOCUS_PNG_COUNT: usize = 9;
pub const FORGET_PNG_COUNT: usize = 10;
pub const HATE_PNG_COUNT: usize = 13;
pub const HEAL_PNG_COUNT: usize = 19;
pub const KINDNESS_PNG_COUNT: usize = 19;
pub const MESMERISE_PNG_COUNT: usize = 14;
pub const MOBILITY_PNG_COUNT: usize = 11;
pub const PACIFY_PNG_COUNT: usize = 7;
pub const PERVADE_PNG_COUNT: usize = 13;
pub const POISON_PNG_COUNT: usize = 9;
pub const RECOVER_PNG_COUNT: usize = 7;
pub const REFLECTION_PNG_COUNT: usize = 23;
pub const REMEMBER_PNG_COUNT: usize = 10;
pub const RESURRECT_PNG_COUNT: usize = 19;
pub const ROOT_PNG_COUNT: usize = 13;
pub const SERUM_PNG_COUNT: usize = 10;
pub const STUN_PNG_COUNT: usize = 17;
pub const VENOM_PNG_COUNT: usize = 10;

// Potions
pub const HEALTH_POTION_PNG_COUNT: usize = 7;
pub const MANA_POTION_PNG_COUNT: usize = 7;
pub const STAMINA_POTION_PNG_COUNT: usize = 7;
pub const DAMAGE_POTION_PNG_COUNT: usize = 10;
pub const DEFENCE_POTION_PNG_COUNT: usize = 18;
pub const MAGIC_DEFENCE_POTION_PNG_COUNT: usize = 10;

// Passive
pub const BANDAGE_PNG_COUNT: usize = 1;
pub const MEDITATE_PNG_COUNT: usize = 1;
pub const REST_PNG_COUNT: usize = 1;

pub const NONE_PNG_COUNT: usize = 1;


// .png animation vector for each action (abilities)
pub const BLEED_EFFECTS: [&'static str; BLEED_PNG_COUNT] = [
    "animations/abilities/bleed/1.png",
    "animations/abilities/bleed/2.png",
    "animations/abilities/bleed/3.png",
    "animations/abilities/bleed/4.png",
    "animations/abilities/bleed/5.png",
    "animations/abilities/bleed/6.png",
    "animations/abilities/bleed/7.png",
];

pub const CRUSH_EFFECTS: [&'static str; CRUSH_PNG_COUNT] = [
    "animations/abilities/crush/1.png",
    "animations/abilities/crush/2.png",
    "animations/abilities/crush/3.png",
    "animations/abilities/crush/4.png",
    "animations/abilities/crush/5.png",
    "animations/abilities/crush/6.png",
    "animations/abilities/crush/7.png",
    "animations/abilities/crush/8.png",
    "animations/abilities/crush/9.png",
    "animations/abilities/crush/10.png",
    "animations/abilities/crush/11.png",
    "animations/abilities/crush/12.png",
    "animations/abilities/crush/13.png",
    "animations/abilities/crush/14.png",
    "animations/abilities/crush/15.png",
    "animations/abilities/crush/16.png",
    "animations/abilities/crush/17.png",
    "animations/abilities/crush/18.png",
    "animations/abilities/crush/19.png",
];

pub const EXHAUST_EFFECTS: [&'static str; EXHAUST_PNG_COUNT] = [
    "animations/abilities/exhaust/1.png",
    "animations/abilities/exhaust/2.png",
    "animations/abilities/exhaust/3.png",
    "animations/abilities/exhaust/4.png",
    "animations/abilities/exhaust/5.png",
    "animations/abilities/exhaust/6.png",
    "animations/abilities/exhaust/7.png",
    "animations/abilities/exhaust/8.png",
    "animations/abilities/exhaust/9.png",
];

pub const FLURRY_EFFECTS: [&'static str; FLURRY_PNG_COUNT] = [
    "animations/abilities/flurry/Explosion_two_colors1.png",
    "animations/abilities/flurry/Explosion_two_colors2.png",
    "animations/abilities/flurry/Explosion_two_colors3.png",
    "animations/abilities/flurry/Explosion_two_colors4.png",
    "animations/abilities/flurry/Explosion_two_colors5.png",
    "animations/abilities/flurry/Explosion_two_colors6.png",
    "animations/abilities/flurry/Explosion_two_colors7.png",
    "animations/abilities/flurry/Explosion_two_colors8.png",
    "animations/abilities/flurry/Explosion_two_colors9.png",
    "animations/abilities/flurry/Explosion_two_colors10.png",
];

pub const FURY_EFFECTS: [&'static str; FURY_PNG_COUNT] = [
    "animations/abilities/fury/1.png",
    "animations/abilities/fury/2.png",
    "animations/abilities/fury/3.png",
    "animations/abilities/fury/4.png",
    "animations/abilities/fury/5.png",
    "animations/abilities/fury/6.png",
    "animations/abilities/fury/7.png",
    "animations/abilities/fury/8.png",
    "animations/abilities/fury/9.png",
    "animations/abilities/fury/10.png",
    "animations/abilities/fury/11.png",
    "animations/abilities/fury/12.png",
    "animations/abilities/fury/13.png",
    "animations/abilities/fury/14.png",
    "animations/abilities/fury/15.png",
    "animations/abilities/fury/16.png",
];

pub const HEAVY_BLOW_EFFECTS: [&'static str; HEAVY_BLOW_PNG_COUNT] = [
    "animations/abilities/heavy-blow/Explosion_blue_oval1.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval2.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval3.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval4.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval5.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval6.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval7.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval8.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval9.png",
    "animations/abilities/heavy-blow/Explosion_blue_oval10.png",
];

pub const INTERRUPT_EFFECTS: [&'static str; INTERRUPT_PNG_COUNT] = [
    "animations/abilities/interrupt/1.png",
    "animations/abilities/interrupt/2.png",
    "animations/abilities/interrupt/3.png",
    "animations/abilities/interrupt/4.png",
    "animations/abilities/interrupt/5.png",
    "animations/abilities/interrupt/6.png",
    "animations/abilities/interrupt/7.png",
    "animations/abilities/interrupt/8.png",
    "animations/abilities/interrupt/9.png",
    "animations/abilities/interrupt/10.png",
    "animations/abilities/interrupt/11.png",
    "animations/abilities/interrupt/12.png",
    "animations/abilities/interrupt/13.png",
    "animations/abilities/interrupt/14.png",
    "animations/abilities/interrupt/15.png",
    "animations/abilities/interrupt/16.png",
];

pub const MANA_DRAIN_EFFECTS: [&'static str; MANA_DRAIN_PNG_COUNT] = [
    "animations/abilities/mana-drain/Smoke_ghost1.png",
    "animations/abilities/mana-drain/Smoke_ghost2.png",
    "animations/abilities/mana-drain/Smoke_ghost3.png",
    "animations/abilities/mana-drain/Smoke_ghost4.png",
    "animations/abilities/mana-drain/Smoke_ghost5.png",
    "animations/abilities/mana-drain/Smoke_ghost6.png",
    "animations/abilities/mana-drain/Smoke_ghost7.png",
    "animations/abilities/mana-drain/Smoke_ghost8.png",
    "animations/abilities/mana-drain/Smoke_ghost9.png",
    "animations/abilities/mana-drain/Smoke_ghost10.png",
    "animations/abilities/mana-drain/Smoke_ghost11.png",
    "animations/abilities/mana-drain/Smoke_ghost12.png",
    "animations/abilities/mana-drain/Smoke_ghost13.png",
    "animations/abilities/mana-drain/Smoke_ghost14.png",
    "animations/abilities/mana-drain/Smoke_ghost15.png",
    "animations/abilities/mana-drain/Smoke_ghost16.png",
    "animations/abilities/mana-drain/Smoke_ghost17.png",
    "animations/abilities/mana-drain/Smoke_ghost18.png",
];

pub const PROTECT_EFFECTS: [&'static str; PROTECT_PNG_COUNT] = [
    "animations/abilities/protect/Circle_smoke1.png",
    "animations/abilities/protect/Circle_smoke2.png",
    "animations/abilities/protect/Circle_smoke3.png",
    "animations/abilities/protect/Circle_smoke4.png",
    "animations/abilities/protect/Circle_smoke5.png",
    "animations/abilities/protect/Circle_smoke6.png",
    "animations/abilities/protect/Circle_smoke7.png",
    "animations/abilities/protect/Circle_smoke8.png",
    "animations/abilities/protect/Circle_smoke9.png",
    "animations/abilities/protect/Circle_smoke10.png",
];

pub const PROVOKE_EFFECTS: [&'static str; PROVOKE_PNG_COUNT] = [
    "animations/abilities/provoke/Smoke_scull1.png",
    "animations/abilities/provoke/Smoke_scull2.png",
    "animations/abilities/provoke/Smoke_scull3.png",
    "animations/abilities/provoke/Smoke_scull4.png",
    "animations/abilities/provoke/Smoke_scull5.png",
    "animations/abilities/provoke/Smoke_scull6.png",
    "animations/abilities/provoke/Smoke_scull7.png",
    "animations/abilities/provoke/Smoke_scull8.png",
    "animations/abilities/provoke/Smoke_scull9.png",
    "animations/abilities/provoke/Smoke_scull10.png",
    "animations/abilities/provoke/Smoke_scull11.png",
    "animations/abilities/provoke/Smoke_scull12.png",
    "animations/abilities/provoke/Smoke_scull13.png",
    "animations/abilities/provoke/Smoke_scull14.png",
    "animations/abilities/provoke/Smoke_scull15.png",
    "animations/abilities/provoke/Smoke_scull16.png",
    "animations/abilities/provoke/Smoke_scull17.png",
    "animations/abilities/provoke/Smoke_scull18.png",
    "animations/abilities/provoke/Smoke_scull19.png",
    "animations/abilities/provoke/Smoke_scull20.png",
];

pub const SLASH_EFFECTS: [&'static str; SLASH_PNG_COUNT] = [
    "animations/abilities/slash/Explosion_blue_circle1.png",
    "animations/abilities/slash/Explosion_blue_circle2.png",
    "animations/abilities/slash/Explosion_blue_circle3.png",
    "animations/abilities/slash/Explosion_blue_circle4.png",
    "animations/abilities/slash/Explosion_blue_circle5.png",
    "animations/abilities/slash/Explosion_blue_circle6.png",
    "animations/abilities/slash/Explosion_blue_circle7.png",
    "animations/abilities/slash/Explosion_blue_circle8.png",
    "animations/abilities/slash/Explosion_blue_circle9.png",
    "animations/abilities/slash/Explosion_blue_circle10.png",
];


// .png animation vector for each action (spells)
pub const ANGER_EFFECTS: [&'static str; ANGER_PNG_COUNT] = [
    "animations/spells/anger/Explosion_1.png",
    "animations/spells/anger/Explosion_2.png",
    "animations/spells/anger/Explosion_3.png",
    "animations/spells/anger/Explosion_4.png",
    "animations/spells/anger/Explosion_5.png",
    "animations/spells/anger/Explosion_6.png",
    "animations/spells/anger/Explosion_7.png",
    "animations/spells/anger/Explosion_8.png",
    "animations/spells/anger/Explosion_9.png",
    "animations/spells/anger/Explosion_10.png",
];

pub const CALM_EFFECTS: [&'static str; CALM_PNG_COUNT] = [
    "animations/spells/calm/Explosion_1.png",
    "animations/spells/calm/Explosion_2.png",
    "animations/spells/calm/Explosion_3.png",
    "animations/spells/calm/Explosion_4.png",
    "animations/spells/calm/Explosion_5.png",
    "animations/spells/calm/Explosion_6.png",
    "animations/spells/calm/Explosion_7.png",
    "animations/spells/calm/Explosion_8.png",
    "animations/spells/calm/Explosion_9.png",
    "animations/spells/calm/Explosion_10.png",
];

pub const CLARIFY_EFFECTS: [&'static str; CLARIFY_PNG_COUNT] = [
    "animations/spells/clarify/spikes1.png",
    "animations/spells/clarify/spikes2.png",
    "animations/spells/clarify/spikes3.png",
    "animations/spells/clarify/spikes4.png",
    "animations/spells/clarify/spikes5.png",
    "animations/spells/clarify/spikes6.png",
    "animations/spells/clarify/spikes7.png",
    "animations/spells/clarify/spikes8.png",
    "animations/spells/clarify/spikes9.png",
    "animations/spells/clarify/spikes10.png",
    "animations/spells/clarify/spikes11.png",
    "animations/spells/clarify/spikes12.png",
    "animations/spells/clarify/spikes13.png",
];

pub const CONFUSE_EFFECTS: [&'static str; CONFUSE_PNG_COUNT] = [
    "animations/spells/confuse/tornado1.png",
    "animations/spells/confuse/tornado2.png",
    "animations/spells/confuse/tornado3.png",
    "animations/spells/confuse/tornado4.png",
    "animations/spells/confuse/tornado5.png",
    "animations/spells/confuse/tornado6.png",
    "animations/spells/confuse/tornado7.png",
    "animations/spells/confuse/tornado8.png",
    "animations/spells/confuse/tornado9.png",
    "animations/spells/confuse/tornado10.png",
    "animations/spells/confuse/tornado11.png",
];

pub const CURE_EFFECTS: [&'static str; CURE_PNG_COUNT] = [
    "animations/spells/cure/Explosion_1.png",
    "animations/spells/cure/Explosion_2.png",
    "animations/spells/cure/Explosion_3.png",
    "animations/spells/cure/Explosion_4.png",
    "animations/spells/cure/Explosion_5.png",
    "animations/spells/cure/Explosion_6.png",
    "animations/spells/cure/Explosion_7.png",
    "animations/spells/cure/Explosion_8.png",
    "animations/spells/cure/Explosion_9.png",
    "animations/spells/cure/Explosion_10.png",
];

pub const DAMPEN_EFFECTS: [&'static str; DAMPEN_PNG_COUNT] = [
    "animations/spells/dampen/water1.png",
    "animations/spells/dampen/water2.png",
    "animations/spells/dampen/water3.png",
    "animations/spells/dampen/water4.png",
    "animations/spells/dampen/water5.png",
    "animations/spells/dampen/water6.png",
    "animations/spells/dampen/water7.png",
    "animations/spells/dampen/water8.png",
    "animations/spells/dampen/water9.png",
    "animations/spells/dampen/water10.png",
    "animations/spells/dampen/water11.png",
];

pub const DRY_EFFECTS: [&'static str; DRY_PNG_COUNT] = [
    "animations/spells/dry/Sun_strike1.png",
    "animations/spells/dry/Sun_strike2.png",
    "animations/spells/dry/Sun_strike3.png",
    "animations/spells/dry/Sun_strike4.png",
    "animations/spells/dry/Sun_strike5.png",
    "animations/spells/dry/Sun_strike6.png",
    "animations/spells/dry/Sun_strike7.png",
    "animations/spells/dry/Sun_strike8.png",
];

pub const FIRE_EFFECTS: [&'static str; FIRE_PNG_COUNT] = [
    "animations/spells/fire/comet1.png",
    "animations/spells/fire/comet2.png",
    "animations/spells/fire/comet3.png",
    "animations/spells/fire/comet4.png",
    "animations/spells/fire/comet5.png",
    "animations/spells/fire/comet6.png",
    "animations/spells/fire/comet7.png",
    "animations/spells/fire/comet8.png",
    "animations/spells/fire/comet9.png",
    "animations/spells/fire/comet10.png",
    "animations/spells/fire/comet11.png",
    "animations/spells/fire/comet12.png",
    "animations/spells/fire/comet13.png",
    "animations/spells/fire/comet14.png",
];

pub const FOCUS_EFFECTS: [&'static str; FOCUS_PNG_COUNT] = [
    "animations/spells/focus/Explosion1.png",
    "animations/spells/focus/Explosion2.png",
    "animations/spells/focus/Explosion3.png",
    "animations/spells/focus/Explosion4.png",
    "animations/spells/focus/Explosion5.png",
    "animations/spells/focus/Explosion6.png",
    "animations/spells/focus/Explosion7.png",
    "animations/spells/focus/Explosion8.png",
    "animations/spells/focus/Explosion9.png",
];

pub const FORGET_EFFECTS: [&'static str; FORGET_PNG_COUNT] = [
    "animations/spells/forget/Explosion_1.png",
    "animations/spells/forget/Explosion_2.png",
    "animations/spells/forget/Explosion_3.png",
    "animations/spells/forget/Explosion_4.png",
    "animations/spells/forget/Explosion_5.png",
    "animations/spells/forget/Explosion_6.png",
    "animations/spells/forget/Explosion_7.png",
    "animations/spells/forget/Explosion_8.png",
    "animations/spells/forget/Explosion_9.png",
    "animations/spells/forget/Explosion_10.png",
];

pub const HATE_EFFECTS: [&'static str; HATE_PNG_COUNT] = [
    "animations/spells/hate/Fx01_01.png",
    "animations/spells/hate/Fx01_02.png",
    "animations/spells/hate/Fx01_03.png",
    "animations/spells/hate/Fx01_04.png",
    "animations/spells/hate/Fx01_05.png",
    "animations/spells/hate/Fx01_06.png",
    "animations/spells/hate/Fx01_07.png",
    "animations/spells/hate/Fx01_08.png",
    "animations/spells/hate/Fx01_09.png",
    "animations/spells/hate/Fx01_10.png",
    "animations/spells/hate/Fx01_11.png",
    "animations/spells/hate/Fx01_12.png",
    "animations/spells/hate/Fx01_13.png",
];

pub const HEAL_EFFECTS: [&'static str; HEAL_PNG_COUNT] = [
    "animations/spells/heal/Fx04_01.png",
    "animations/spells/heal/Fx04_02.png",
    "animations/spells/heal/Fx04_03.png",
    "animations/spells/heal/Fx04_04.png",
    "animations/spells/heal/Fx04_05.png",
    "animations/spells/heal/Fx04_06.png",
    "animations/spells/heal/Fx04_07.png",
    "animations/spells/heal/Fx04_08.png",
    "animations/spells/heal/Fx04_09.png",
    "animations/spells/heal/Fx04_10.png",
    "animations/spells/heal/Fx04_11.png",
    "animations/spells/heal/Fx04_12.png",
    "animations/spells/heal/Fx04_13.png",
    "animations/spells/heal/Fx04_14.png",
    "animations/spells/heal/Fx04_15.png",
    "animations/spells/heal/Fx04_16.png",
    "animations/spells/heal/Fx04_17.png",
    "animations/spells/heal/Fx04_18.png",
    "animations/spells/heal/Fx04_19.png",
];

pub const KINDNESS_EFFECTS: [&'static str; KINDNESS_PNG_COUNT] = [
    "animations/spells/heal/Fx06_01.png",
    "animations/spells/heal/Fx06_02.png",
    "animations/spells/heal/Fx06_03.png",
    "animations/spells/heal/Fx06_04.png",
    "animations/spells/heal/Fx06_05.png",
    "animations/spells/heal/Fx06_06.png",
    "animations/spells/heal/Fx06_07.png",
    "animations/spells/heal/Fx06_08.png",
    "animations/spells/heal/Fx06_09.png",
    "animations/spells/heal/Fx06_10.png",
    "animations/spells/heal/Fx06_11.png",
    "animations/spells/heal/Fx06_12.png",
    "animations/spells/heal/Fx06_13.png",
    "animations/spells/heal/Fx06_14.png",
    "animations/spells/heal/Fx06_15.png",
    "animations/spells/heal/Fx06_16.png",
    "animations/spells/heal/Fx06_17.png",
    "animations/spells/heal/Fx06_18.png",
    "animations/spells/heal/Fx06_19.png",
];

pub const MESMERISE_EFFECTS: [&'static str; MESMERISE_PNG_COUNT] = [
    "animations/spells/mesmerise/spiral1.png",
    "animations/spells/mesmerise/spiral2.png",
    "animations/spells/mesmerise/spiral3.png",
    "animations/spells/mesmerise/spiral4.png",
    "animations/spells/mesmerise/spiral5.png",
    "animations/spells/mesmerise/spiral6.png",
    "animations/spells/mesmerise/spiral7.png",
    "animations/spells/mesmerise/spiral8.png",
    "animations/spells/mesmerise/spiral9.png",
    "animations/spells/mesmerise/spiral10.png",
    "animations/spells/mesmerise/spiral11.png",
    "animations/spells/mesmerise/spiral12.png",
    "animations/spells/mesmerise/spiral13.png",
    "animations/spells/mesmerise/spiral14.png",
];

pub const MOBILITY_EFFECTS: [&'static str; MOBILITY_PNG_COUNT] = [
    "animations/spells/mobility/Spikes1.png",
    "animations/spells/mobility/Spikes2.png",
    "animations/spells/mobility/Spikes3.png",
    "animations/spells/mobility/Spikes4.png",
    "animations/spells/mobility/Spikes5.png",
    "animations/spells/mobility/Spikes6.png",
    "animations/spells/mobility/Spikes7.png",
    "animations/spells/mobility/Spikes8.png",
    "animations/spells/mobility/Spikes9.png",
    "animations/spells/mobility/Spikes10.png",
    "animations/spells/mobility/Spikes11.png",
];

pub const PACIFY_EFFECTS: [&'static str; PACIFY_PNG_COUNT] = [
    "animations/spells/pacify/Bll_animation2_1.png",
    "animations/spells/pacify/Bll_animation2_2.png",
    "animations/spells/pacify/Bll_animation2_3.png",
    "animations/spells/pacify/Bll_animation2_4.png",
    "animations/spells/pacify/Bll_animation2_5.png",
    "animations/spells/pacify/Bll_animation2_6.png",
    "animations/spells/pacify/Bll_animation2_7.png",
];

pub const PERVADE_EFFECTS: [&'static str; PERVADE_PNG_COUNT] = [
    "animations/spells/pervade/Fx09_01.png",
    "animations/spells/pervade/Fx09_02.png",
    "animations/spells/pervade/Fx09_03.png",
    "animations/spells/pervade/Fx09_04.png",
    "animations/spells/pervade/Fx09_05.png",
    "animations/spells/pervade/Fx09_06.png",
    "animations/spells/pervade/Fx09_07.png",
    "animations/spells/pervade/Fx09_08.png",
    "animations/spells/pervade/Fx09_09.png",
    "animations/spells/pervade/Fx09_10.png",
    "animations/spells/pervade/Fx09_11.png",
    "animations/spells/pervade/Fx09_12.png",
    "animations/spells/pervade/Fx09_13.png",
];

pub const POISON_EFFECTS: [&'static str; POISON_PNG_COUNT] = [
    "animations/spells/poison/scull1.png",
    "animations/spells/poison/scull2.png",
    "animations/spells/poison/scull3.png",
    "animations/spells/poison/scull4.png",
    "animations/spells/poison/scull5.png",
    "animations/spells/poison/scull6.png",
    "animations/spells/poison/scull7.png",
    "animations/spells/poison/scull8.png",
    "animations/spells/poison/scull9.png",
];

pub const RECOVER_EFFECTS: [&'static str; RECOVER_PNG_COUNT] = [
    "animations/spells/recover/Bll_animation1_1.png",
    "animations/spells/recover/Bll_animation1_2.png",
    "animations/spells/recover/Bll_animation1_3.png",
    "animations/spells/recover/Bll_animation1_4.png",
    "animations/spells/recover/Bll_animation1_5.png",
    "animations/spells/recover/Bll_animation1_6.png",
    "animations/spells/recover/Bll_animation1_7.png",
];

pub const REFLECTION_EFFECTS: [&'static str; REFLECTION_PNG_COUNT] = [
    "animations/spells/reflection/Fx02_01.png",
    "animations/spells/reflection/Fx02_02.png",
    "animations/spells/reflection/Fx02_03.png",
    "animations/spells/reflection/Fx02_04.png",
    "animations/spells/reflection/Fx02_05.png",
    "animations/spells/reflection/Fx02_06.png",
    "animations/spells/reflection/Fx02_07.png",
    "animations/spells/reflection/Fx02_08.png",
    "animations/spells/reflection/Fx02_09.png",
    "animations/spells/reflection/Fx02_10.png",
    "animations/spells/reflection/Fx02_11.png",
    "animations/spells/reflection/Fx02_12.png",
    "animations/spells/reflection/Fx02_13.png",
    "animations/spells/reflection/Fx02_14.png",
    "animations/spells/reflection/Fx02_15.png",
    "animations/spells/reflection/Fx02_16.png",
    "animations/spells/reflection/Fx02_17.png",
    "animations/spells/reflection/Fx02_18.png",
    "animations/spells/reflection/Fx02_19.png",
    "animations/spells/reflection/Fx02_20.png",
    "animations/spells/reflection/Fx02_21.png",
    "animations/spells/reflection/Fx02_22.png",
    "animations/spells/reflection/Fx02_23.png",
];

pub const REMEMBER_EFFECTS: [&'static str; REMEMBER_PNG_COUNT] = [
    "animations/spells/remember/Explosion_1.png",
    "animations/spells/remember/Explosion_2.png",
    "animations/spells/remember/Explosion_3.png",
    "animations/spells/remember/Explosion_4.png",
    "animations/spells/remember/Explosion_5.png",
    "animations/spells/remember/Explosion_6.png",
    "animations/spells/remember/Explosion_7.png",
    "animations/spells/remember/Explosion_8.png",
    "animations/spells/remember/Explosion_9.png",
    "animations/spells/remember/Explosion_10.png",
];

pub const RESURRECT_EFFECTS: [&'static str; RESURRECT_PNG_COUNT] = [
    "animations/spells/resurrect/Fx05_01.png",
    "animations/spells/resurrect/Fx05_02.png",
    "animations/spells/resurrect/Fx05_03.png",
    "animations/spells/resurrect/Fx05_04.png",
    "animations/spells/resurrect/Fx05_05.png",
    "animations/spells/resurrect/Fx05_06.png",
    "animations/spells/resurrect/Fx05_07.png",
    "animations/spells/resurrect/Fx05_08.png",
    "animations/spells/resurrect/Fx05_09.png",
    "animations/spells/resurrect/Fx05_10.png",
    "animations/spells/resurrect/Fx05_11.png",
    "animations/spells/resurrect/Fx05_12.png",
    "animations/spells/resurrect/Fx05_13.png",
    "animations/spells/resurrect/Fx05_14.png",
    "animations/spells/resurrect/Fx05_15.png",
    "animations/spells/resurrect/Fx05_16.png",
    "animations/spells/resurrect/Fx05_17.png",
    "animations/spells/resurrect/Fx05_18.png",
    "animations/spells/resurrect/Fx05_19.png",
];

pub const ROOT_EFFECTS: [&'static str; ROOT_PNG_COUNT] = [
    "animations/spells/root/ice1.png",
    "animations/spells/root/ice2.png",
    "animations/spells/root/ice3.png",
    "animations/spells/root/ice4.png",
    "animations/spells/root/ice5.png",
    "animations/spells/root/ice6.png",
    "animations/spells/root/ice7.png",
    "animations/spells/root/ice8.png",
    "animations/spells/root/ice9.png",
    "animations/spells/root/ice10.png",
    "animations/spells/root/ice11.png",
    "animations/spells/root/ice12.png",
    "animations/spells/root/ice13.png",
];

pub const SERUM_EFFECTS: [&'static str; SERUM_PNG_COUNT] = [
    "animations/spells/serum/Explosion_1.png",
    "animations/spells/serum/Explosion_2.png",
    "animations/spells/serum/Explosion_3.png",
    "animations/spells/serum/Explosion_4.png",
    "animations/spells/serum/Explosion_5.png",
    "animations/spells/serum/Explosion_6.png",
    "animations/spells/serum/Explosion_7.png",
    "animations/spells/serum/Explosion_8.png",
    "animations/spells/serum/Explosion_9.png",
    "animations/spells/serum/Explosion_10.png",
];

pub const STUN_EFFECTS: [&'static str; STUN_PNG_COUNT] = [
    "animations/spells/stun/tesla_ball1.png",
    "animations/spells/stun/tesla_ball2.png",
    "animations/spells/stun/tesla_ball3.png",
    "animations/spells/stun/tesla_ball4.png",
    "animations/spells/stun/tesla_ball5.png",
    "animations/spells/stun/tesla_ball6.png",
    "animations/spells/stun/tesla_ball7.png",
    "animations/spells/stun/tesla_ball8.png",
    "animations/spells/stun/tesla_ball9.png",
    "animations/spells/stun/tesla_ball10.png",
    "animations/spells/stun/tesla_ball11.png",
    "animations/spells/stun/tesla_ball12.png",
    "animations/spells/stun/tesla_ball13.png",
    "animations/spells/stun/tesla_ball14.png",
    "animations/spells/stun/tesla_ball15.png",
    "animations/spells/stun/tesla_ball16.png",
    "animations/spells/stun/tesla_ball17.png",
];

pub const VENOM_EFFECTS: [&'static str; VENOM_PNG_COUNT] = [
    "animations/spells/venom/Explosion_1.png",
    "animations/spells/venom/Explosion_2.png",
    "animations/spells/venom/Explosion_3.png",
    "animations/spells/venom/Explosion_4.png",
    "animations/spells/venom/Explosion_5.png",
    "animations/spells/venom/Explosion_6.png",
    "animations/spells/venom/Explosion_7.png",
    "animations/spells/venom/Explosion_8.png",
    "animations/spells/venom/Explosion_9.png",
    "animations/spells/venom/Explosion_10.png",
];


// .png animation vector for each action (potions)
pub const HEALTH_POTION_EFFECTS: [&'static str; HEALTH_POTION_PNG_COUNT] = [
    "animations/potion/health/Smoke_ring2_1.png",
    "animations/potion/health/Smoke_ring2_2.png",
    "animations/potion/health/Smoke_ring2_3.png",
    "animations/potion/health/Smoke_ring2_4.png",
    "animations/potion/health/Smoke_ring2_5.png",
    "animations/potion/health/Smoke_ring2_6.png",
    "animations/potion/health/Smoke_ring2_7.png",
];

pub const MANA_POTION_EFFECTS: [&'static str; MANA_POTION_PNG_COUNT] = [
    "animations/potion/mana/Smoke_ring2_1.png",
    "animations/potion/mana/Smoke_ring2_2.png",
    "animations/potion/mana/Smoke_ring2_3.png",
    "animations/potion/mana/Smoke_ring2_4.png",
    "animations/potion/mana/Smoke_ring2_5.png",
    "animations/potion/mana/Smoke_ring2_6.png",
    "animations/potion/mana/Smoke_ring2_7.png",
];

pub const STAMINA_POTION_EFFECTS: [&'static str; STAMINA_POTION_PNG_COUNT] = [
    "animations/potion/stamina/1.png",
    "animations/potion/stamina/2.png",
    "animations/potion/stamina/3.png",
    "animations/potion/stamina/4.png",
    "animations/potion/stamina/5.png",
    "animations/potion/stamina/6.png",
    "animations/potion/stamina/7.png",
];

pub const DAMAGE_POTION_EFFECTS: [&'static str; DAMAGE_POTION_PNG_COUNT] = [
    "animations/potion/damage/1_effect_damage_000.png",
    "animations/potion/damage/1_effect_damage_001.png",
    "animations/potion/damage/1_effect_damage_002.png",
    "animations/potion/damage/1_effect_damage_003.png",
    "animations/potion/damage/1_effect_damage_004.png",
    "animations/potion/damage/1_effect_damage_005.png",
    "animations/potion/damage/1_effect_damage_006.png",
    "animations/potion/damage/1_effect_damage_007.png",
    "animations/potion/damage/1_effect_damage_008.png",
    "animations/potion/damage/1_effect_damage_009.png",
];

pub const DEFENCE_POTION_EFFECTS: [&'static str; DEFENCE_POTION_PNG_COUNT] = [
    "animations/potion/defence/1_effect_stone_000.png",
    "animations/potion/defence/1_effect_stone_001.png",
    "animations/potion/defence/1_effect_stone_002.png",
    "animations/potion/defence/1_effect_stone_003.png",
    "animations/potion/defence/1_effect_stone_004.png",
    "animations/potion/defence/1_effect_stone_005.png",
    "animations/potion/defence/1_effect_stone_006.png",
    "animations/potion/defence/1_effect_stone_007.png",
    "animations/potion/defence/1_effect_stone_008.png",
    "animations/potion/defence/1_effect_stone_009.png",
    "animations/potion/defence/1_effect_stone_010.png",
    "animations/potion/defence/1_effect_stone_011.png",
    "animations/potion/defence/1_effect_stone_012.png",
    "animations/potion/defence/1_effect_stone_013.png",
    "animations/potion/defence/1_effect_stone_014.png",
    "animations/potion/defence/1_effect_stone_015.png",
    "animations/potion/defence/1_effect_stone_016.png",
    "animations/potion/defence/1_effect_stone_017.png",
];

pub const MAGIC_DEFENCE_POTION_EFFECTS: [&'static str; MAGIC_DEFENCE_POTION_PNG_COUNT] = [
    "animations/potion/damage/1_effect_def_000.png",
    "animations/potion/damage/1_effect_def_001.png",
    "animations/potion/damage/1_effect_def_002.png",
    "animations/potion/damage/1_effect_def_003.png",
    "animations/potion/damage/1_effect_def_004.png",
    "animations/potion/damage/1_effect_def_005.png",
    "animations/potion/damage/1_effect_def_006.png",
    "animations/potion/damage/1_effect_def_007.png",
    "animations/potion/damage/1_effect_def_008.png",
    "animations/potion/damage/1_effect_def_009.png",
];


// .png animation vector for each action (passive)
pub const BANDAGE_EFFECTS: [&'static str; BANDAGE_PNG_COUNT] = [
    "animations/passive/bandage/blank.png",
];

pub const MEDITATE_EFFECTS: [&'static str; MEDITATE_PNG_COUNT] = [
    "animations/passive/meditate/blank.png",
];

pub const REST_EFFECTS: [&'static str; REST_PNG_COUNT] = [
    "animations/passive/rest/blank.png",
];

// .png animation vector for each action (none)
pub const NONE_EFFECTS: [&'static str; NONE_PNG_COUNT] = [
    "animations/passive/rest/blank.png",
];





pub fn get_png_vector(action: Action) -> &'static [&'static str] {

    match action {

        // Abilities
        Action::LesserBleed => &BLEED_EFFECTS,
        Action::MinorBleed => &BLEED_EFFECTS,
        Action::Bleed => &BLEED_EFFECTS,
        Action::MajorBleed => &BLEED_EFFECTS,
        Action::GreaterBleed => &BLEED_EFFECTS,

        Action::LesserCrush => &CRUSH_EFFECTS,
        Action::MinorCrush => &CRUSH_EFFECTS,
        Action::Crush => &CRUSH_EFFECTS,
        Action::MajorCrush => &CRUSH_EFFECTS,
        Action::GreaterCrush => &CRUSH_EFFECTS,

        Action::LesserExhaust => &EXHAUST_EFFECTS,
        Action::MinorExhaust => &EXHAUST_EFFECTS,
        Action::Exhaust => &EXHAUST_EFFECTS,
        Action::MajorExhaust => &EXHAUST_EFFECTS,
        Action::GreaterExhaust => &EXHAUST_EFFECTS,

        Action::LesserFlurry => &FLURRY_EFFECTS,
        Action::MinorFlurry => &FLURRY_EFFECTS,
        Action::Flurry => &FLURRY_EFFECTS,
        Action::MajorFlurry => &FLURRY_EFFECTS,
        Action::GreaterFlurry => &FLURRY_EFFECTS,

        Action::LesserFury => &FURY_EFFECTS,
        Action::MinorFury => &FURY_EFFECTS,
        Action::Fury => &FURY_EFFECTS,
        Action::MajorFury => &FURY_EFFECTS,
        Action::GreaterFury => &FURY_EFFECTS,

        Action::LesserHeavyBlow => &HEAVY_BLOW_EFFECTS,
        Action::MinorHeavyBlow => &HEAVY_BLOW_EFFECTS,
        Action::HeavyBlow => &HEAVY_BLOW_EFFECTS,
        Action::MajorHeavyBlow => &HEAVY_BLOW_EFFECTS,
        Action::GreaterHeavyBlow => &HEAVY_BLOW_EFFECTS,

        Action::LesserInterrupt => &INTERRUPT_EFFECTS,
        Action::MinorInterrupt => &INTERRUPT_EFFECTS,
        Action::Interrupt => &INTERRUPT_EFFECTS,
        Action::MajorInterrupt => &INTERRUPT_EFFECTS,
        Action::GreaterInterrupt => &INTERRUPT_EFFECTS,

        Action::LesserManaDrain => &MANA_DRAIN_EFFECTS,
        Action::MinorManaDrain => &MANA_DRAIN_EFFECTS,
        Action::ManaDrain => &MANA_DRAIN_EFFECTS,
        Action::MajorManaDrain => &MANA_DRAIN_EFFECTS,
        Action::GreaterManaDrain => &MANA_DRAIN_EFFECTS,

        Action::LesserProtect => &PROTECT_EFFECTS,
        Action::MinorProtect => &PROTECT_EFFECTS,
        Action::Protect => &PROTECT_EFFECTS,
        Action::MajorProtect => &PROTECT_EFFECTS,
        Action::GreaterProtect => &PROTECT_EFFECTS,

        Action::LesserProvoke => &PROVOKE_EFFECTS,
        Action::MinorProvoke => &PROVOKE_EFFECTS,
        Action::Provoke => &PROVOKE_EFFECTS,
        Action::MajorProvoke => &PROVOKE_EFFECTS,
        Action::GreaterProvoke => &PROVOKE_EFFECTS,

        Action::LesserSlash => &SLASH_EFFECTS,
        Action::MinorSlash => &SLASH_EFFECTS,
        Action::Slash => &SLASH_EFFECTS,
        Action::MajorSlash => &SLASH_EFFECTS,
        Action::GreaterSlash => &SLASH_EFFECTS,

        // Spells
        Action::LesserAnger => &ANGER_EFFECTS,
        Action::MinorAnger => &ANGER_EFFECTS,
        Action::Anger => &ANGER_EFFECTS,
        Action::MajorAnger => &ANGER_EFFECTS,
        Action::GreaterAnger => &ANGER_EFFECTS,

        Action::LesserCalm => &CALM_EFFECTS,
        Action::MinorCalm => &CALM_EFFECTS,
        Action::Calm => &CALM_EFFECTS,
        Action::MajorCalm => &CALM_EFFECTS,
        Action::GreaterCalm => &CALM_EFFECTS,

        Action::LesserClarify => &CLARIFY_EFFECTS,
        Action::MinorClarify => &CLARIFY_EFFECTS,
        Action::Clarify => &CLARIFY_EFFECTS,
        Action::MajorClarify => &CLARIFY_EFFECTS,
        Action::GreaterClarify => &CLARIFY_EFFECTS,

        Action::LesserConfuse => &CONFUSE_EFFECTS,
        Action::MinorConfuse => &CONFUSE_EFFECTS,
        Action::Confuse => &CONFUSE_EFFECTS,
        Action::MajorConfuse => &CONFUSE_EFFECTS,
        Action::GreaterConfuse => &CONFUSE_EFFECTS,
        
        Action::LesserCure => &CURE_EFFECTS,
        Action::MinorCure => &CURE_EFFECTS,
        Action::Cure => &CURE_EFFECTS,
        Action::MajorCure => &CURE_EFFECTS,
        Action::GreaterCure => &CURE_EFFECTS,

        Action::LesserDampen => &DAMPEN_EFFECTS,
        Action::MinorDampen => &DAMPEN_EFFECTS,
        Action::Dampen => &DAMPEN_EFFECTS,
        Action::MajorDampen => &DAMPEN_EFFECTS,
        Action::GreaterDampen => &DAMPEN_EFFECTS,

        Action::LesserDry => &DRY_EFFECTS,
        Action::MinorDry => &DRY_EFFECTS,
        Action::Dry => &DRY_EFFECTS,
        Action::MajorDry => &DRY_EFFECTS,
        Action::GreaterDry => &DRY_EFFECTS,

        Action::FireTouch => &FIRE_EFFECTS,
        Action::FireDart => &FIRE_EFFECTS,
        Action::FireChannel => &FIRE_EFFECTS,
        Action::Fireball => &FIRE_EFFECTS,
        Action::Meteor => &FIRE_EFFECTS,
        Action::Explosion => &FIRE_EFFECTS,

        Action::LesserFocus => &FOCUS_EFFECTS,
        Action::MinorFocus => &FOCUS_EFFECTS,
        Action::Focus => &FOCUS_EFFECTS,
        Action::MajorFocus => &FOCUS_EFFECTS,
        Action::GreaterFocus => &FOCUS_EFFECTS,

        Action::LesserForget => &FORGET_EFFECTS,
        Action::MinorForget => &FORGET_EFFECTS,
        Action::Forget => &FORGET_EFFECTS,
        Action::MajorForget => &FORGET_EFFECTS,
        Action::GreaterForget => &FORGET_EFFECTS,

        Action::LesserHate => &HATE_EFFECTS,
        Action::MinorHate => &HATE_EFFECTS,
        Action::Hate => &HATE_EFFECTS,
        Action::MajorHate => &HATE_EFFECTS,
        Action::GreaterHate => &HATE_EFFECTS,

        Action::LesserHeal => &HEAL_EFFECTS,
        Action::MinorHeal => &HEAL_EFFECTS,
        Action::Heal => &HEAL_EFFECTS,
        Action::MajorHeal => &HEAL_EFFECTS,
        Action::GreaterHeal => &HEAL_EFFECTS,

        Action::LesserKindness => &KINDNESS_EFFECTS,
        Action::MinorKindness => &KINDNESS_EFFECTS,
        Action::Kindness => &KINDNESS_EFFECTS,
        Action::MajorKindness => &KINDNESS_EFFECTS,
        Action::GreaterKindness => &KINDNESS_EFFECTS,

        Action::LesserMesmerise => &MESMERISE_EFFECTS,
        Action::MinorMesmerise => &MESMERISE_EFFECTS,
        Action::Mesmerise => &MESMERISE_EFFECTS,
        Action::MajorMesmerise => &MESMERISE_EFFECTS,
        Action::GreaterMesmerise => &MESMERISE_EFFECTS,

        Action::LesserMobility => &MOBILITY_EFFECTS,
        Action::MinorMobility => &MOBILITY_EFFECTS,
        Action::Mobility => &MOBILITY_EFFECTS,
        Action::MajorMobility => &MOBILITY_EFFECTS,
        Action::GreaterMobility => &MOBILITY_EFFECTS,

        Action::LesserPacify => &PACIFY_EFFECTS,
        Action::MinorPacify => &PACIFY_EFFECTS,
        Action::Pacify => &PACIFY_EFFECTS,
        Action::MajorPacify => &PACIFY_EFFECTS,
        Action::GreaterPacify => &PACIFY_EFFECTS,

        Action::LesserPervade => &PERVADE_EFFECTS,
        Action::MinorPervade => &PERVADE_EFFECTS,
        Action::Pervade => &PERVADE_EFFECTS,
        Action::MajorPervade => &PERVADE_EFFECTS,
        Action::GreaterPervade => &PERVADE_EFFECTS,

        Action::LesserPoison => &POISON_EFFECTS,
        Action::MinorPoison => &POISON_EFFECTS,
        Action::Poison => &POISON_EFFECTS,
        Action::MajorPoison => &POISON_EFFECTS,
        Action::GreaterPoison => &POISON_EFFECTS,

        Action::LesserRecover => &RECOVER_EFFECTS,
        Action::MinorRecover => &RECOVER_EFFECTS,
        Action::Recover => &RECOVER_EFFECTS,
        Action::MajorRecover => &RECOVER_EFFECTS,
        Action::GreaterRecover => &RECOVER_EFFECTS,

        Action::LesserReflection => &REFLECTION_EFFECTS,
        Action::MinorReflection => &REFLECTION_EFFECTS,
        Action::Reflection => &REFLECTION_EFFECTS,
        Action::MajorReflection => &REFLECTION_EFFECTS,
        Action::GreaterReflection => &REFLECTION_EFFECTS,

        Action::LesserRemember => &REMEMBER_EFFECTS,
        Action::MinorRemember => &REMEMBER_EFFECTS,
        Action::Remember => &REMEMBER_EFFECTS,
        Action::MajorRemember => &REMEMBER_EFFECTS,
        Action::GreaterRemember => &REMEMBER_EFFECTS,

        Action::LesserResurrect => &RESURRECT_EFFECTS,
        Action::MinorResurrect => &RESURRECT_EFFECTS,
        Action::Resurrect => &RESURRECT_EFFECTS,
        Action::MajorResurrect => &RESURRECT_EFFECTS,
        Action::GreaterResurrect => &RESURRECT_EFFECTS,

        Action::LesserRoot => &ROOT_EFFECTS,
        Action::MinorRoot => &ROOT_EFFECTS,
        Action::Root => &ROOT_EFFECTS,
        Action::MajorRoot => &ROOT_EFFECTS,
        Action::GreaterRoot => &ROOT_EFFECTS,

        Action::LesserSerum => &SERUM_EFFECTS,
        Action::MinorSerum => &SERUM_EFFECTS,
        Action::Serum => &SERUM_EFFECTS,
        Action::MajorSerum => &SERUM_EFFECTS,
        Action::GreaterSerum => &SERUM_EFFECTS,
        
        Action::LesserStun => &STUN_EFFECTS,
        Action::MinorStun => &STUN_EFFECTS,
        Action::Stun => &STUN_EFFECTS,
        Action::MajorStun => &STUN_EFFECTS,
        Action::GreaterStun => &STUN_EFFECTS,

        Action::LesserVenom => &VENOM_EFFECTS,
        Action::MinorVenom => &VENOM_EFFECTS,
        Action::Venom => &VENOM_EFFECTS,
        Action::MajorVenom => &VENOM_EFFECTS,
        Action::GreaterVenom => &VENOM_EFFECTS,

        // Potions
        Action::LesserHealth => &HEALTH_POTION_EFFECTS,
        Action::MinorHealth => &HEALTH_POTION_EFFECTS,
        Action::Health => &HEALTH_POTION_EFFECTS,
        Action::MajorHealth => &HEALTH_POTION_EFFECTS,
        Action::GreaterHealth => &HEALTH_POTION_EFFECTS,

        Action::LesserMana => &MANA_POTION_EFFECTS,
        Action::MinorMana => &MANA_POTION_EFFECTS,
        Action::Mana => &MANA_POTION_EFFECTS,
        Action::MajorMana => &MANA_POTION_EFFECTS,
        Action::GreaterMana => &MANA_POTION_EFFECTS,

        Action::LesserStamina => &STAMINA_POTION_EFFECTS,
        Action::MinorStamina => &STAMINA_POTION_EFFECTS,
        Action::Stamina => &STAMINA_POTION_EFFECTS,
        Action::MajorStamina => &STAMINA_POTION_EFFECTS,
        Action::GreaterStamina => &STAMINA_POTION_EFFECTS,

        Action::LesserDamage => &DAMAGE_POTION_EFFECTS,
        Action::MinorDamage => &DAMAGE_POTION_EFFECTS,
        Action::Damage => &DAMAGE_POTION_EFFECTS,
        Action::MajorDamage => &DAMAGE_POTION_EFFECTS,
        Action::GreaterDamage => &DAMAGE_POTION_EFFECTS,

        Action::LesserDefence => &DEFENCE_POTION_EFFECTS,
        Action::MinorDefence => &DEFENCE_POTION_EFFECTS,
        Action::Defence => &DEFENCE_POTION_EFFECTS,
        Action::MajorDefence => &DEFENCE_POTION_EFFECTS,
        Action::GreaterDefence => &DEFENCE_POTION_EFFECTS,

        Action::LesserMagicDefence => &MAGIC_DEFENCE_POTION_EFFECTS,
        Action::MinorMagicDefence => &MAGIC_DEFENCE_POTION_EFFECTS,
        Action::MagicDefence => &MAGIC_DEFENCE_POTION_EFFECTS,
        Action::MajorMagicDefence => &MAGIC_DEFENCE_POTION_EFFECTS,
        Action::GreaterMagicDefence => &MAGIC_DEFENCE_POTION_EFFECTS,

        // Passive
        Action::Bandage => &BANDAGE_EFFECTS,
        Action::Meditate => &MEDITATE_EFFECTS,
        Action::Rest => &REST_EFFECTS,

        Action::None => &NONE_EFFECTS
    }
}

pub fn get_png_count(action: Action) -> u32 {

    match action {
        
        // Abilities
        Action::LesserBleed => 7,
        Action::MinorBleed => 7,
        Action::Bleed => 7,
        Action::MajorBleed => 7,
        Action::GreaterBleed => 7,

        Action::LesserCrush => 19,
        Action::MinorCrush => 19,
        Action::Crush => 19,
        Action::MajorCrush => 19,
        Action::GreaterCrush => 19,

        Action::LesserExhaust => 9,
        Action::MinorExhaust => 9,
        Action::Exhaust => 9,
        Action::MajorExhaust => 9,
        Action::GreaterExhaust => 9,

        Action::LesserFlurry => 10,
        Action::MinorFlurry => 10,
        Action::Flurry => 10,
        Action::MajorFlurry => 10,
        Action::GreaterFlurry => 10,

        Action::LesserFury => 16,
        Action::MinorFury => 16,
        Action::Fury => 16,
        Action::MajorFury => 16,
        Action::GreaterFury => 16,

        Action::LesserHeavyBlow => 10,
        Action::MinorHeavyBlow => 10,
        Action::HeavyBlow => 10,
        Action::MajorHeavyBlow => 10,
        Action::GreaterHeavyBlow => 10,

        Action::LesserInterrupt => 16,
        Action::MinorInterrupt => 16,
        Action::Interrupt => 16,
        Action::MajorInterrupt => 16,
        Action::GreaterInterrupt => 16,

        Action::LesserManaDrain => 18,
        Action::MinorManaDrain => 18,
        Action::ManaDrain => 18,
        Action::MajorManaDrain => 18,
        Action::GreaterManaDrain => 18,

        Action::LesserProtect => 10,
        Action::MinorProtect => 10,
        Action::Protect => 10,
        Action::MajorProtect => 10,
        Action::GreaterProtect => 10,

        Action::LesserProvoke => 20,
        Action::MinorProvoke => 20,
        Action::Provoke => 20,
        Action::MajorProvoke => 20,
        Action::GreaterProvoke => 20,

        Action::LesserSlash => 10,
        Action::MinorSlash => 10,
        Action::Slash => 10,
        Action::MajorSlash => 10,
        Action::GreaterSlash => 10,

        // Spells
        Action::LesserAnger => 10,
        Action::MinorAnger => 10,
        Action::Anger => 10,
        Action::MajorAnger => 10,
        Action::GreaterAnger => 10,

        Action::LesserCalm => 10,
        Action::MinorCalm => 10,
        Action::Calm => 10,
        Action::MajorCalm => 10,
        Action::GreaterCalm => 10,

        Action::LesserClarify => 13,
        Action::MinorClarify => 13,
        Action::Clarify => 13,
        Action::MajorClarify => 13,
        Action::GreaterClarify => 13,

        Action::LesserConfuse => 11,
        Action::MinorConfuse => 11,
        Action::Confuse => 11,
        Action::MajorConfuse => 11,
        Action::GreaterConfuse => 11,
        
        Action::LesserCure => 10,
        Action::MinorCure => 10,
        Action::Cure => 10,
        Action::MajorCure => 10,
        Action::GreaterCure => 10,

        Action::LesserDampen => 11,
        Action::MinorDampen => 11,
        Action::Dampen => 11,
        Action::MajorDampen => 11,
        Action::GreaterDampen => 11,

        Action::LesserDry => 8,
        Action::MinorDry => 8,
        Action::Dry => 8,
        Action::MajorDry => 8,
        Action::GreaterDry => 8,

        Action::FireTouch => 14,
        Action::FireDart => 14,
        Action::FireChannel => 14,
        Action::Fireball => 14,
        Action::Meteor => 14,
        Action::Explosion => 14,

        Action::LesserFocus => 9,
        Action::MinorFocus => 9,
        Action::Focus => 9,
        Action::MajorFocus => 9,
        Action::GreaterFocus => 9,

        Action::LesserForget => 10,
        Action::MinorForget => 10,
        Action::Forget => 10,
        Action::MajorForget => 10,
        Action::GreaterForget => 10,

        Action::LesserHate => 13,
        Action::MinorHate => 13,
        Action::Hate => 13,
        Action::MajorHate => 13,
        Action::GreaterHate => 13,

        Action::LesserHeal => 19,
        Action::MinorHeal => 19,
        Action::Heal => 19,
        Action::MajorHeal => 19,
        Action::GreaterHeal => 19,

        Action::LesserKindness => 19,
        Action::MinorKindness => 19,
        Action::Kindness => 19,
        Action::MajorKindness => 19,
        Action::GreaterKindness => 19,

        Action::LesserMesmerise => 14,
        Action::MinorMesmerise => 14,
        Action::Mesmerise => 14,
        Action::MajorMesmerise => 14,
        Action::GreaterMesmerise => 14,

        Action::LesserMobility => 11,
        Action::MinorMobility => 11,
        Action::Mobility => 11,
        Action::MajorMobility => 11,
        Action::GreaterMobility => 11,

        Action::LesserPacify => 7,
        Action::MinorPacify => 7,
        Action::Pacify => 7,
        Action::MajorPacify => 7,
        Action::GreaterPacify => 7,

        Action::LesserPervade => 13,
        Action::MinorPervade => 13,
        Action::Pervade => 13,
        Action::MajorPervade => 13,
        Action::GreaterPervade => 13,

        Action::LesserPoison => 9,
        Action::MinorPoison => 9,
        Action::Poison => 9,
        Action::MajorPoison => 9,
        Action::GreaterPoison => 9,

        Action::LesserRecover => 7,
        Action::MinorRecover => 7,
        Action::Recover => 7,
        Action::MajorRecover => 7,
        Action::GreaterRecover => 7,

        Action::LesserReflection => 23,
        Action::MinorReflection => 23,
        Action::Reflection => 23,
        Action::MajorReflection => 23,
        Action::GreaterReflection => 23,

        Action::LesserRemember => 10,
        Action::MinorRemember => 10,
        Action::Remember => 10,
        Action::MajorRemember => 10,
        Action::GreaterRemember => 10,

        Action::LesserResurrect => 19,
        Action::MinorResurrect => 19,
        Action::Resurrect => 19,
        Action::MajorResurrect => 19,
        Action::GreaterResurrect => 19,

        Action::LesserRoot => 13,
        Action::MinorRoot => 13,
        Action::Root => 13,
        Action::MajorRoot => 13,
        Action::GreaterRoot => 13,

        Action::LesserSerum => 10,
        Action::MinorSerum => 10,
        Action::Serum => 10,
        Action::MajorSerum => 10,
        Action::GreaterSerum => 10,
        
        Action::LesserStun => 17,
        Action::MinorStun => 17,
        Action::Stun => 17,
        Action::MajorStun => 17,
        Action::GreaterStun => 17,

        Action::LesserVenom => 10,
        Action::MinorVenom => 10,
        Action::Venom => 10,
        Action::MajorVenom => 10,
        Action::GreaterVenom => 10,

        // Potions
        Action::LesserHealth => 7,
        Action::MinorHealth => 7,
        Action::Health => 7,
        Action::MajorHealth => 7,
        Action::GreaterHealth => 7,

        Action::LesserMana => 7,
        Action::MinorMana => 7,
        Action::Mana => 7,
        Action::MajorMana => 7,
        Action::GreaterMana => 7,

        Action::LesserStamina => 7,
        Action::MinorStamina => 7,
        Action::Stamina => 7,
        Action::MajorStamina => 7,
        Action::GreaterStamina => 7,

        Action::LesserDamage => 18,
        Action::MinorDamage => 18,
        Action::Damage => 18,
        Action::MajorDamage => 18,
        Action::GreaterDamage => 18,

        Action::LesserDefence => 18,
        Action::MinorDefence => 18,
        Action::Defence => 18,
        Action::MajorDefence => 18,
        Action::GreaterDefence => 18,

        Action::LesserMagicDefence => 10,
        Action::MinorMagicDefence => 10,
        Action::MagicDefence => 10,
        Action::MajorMagicDefence => 10,
        Action::GreaterMagicDefence => 10,

        // Passive
        Action::Bandage => 1,
        Action::Meditate => 1,
        Action::Rest => 1,

        Action::None => 1
    }
}