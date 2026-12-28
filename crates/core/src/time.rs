//! The time of the galaxy (section 12). It is an input of what moves, never a part of a seed.
//!
//! Whole seconds with a sign, and the part of a second. 0 is 1 January 2026, 00:00 UTC; before that is negative. It
//! reaches 292 billion years each way. One 64-bit float would have steps of 64 seconds at 10 billion years.

/// Seconds from 1970 to 0
const FROM_1970: i64 = 1_767_225_600;
const DAY: i64 = 86_400;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Time {
    s: i64,
    /// 0 to 1, never 1
    part: f64,
}

impl Time {
    pub fn from_seconds(s: f64) -> Self {
        Time::default().plus(s)
    }
    /// By the clock of the computer
    pub fn now() -> Self {
        let past = std::time::UNIX_EPOCH;
        let s = match std::time::SystemTime::now().duration_since(past) { Ok(d) => d.as_secs_f64(), Err(e) => -e.duration().as_secs_f64() };
        Time { s: -FROM_1970, part: 0.0 }.plus(s)
    }
    /// Seconds later, or earlier. At the end of the numbers it stops.
    pub fn plus(self, seconds: f64) -> Self {
        let sum = self.part + seconds;
        let whole = sum.floor();
        // a very small step back can round up to a full second
        let (whole, part) = if sum - whole >= 1.0 { (whole + 1.0, 0.0) } else { (whole, sum - whole) };
        Time { s: self.s.saturating_add(whole as i64), part }
    }

    /// Seconds since the last start of a period, 0 to `period`. It is exact for any date.
    fn since(self, period: f64) -> f64 {
        const HALF: i64 = 1 << 32;
        // both numbers fit a float with no loss, and the rest of a division is exact
        let high = (self.s.div_euclid(HALF) as f64 * HALF as f64) % period;
        let low = (self.s.rem_euclid(HALF) as f64 + self.part) % period;
        (high + low).rem_euclid(period)
    }
    /// The part of the present turn, 0 to 1, of what turns once in `period` seconds
    pub fn turn(self, period: f64) -> f64 {
        self.since(period) / period
    }
    /// For a shader that cannot count far: seconds from 0 up to `most`, down to 0, and so on. It never jumps.
    pub fn swing(self, most: f64) -> f64 {
        let t = self.since(2.0 * most);
        t.min(2.0 * most - t)
    }

    /// "2026-12-28T15:04:05.250Z". Years are those of ISO 8601: 0 is 1 BC, and -22974 is 25 000 years before 2026.
    pub fn date(self) -> String {
        let ms = (self.part * 1000.0).round() as i64;
        let s = self.s.saturating_add(ms / 1000);
        let (days, clock) = (s.div_euclid(DAY), s.rem_euclid(DAY));
        let (y, m, d) = civil(days + FROM_1970 / DAY);
        let sign = if y < 0 { "-" } else { "" };
        format!("{sign}{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", y.abs(), clock / 3600, clock / 60 % 60, clock % 60, ms % 1000)
    }
    /// For a person: "2026-12-28 15:04 UTC"
    pub fn short(self) -> String {
        let d = self.date();
        format!("{} UTC", d[..d.len() - 8].replace('T', " "))
    }
    /// A date as `date` gives it. The time of the day can be missing, or its seconds, or the Z.
    pub fn read(t: &str) -> Option<Self> {
        let (day, clock) = t.trim().split_once(['T', ' ']).unwrap_or((t.trim(), "0:0"));
        let (before, day) = day.strip_prefix('-').map_or((false, day), |d| (true, d));
        let digits = |v: &str| v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse::<i64>().ok()).flatten();
        let mut p = day.split('-').map(digits);
        let (y, m, d) = (p.next()??, p.next().unwrap_or(Some(1))?, p.next().unwrap_or(Some(1))?);
        let y = if before { -y } else { y };
        if p.next().is_some() || y.abs() > 292_000_000_000 || !(1..=12).contains(&m) {
            return None;
        }
        let days = days(y, m, d);
        // no 31 February
        if civil(days) != (y, m, d) {
            return None;
        }
        let mut c = clock.trim_end_matches('Z').split(':');
        let (h, min) = (digits(c.next()?)?, digits(c.next()?)?);
        let sec = c.next().map_or(Some(0.0), |s| s.parse::<f64>().ok())?;
        if c.next().is_some() || h > 23 || min > 59 || !(0.0..60.0).contains(&sec) {
            return None;
        }
        Some(Time { s: (days - FROM_1970 / DAY) * DAY + h * 3600 + min * 60, part: 0.0 }.plus(sec))
    }
}

