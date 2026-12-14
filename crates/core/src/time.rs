//! Zeitgrundlage des Fachkerns (ADR-012): `jiff` mit eingebetteter Zeitzonendatenbank.
//!
//! Zeitpunkte sind UTC-Zeitpunkte ([`Timestamp`]), Zeitzonen kommen aus der eingebetteten
//! Datenbank. Der Fachkern nutzt kein `chrono`; die Umrechnung zu `timestamptz` steht hier
//! ([`micros`], [`from_micros`]).

use std::fmt;
use std::sync::OnceLock;

pub use jiff::Timestamp;
pub use jiff::civil;
pub use jiff::tz::TimeZone;
use jiff::tz::TimeZoneDatabase;

fn bundled() -> &'static TimeZoneDatabase {
    static DATABASE: OnceLock<TimeZoneDatabase> = OnceLock::new();
    DATABASE.get_or_init(TimeZoneDatabase::bundled)
}

/// Version der eingebetteten Zeitzonendatenbank (IANA-Release, zum Beispiel `2026f`).
pub fn tzdb_version() -> &'static str {
    jiff_tzdb::VERSION
}

/// Ein Zeitzonenname, den die eingebettete Datenbank nicht kennt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTimeZone {
    name: String,
}

impl UnknownTimeZone {
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for UnknownTimeZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown time zone `{}`", self.name)
    }
}

impl std::error::Error for UnknownTimeZone {}

/// Ein Zeitpunkt außerhalb des darstellbaren Bereichs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeOutOfRange;

impl fmt::Display for TimeOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("time is outside the supported range")
    }
}

impl std::error::Error for TimeOutOfRange {}

/// Löst einen IANA-Namen (zum Beispiel `Europe/Berlin`) in eine Zeitzone auf, ausschließlich
/// über die eingebettete Datenbank.
pub fn zone(name: &str) -> Result<TimeZone, UnknownTimeZone> {
    // `jiff::tz::db()` fragte zuerst die Systemdatenbank des Images (ADR-012).
    bundled().get(name).map_err(|_| UnknownTimeZone {
        name: name.to_owned(),
    })
}

/// Ortszeit in einer Zeitzone als Zeitpunkt.
///
/// Bei Sommerzeit-Übergängen gilt „compatible“ (RFC 5545): Eine Ortszeit in der Lücke (Uhr
/// springt vor) wird zum Zeitpunkt nach der Lücke, eine mehrdeutige Ortszeit (Uhr springt
/// zurück) zum ersten Zeitpunkt. So verhalten sich Kalenderprogramme, und Termine behalten
/// ihre Ortszeit.
///
/// Fehler nur am Rand des darstellbaren Bereichs (Jahr ±9999).
pub fn resolve_local(local: civil::DateTime, zone: &TimeZone) -> Result<Timestamp, TimeOutOfRange> {
    zone.to_ambiguous_timestamp(local)
        .compatible()
        .map_err(|_| TimeOutOfRange)
}

/// Mikrosekunden seit der Epoche, die Form, in der Zeitpunkte an `timestamptz` gehen. SQL für
/// den Parameter `$n`, exakt über den ganzen Bereich:
///
/// ```sql
/// 'epoch'::timestamptz + $n / 1000000 * interval '1 second'
///                      + $n % 1000000 * interval '1 microsecond'
/// ```
///
/// Die kürzere Form `'epoch'::timestamptz + $n * interval '1 microsecond'` (Sitzungen) rechnet
/// in `double precision` und verliert ab 2^53 Mikrosekunden (rund Jahr 2255) Stellen; für Termine
/// reicht sie daher nicht. `to_timestamp(double)` ist schon heute ungenau.
pub fn micros(timestamp: Timestamp) -> i64 {
    timestamp.as_microsecond()
}

