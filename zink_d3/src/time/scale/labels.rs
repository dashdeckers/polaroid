//! [`Time`]'s tick labels: d3's multi-scale tick format (`time.js:29–36`)
//! through the locale's ladder, in the scale's zone, and [`Ticks`] for the
//! time scale.

use jiff::Timestamp;
use jiff::civil::Weekday;

use crate::locale::Locale;
use crate::scale::Ticks;
use crate::ticks;
use crate::time::locale::Rung;
use crate::time::{self, Interval, Time};

/// The time scale's ticks: d3's `ticks(count)` with the interval they
/// were chosen with, positioned by `apply` and labeled one by one with
/// the time part of the locale.
///
/// A day in Berlin across the end of daylight saving time, ticked every 3
/// hours and labeled on the neutral locale's ISO ladder and on d3's.
///
/// ```
/// use zink_d3::jiff::Timestamp;
/// use zink_d3::jiff::tz::TimeZone;
/// use zink_d3::locale::Locale;
/// use zink_d3::scale::Ticks;
/// use zink_d3::time::{self, Interval};
///
/// let berlin = TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3")?;
/// let day: [Timestamp; 2] = ["2026-10-24T22:00:00Z".parse()?, "2026-10-25T23:00:00Z".parse()?];
/// let st = time::time(berlin).domain(day).range([0.0, 800.0]);
/// assert_eq!(st.tick_interval(8), Interval::Hour(3));
/// let set = st.tick_set(8);
/// assert_eq!(
///     st.labels(&set, &Locale::default()),
///     ["10-25", "03:00", "06:00", "09:00", "12:00", "15:00", "18:00", "21:00", "10-26"]
/// );
/// assert_eq!(
///     st.labels(&set, &Locale::EN_US),
///     ["Oct 25", "03 AM", "06 AM", "09 AM", "12 PM", "03 PM", "06 PM", "09 PM", "Mon 26"]
/// );
/// let x = st.position(&set.get_values()[1], 0.0).expect("a position");
/// assert!((x - 800.0 * 4.0 / 25.0).abs() < 1e-9);
/// # Ok::<(), zink_d3::jiff::Error>(())
/// ```
impl Ticks for Time {
    type Domain = Timestamp;
    type Step = Interval;

    /// `ticks(count)`, chosen with `tick_interval(count)`.
    fn tick_set(
        &self,
        count: usize,
    ) -> ticks::Set<Timestamp, Interval> {
        ticks::Set::new(self.ticks(count), self.tick_interval(count), count)
    }

    /// `apply(value)`; the offset is unused.
    fn position(
        &self,
        value: &Timestamp,
        _offset: f64,
    ) -> Option<f64> {
        Some(self.apply(*value))
    }

    /// [`tick_label`](Time::tick_label) of each tick, independently, under
    /// the time part of `locale`. The set's step is not consulted.
    fn labels(
        &self,
        ticks: &ticks::Set<Timestamp, Interval>,
        locale: &Locale,
    ) -> Vec<String> {
        ticks
            .get_values()
            .iter()
            .map(|&t| self.tick_label(t, locale.get_time()))
            .collect()
    }

    fn ends(&self) -> [f64; 2] {
        self.get_range()
    }
}

impl crate::sealed::Ticks for Time {}

impl Time {
    /// d3's multi-scale tick format through `locale`'s ladder, in the
    /// scale's zone: `t` labeled at the coarsest unit it is aligned to.
    ///
    /// Off the whole second, the rung follows `t`'s own fraction. It is
    /// nanoseconds when `t` has a non-zero part below the microsecond, else
    /// microseconds when it has one below the millisecond, else
    /// milliseconds. On the second but not the minute it is seconds, and
    /// likewise for minutes and hours. At a day's start it is days, or
    /// weeks on a Sunday. On a month's first day it is months, and on
    /// January 1 years. A boundary past jiff's range counts as aligned.
    ///
    /// ```
    /// use zink_d3::jiff::Timestamp;
    /// use zink_d3::jiff::tz::TimeZone;
    /// use zink_d3::time::{self, Locale};
    ///
    /// let la = TimeZone::posix("PST8PDT,M3.2.0,M11.1.0")?;
    /// let x = time::time(la);
    /// let at = |s: &str| s.parse::<Timestamp>();
    /// assert_eq!(x.tick_label(at("1990-01-01T08:00:00.012Z")?, &Locale::EN_US), ".012");
    /// assert_eq!(x.tick_label(at("1990-01-02T08:00:00Z")?, &Locale::EN_US), "Tue 02");
    /// assert_eq!(x.tick_label(at("1990-02-01T08:00:00Z")?, &Locale::EN_US), "February");
    /// assert_eq!(x.tick_label(at("1990-02-01T08:00:00Z")?, &Locale::NEUTRAL), "1990-02");
    /// assert_eq!(x.tick_label(at("1990-02-01T08:00:00.000001Z")?, &Locale::NEUTRAL), "00.000001");
    /// # Ok::<(), zink_d3::jiff::Error>(())
    /// ```
    #[must_use]
    pub fn tick_label(
        &self,
        t: Timestamp,
        locale: &time::Locale,
    ) -> String {
        locale
            .format(
                locale
                    .get_ladder()
                    .rung(self.rung(t)),
            )
            .format(t, &self.zone)
    }

    /// The rung `t` is labeled at (d3's `tickFormat` choice, with the
    /// sub-second rungs by `t`'s fraction).
    fn rung(
        &self,
        t: Timestamp,
    ) -> Rung {
        let off = |interval: Interval| {
            interval
                .floor(t, &self.zone)
                .is_some_and(|floor| floor < t)
        };
        let ns = t.as_nanosecond();
        if off(Interval::Second(1)) {
            if ns.rem_euclid(1_000) != 0 {
                Rung::Nanosecond
            } else if ns.rem_euclid(1_000_000) != 0 {
                Rung::Microsecond
            } else {
                Rung::Millisecond
            }
        } else if off(Interval::Minute(1)) {
            Rung::Second
        } else if off(Interval::Hour(1)) {
            Rung::Minute
        } else if off(Interval::Day(1)) {
            Rung::Hour
        } else if off(Interval::Month(1)) {
            if off(Interval::Week(Weekday::Sunday, 1)) {
                Rung::Day
            } else {
                Rung::Week
            }
        } else if off(Interval::Year(1)) {
            Rung::Month
        } else {
            Rung::Year
        }
    }
}
