//! Sizes and speeds as a person says them, from a millimetre to the galaxy.

use super::{AU, LIGHT_YEAR};

/// Unit, metres, and the smallest number of metres that uses it
const UNITS: [(&str, f64, f64); 6] =
    [("ly", LIGHT_YEAR, 0.1 * LIGHT_YEAR), ("AU", AU, 0.1 * AU), ("million km", 1e9, 1e9), ("km", 1e3, 1e3), ("m", 1.0, 1.0), ("cm", 0.01, 0.0)];
const SPEED_UNITS: [(&str, f64, f64); 5] =
    [("ly/s", LIGHT_YEAR, 0.1 * LIGHT_YEAR), ("AU/s", AU, 0.1 * AU), ("times light", 2.998e8, 2.998e8), ("km/s", 1e3, 1e3), ("m/s", 1.0, 0.0)];

fn say(m: f64, units: &[(&str, f64, f64)]) -> String {
    let (name, one, _) = units.iter().find(|u| m.abs() >= u.2).unwrap_or(&units[units.len() - 1]);
    format!("{} {name}", number(m / one))
}
pub fn distance(m: f64) -> String {
    say(m, &UNITS)
}
pub fn speed(m: f64) -> String {
    say(m, &SPEED_UNITS)
}
/// Three digits, and a space between thousands
pub fn number(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let digits = 2 - v.abs().log10().floor() as i32;
    let step = 10f64.powi(-digits);
    let t = format!("{:.*}", digits.max(0) as usize, (v / step).round() * step);
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t };
    let (whole, rest) = t.split_once('.').map_or((t, String::new()), |(a, b)| (a, format!(".{b}")));
    let mut out = String::new();
    for (k, c) in whole.chars().enumerate() {
        if k > 0 && whole.len() > 4 && (whole.len() - k) % 3 == 0 && !out.ends_with('-') {
            out.push(' ');
        }
        out.push(c);
    }
    out + &rest
}
/// Reads "50ly", "40000 km", "2.5au" or "300" (metres)
pub fn read(t: &str) -> Option<f64> {
    let t = t.trim().to_lowercase();
    let cut = t.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))).unwrap_or(t.len());
    let (n, unit) = t.split_at(cut);
    // 1e15 has a letter that is not a unit
    if let Ok(v) = t.parse::<f64>() {
        return Some(v).filter(|v| v.is_finite());
    }
    let one = match unit.trim() { "ly" => LIGHT_YEAR, "au" => AU, "km" => 1e3, "m" => 1.0, _ => return None };
    n.parse::<f64>().ok().map(|v| v * one).filter(|v| v.is_finite())
}
/// The LOD of a size in metres (section 2)
pub fn level(m: f64) -> i32 {
    (21.0 - m.max(1e-9).log10()).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_and_reads() {
        assert_eq!([1.0, 6400e3, 4e8, 1.496e11, 50.0 * LIGHT_YEAR, 105_700.0 * LIGHT_YEAR].map(distance), ["1 m", "6400 km", "400 000 km", "1 AU", "50 ly", "106 000 ly"]);
        assert_eq!([1.0, 2.5e4, 100.0 * LIGHT_YEAR].map(speed), ["1 m/s", "25 km/s", "100 ly/s"]);
        assert_eq!(["50ly", "40000 km", "2.5au", "300", "1e3"].map(|t| read(t).map(|v| v.round())), [Some((50.0 * LIGHT_YEAR).round()), Some(4e7), Some(2.5 * AU), Some(300.0), Some(1000.0)]);
        assert_eq!([read("x"), read("5 miles"), read("nan")], [None; 3]);
        assert_eq!([level(1e21), level(1e7), level(1.0)], [0, 14, 21]);
    }
}
