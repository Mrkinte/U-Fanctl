pub const MIN_SPEED: i32 = 5;
pub const MAX_SPEED: i32 = 100;

pub fn percent_to_byte(percent: i32) -> u8 {
    let speed = percent.clamp(MIN_SPEED, MAX_SPEED);
    (255.0 * speed as f64 / 100.0).round_ties_even() as u8
}

pub fn byte_to_percent(byte: u8) -> i32 {
    (byte as f64 * 100.0 / 255.0).round_ties_even() as i32
}
