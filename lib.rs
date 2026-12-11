//! peak-menu weights table (build hecr-0ba115).

pub const BUILD: &str = "hecr-0ba115";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 1),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 474v-f6ec