/// Gegenstück zu [`micros`].
pub fn from_micros(micros: i64) -> Result<Timestamp, TimeOutOfRange> {
    Timestamp::from_microsecond(micros).map_err(|_| TimeOutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn berlin() -> TimeZone {
        zone("Europe/Berlin").expect("Europe/Berlin is in the bundled database")
    }

    fn utc(local: civil::DateTime, zone: &TimeZone) -> String {
        resolve_local(local, zone)
            .expect("in range")
            .strftime("%Y-%m-%dT%H:%MZ")
            .to_string()
    }

    #[test]
    fn winter_time_is_utc_plus_one() {
        assert_eq!(
            utc(civil::date(2027, 1, 15).at(12, 0, 0, 0), &berlin()),
            "2027-01-15T11:00Z"
        );
    }

    #[test]
    fn summer_time_is_utc_plus_two() {
        assert_eq!(
            utc(civil::date(2027, 7, 15).at(12, 0, 0, 0), &berlin()),
            "2027-07-15T10:00Z"
        );
    }

    #[test]
    fn local_time_in_the_gap_moves_after_the_gap() {
        // Am 2027-03-28 springt die Uhr von 02:00 auf 03:00.
        let timestamp =
            resolve_local(civil::date(2027, 3, 28).at(2, 30, 0, 0), &berlin()).expect("in range");
        assert_eq!(timestamp.to_string(), "2027-03-28T01:30:00Z");
        assert_eq!(
            berlin().to_datetime(timestamp),
            civil::date(2027, 3, 28).at(3, 30, 0, 0)
        );
    }

    #[test]
    fn ambiguous_local_time_takes_the_first_instant() {
        // Am 2027-10-31 springt die Uhr von 03:00 auf 02:00 zurück; 02:30 gibt es zweimal.
        assert_eq!(
            utc(civil::date(2027, 10, 31).at(2, 30, 0, 0), &berlin()),
            "2027-10-31T00:30Z"
        );
    }

    #[test]
    fn unknown_zone_name_is_an_error() {
        let error = zone("Mars/Olympus_Mons").expect_err("not an IANA name");
        assert_eq!(error.name(), "Mars/Olympus_Mons");
        assert_eq!(error.to_string(), "unknown time zone `Mars/Olympus_Mons`");
        assert!(zone("").is_err());
    }

    #[test]
    fn known_zone_name_resolves_through_the_bundled_database() {
        let zone = zone("Europe/Berlin").expect("known");
        assert_eq!(zone.iana_name(), Some("Europe/Berlin"));
        assert!(!TimeZoneDatabase::bundled().is_definitively_empty());
    }

    #[test]
    fn zone_data_is_the_embedded_data() {
        let (name, tzif) = jiff_tzdb::get("Europe/Berlin").expect("embedded");
        let embedded = TimeZone::tzif(name, tzif).expect("embedded data is valid TZif");
        let resolved = zone("Europe/Berlin").expect("known");
        for seconds in (0..2_000_000_000).step_by(86_400 * 7) {
            let timestamp = Timestamp::from_second(seconds).expect("in range");
            assert_eq!(
                resolved.to_offset(timestamp),
                embedded.to_offset(timestamp),
                "{timestamp}"
            );
        }
    }

    #[test]
    fn tzdb_version_is_the_embedded_release() {
        let version = tzdb_version();
        assert!(
            version.len() >= 5 && version.chars().take(4).all(|c| c.is_ascii_digit()),
            "unexpected tzdb version `{version}`"
        );
    }

    #[test]
    fn micros_round_trip_keeps_the_microsecond_part() {
        let timestamp = Timestamp::new(1_800_000_000, 123_456_000).expect("in range");
        assert_eq!(micros(timestamp), 1_800_000_000_123_456);
        assert_eq!(from_micros(micros(timestamp)), Ok(timestamp));
    }

    #[test]
    fn micros_before_the_epoch_round_trip() {
        let timestamp = Timestamp::new(-1, 999_999_000).expect("in range");
        assert_eq!(micros(timestamp), -1);
        assert_eq!(from_micros(-1), Ok(timestamp));
    }

    #[test]
    fn micros_out_of_range_is_an_error() {
        assert_eq!(from_micros(i64::MAX), Err(TimeOutOfRange));
    }
}