/// Days from 1 January 1970 to a date (the usual calendar, also before it was made), and back. A year starts in March
/// here, so that the day of a leap year is its last one.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, year) = (y.div_euclid(400), y.rem_euclid(400));
    let day = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + year * 365 + year / 4 - year / 100 + day - 719_468
}
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let (era, day) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let k = (5 * day + 2) / 153;
    let m = if k < 10 { k + 3 } else { k - 9 };
    (year + era * 400 + (m <= 2) as i64, m, day - (153 * k + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: f64 = 31_556_952.0;

    #[test]
    fn dates_go_there_and_back() {
        assert_eq!(Time::default().date(), "2026-01-01T00:00:00.000Z");
        assert_eq!(Time::from_seconds(-0.25).date(), "2025-12-31T23:59:59.750Z");
        assert_eq!(Time::from_seconds(5.9999).date(), "2026-01-01T00:00:06.000Z");
        assert_eq!(Time::read("1970-01-01").unwrap().s, -FROM_1970);
        assert_eq!(Time::read("2026-12-28 15:04").unwrap().short(), "2026-12-28 15:04 UTC");
        // 25 000 years ago, before the year 0, the Big Bang, and the far future
        for d in ["-22974-06-01T12:30:15.125Z", "0000-02-29T00:00:00.000Z", "-0001-12-31T00:00:00.000Z", "-13800000000-01-01T00:00:00.000Z", "290000000000-07-04T01:02:03.000Z"] {
            assert_eq!(Time::read(d).map(Time::date).as_deref(), Some(d));
        }
        for k in -400_000..400_000 {
            let (y, m, d) = civil(k);
            assert_eq!(days(y, m, d), k);
        }
        for bad in ["", "x", "2026-13-01", "2026-02-30", "2026-01-01T24:00", "2026-01-01T1", "2026-01-01T00:00:60", "2026-01-01-01", "--5", "2026-+1-01", "293000000000-01-01"] {
            assert_eq!(Time::read(bad), None, "{bad}");
        }
    }

    #[test]
    fn it_is_as_exact_long_ago_as_today() {
        let day = 86_164.1;
        for years in [0.0, -25_000.0, 1e6, -13.8e9, 200e9] {
            let t = Time::from_seconds(years * YEAR);
            // a frame moves it by a frame
            let step = (t.plus(1.0 / 60.0).turn(day) - t.turn(day)).rem_euclid(1.0) * day;
            assert!((step - 1.0 / 60.0).abs() < 1e-5, "{years}: {step}");
            assert!((0.0..=1.0).contains(&t.turn(day)));
        }
        // the end of the numbers is not a crash
        assert_eq!(Time::from_seconds(1e30).s, i64::MAX);
        assert_eq!(Time::from_seconds(-1e30).s, i64::MIN);
        Time::from_seconds(1e30).date();
        Time::from_seconds(-1e30).date();
    }

    #[test]
    fn a_swing_does_not_jump() {
        let mut t = Time::from_seconds(-50.0);
        assert_eq!(Time::from_seconds(7.0).swing(20.0), 7.0);
        for _ in 0..2000 {
            let next = t.plus(0.1);
            assert!((next.swing(20.0) - t.swing(20.0)).abs() < 0.1001 && (0.0..=20.0).contains(&t.swing(20.0)));
            t = next;
        }
    }
}
