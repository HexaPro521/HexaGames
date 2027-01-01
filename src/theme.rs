//! Colours of boards and cards. Everything else comes from `hexa_ui::Palette`.

use eframe::egui::Color32;

const fn hex(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

pub const SQUARE_LIGHT: Color32 = hex(0xD9D3E3);
pub const SQUARE_DARK: Color32 = hex(0x83759B);
pub const SQUARE_LAST: Color32 = Color32::from_rgba_premultiplied(0x60, 0x50, 0x08, 0x70);
pub const SQUARE_PICK: Color32 = Color32::from_rgba_premultiplied(0x18, 0x60, 0x68, 0x80);
pub const SQUARE_CHECK: Color32 = Color32::from_rgba_premultiplied(0x98, 0x18, 0x18, 0xA0);
pub const HINT: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 0x48);
pub const PIECE_LIGHT: Color32 = hex(0xFAFAFA);
pub const PIECE_DARK: Color32 = hex(0x2B2830);

pub const CARD: Color32 = hex(0xFAFAFA);
pub const CARD_EDGE: Color32 = hex(0xB4B4BC);
pub const CARD_BACK: Color32 = hex(0x4A2A63);
/// Mahjong tiles: the bamboo at their back, what lies in the shade, and signs.
pub const MAHJONG_EDGE: Color32 = hex(0x2F8F6B);
pub const MAHJONG_SHADE: Color32 = hex(0x3A3344);
pub const MAHJONG_BLUE: Color32 = hex(0x1D5FBF);
pub const MAHJONG_SUN: Color32 = hex(0xE39A1C);
pub const SUIT_BLACK: Color32 = hex(0x26262B);
pub const SUIT_RED: Color32 = hex(0xC62828);

/// The numbers one to eight between the mines.
pub fn count(n: usize, dark: bool) -> Color32 {
    const DARK: [u32; 8] = [0x7DB7FF, 0x7EDC8A, 0xFF8A80, 0xC9A6FF, 0xFFB86B, 0x67E8F9, 0xE4E4E7, 0xA1A1AA];
    const LIGHT: [u32; 8] = [0x1D5FBF, 0x1E7B34, 0xC62828, 0x6B2FB3, 0xA35200, 0x0E7490, 0x1F1F23, 0x5F5F68];
    hex((if dark { DARK } else { LIGHT })[(n - 1).min(7)])
}
/// The tiles of 2048 and their text, from the app's cyan to its magenta.
pub fn tile(v: u32) -> (Color32, Color32) {
    const ALL: [u32; 11] = [0xCFF5FB, 0xA5EEF8, 0x67E8F9, 0x6CC4F2, 0x7AA5EE, 0x8B8AE8, 0x9D70E0, 0xB057DB, 0xC03AD6, 0xC026D3, 0xA21CAF];
    let k = v.max(2).ilog2() as usize - 1;
    (hex(ALL[k.min(10)]), if k < 5 { hex(0x1F1F23) } else { Color32::WHITE })
}
/// Letters at the right place, and letters that belong elsewhere.
pub const WORD_RIGHT: Color32 = hex(0x2E8B57);
pub const WORD_ELSEWHERE: Color32 = hex(0xB07A12);
/// Signs and the energy over the picture of the rolling rock.
pub const HILL_WARN: Color32 = hex(0xD93636);
pub const HILL_ENERGY: Color32 = hex(0x2FB6CC);
/// The race: what a drift has earned.
pub const RACE_SMALL: Color32 = hex(0x6CC4F2);
pub const RACE_LARGE: Color32 = hex(0xF29A2E);
/// On a map: gates that give a boost, and pads that throw a car up.
pub const RACE_GATE: Color32 = hex(0xE86FC0);
pub const RACE_JUMP: Color32 = hex(0x6FD66B);
/// On a map, where the road is low.
pub const RACE_LOW: Color32 = hex(0x2F5FC4);
/// Glowing lava.
pub const RACE_LAVA: Color32 = hex(0xE0561B);
pub const SNAKE_HEAD: Color32 = hex(0x67E8F9);
pub const SNAKE_BODY: Color32 = hex(0x3BA9BD);
pub const SNAKE_FOOD: Color32 = hex(0xE05BEF);
/// The seven falling blocks.
pub const BLOCKS: [Color32; 7] = [hex(0x67E8F9), hex(0xF5C451), hex(0xC06BF0), hex(0x7EDC8A), hex(0xF47B8F), hex(0x7AA5EE), hex(0xF5A05B)];
