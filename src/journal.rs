//! Journal on stderr, lines "serial,YYYY/MM/DD HH:MM:SS,message".
// ponytail: UTC time (std has no local zone); use a date crate if local time is needed.

use std::fmt;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQUENCE: AtomicU32 = AtomicU32::new(0);

#[macro_export]
macro_rules! note {
    ($($t:tt)*) => { $crate::journal::record(format_args!($($t)*)) };
}

pub fn record(msg: fmt::Arguments<'_>) {
    let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Write failures are ignored (eprintln! would panic).
    let _ = writeln!(std::io::stderr(), "{seq:6},{},{msg}", stamp(secs));
}

fn stamp(secs: u64) -> String {
    // civil_from_days (Howard Hinnant), only for dates after 1970.
    let z = secs / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    format!("{year:04}/{month:02}/{day:02} {h:02}:{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn civil_date() {
        assert_eq!(super::stamp(0), "1970/01/01 00:00:00");
        assert_eq!(super::stamp(951_827_696), "2000/02/29 12:34:56");
        assert_eq!(super::stamp(1_798_761_599), "2026/12/31 23:59:59");
    }
}
