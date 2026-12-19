use std::time::Duration;

/// Titik waktu monotonic dalam nanos, dibungkus agar tidak tertukar dengan
/// besaran lain yang kebetulan bertipe sama.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nanos(u128);

impl Nanos {
    pub const ZERO: Nanos = Nanos(0);

    pub fn from_nanos(nanos: u128) -> Self {
        Nanos(nanos)
    }

    pub fn from_secs(secs: u64) -> Self {
        Nanos(u128::from(secs) * 1_000_000_000)
    }

    pub fn plus_nanos(self, nanos: u128) -> Self {
        Nanos(self.0 + nanos)
    }

    fn saturating_sub(self, other: Nanos) -> Nanos {
        Nanos(self.0.saturating_sub(other.0))
    }

    fn saturating_add(self, other: Nanos) -> Nanos {
        Nanos(self.0.saturating_add(other.0))
    }

    fn as_duration(self) -> Duration {
        // Saturasi di u64::MAX (~584 tahun) tidak mungkin tercapai lewat UI;
        // tetap dijaga agar tidak panic.
        Duration::from_nanos(u64::try_from(self.0).unwrap_or(u64::MAX))
    }
}

/// Keadaan **Stopwatch**.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Running,
    Paused,
}

/// Aksi yang dapat diterapkan ke **Stopwatch**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    Pause,
    Reset,
    Split,
}

/// **Stopwatch** dengan sumber waktu yang di-inject.
///
/// Waktu tidak pernah dibaca dari dalam struct: setiap aksi menerima `now`,
/// sehingga logika deterministik dan dapat diuji tanpa menunggu waktu nyata.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stopwatch {
    phase: Phase,
    /// Nanos yang sudah dibekukan dari interval sebelumnya.
    accumulated: Nanos,
    /// Titik mulai interval berjalan; `None` kecuali saat `Running`.
    running_since: Option<Nanos>,
    /// Waktu kumulatif tiap **Split**, urut kronologis.
    splits: Vec<Duration>,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// **Elapsed Time** pada `now`, dibulatkan ke bawah ke nanos.
    pub fn elapsed(&self, now: Nanos) -> Duration {
        let running = self
            .running_since
            .map_or(Nanos::ZERO, |s| now.saturating_sub(s));
        self.accumulated.saturating_add(running).as_duration()
    }

    pub fn splits(&self) -> &[Duration] {
        &self.splits
    }

    /// Terapkan `action` pada `now`. Mengembalikan `true` bila state berubah.
    pub fn apply(&mut self, action: Action, now: Nanos) -> bool {
        match (action, self.phase) {
            (Action::Start, Phase::Idle | Phase::Paused) => {
                self.running_since = Some(now);
                self.phase = Phase::Running;
                true
            }
            (Action::Pause, Phase::Running) => {
                if let Some(started) = self.running_since.take() {
                    self.accumulated = self.accumulated.saturating_add(now.saturating_sub(started));
                }
                self.phase = Phase::Paused;
                true
            }
            (Action::Split, Phase::Running) => {
                self.splits.push(self.elapsed(now));
                true
            }
            (Action::Reset, _) => {
                *self = Self::new();
                true
            }
            _ => false,
        }
    }
}

/// Format `HH:MM:SS.cc` — truncate ke bawah, jam melebar bila lebih dari 99.
pub fn format_elapsed(elapsed: Duration) -> String {
    let total_centis = elapsed.as_nanos() / 10_000_000;
    let centis = total_centis % 100;
    let total_secs = total_centis / 100;
    let secs = total_secs % 60;
    let total_mins = total_secs / 60;
    let mins = total_mins % 60;
    let hours = total_mins / 60;
    format!("{hours:02}:{mins:02}:{secs:02}.{centis:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stopwatch_is_idle_with_zero_elapsed() {
        let sw = Stopwatch::new();
        assert_eq!(sw.phase(), Phase::Idle);
        assert_eq!(sw.elapsed(Nanos::from_secs(5)), Duration::ZERO);
    }

    #[test]
    fn start_from_idle_enters_running_and_accumulates() {
        let mut sw = Stopwatch::new();
        assert!(sw.apply(Action::Start, Nanos::from_secs(1)));
        assert_eq!(sw.phase(), Phase::Running);
        assert_eq!(sw.elapsed(Nanos::from_secs(4)), Duration::from_secs(3));
    }

    #[test]
    fn start_while_running_is_ignored() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        assert!(!sw.apply(Action::Start, Nanos::from_secs(3)));
        assert_eq!(sw.elapsed(Nanos::from_secs(4)), Duration::from_secs(3));
    }

    #[test]
    fn pause_freezes_elapsed() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        assert!(sw.apply(Action::Pause, Nanos::from_secs(4)));
        assert_eq!(sw.phase(), Phase::Paused);
        assert_eq!(sw.elapsed(Nanos::from_secs(100)), Duration::from_secs(3));
    }

    #[test]
    fn start_from_paused_resumes_without_losing_time() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Pause, Nanos::from_secs(4));
        assert!(sw.apply(Action::Start, Nanos::from_secs(10)));
        assert_eq!(sw.elapsed(Nanos::from_secs(12)), Duration::from_secs(5));
    }

    #[test]
    fn pause_while_idle_or_paused_is_ignored() {
        let mut sw = Stopwatch::new();
        assert!(!sw.apply(Action::Pause, Nanos::from_secs(1)));
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Pause, Nanos::from_secs(2));
        assert!(!sw.apply(Action::Pause, Nanos::from_secs(3)));
        assert_eq!(sw.phase(), Phase::Paused);
    }

    #[test]
    fn reset_from_running_returns_to_idle_and_zero() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        assert!(sw.apply(Action::Reset, Nanos::from_secs(9)));
        assert_eq!(sw.phase(), Phase::Idle);
        assert_eq!(sw.elapsed(Nanos::from_secs(100)), Duration::ZERO);
    }

    #[test]
    fn reset_from_paused_returns_to_idle_and_zero() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Pause, Nanos::from_secs(4));
        sw.apply(Action::Reset, Nanos::from_secs(9));
        assert_eq!(sw.phase(), Phase::Idle);
        assert_eq!(sw.elapsed(Nanos::from_secs(100)), Duration::ZERO);
    }

    #[test]
    fn reset_from_idle_stays_idle() {
        let mut sw = Stopwatch::new();
        assert!(sw.apply(Action::Reset, Nanos::from_secs(9)));
        assert_eq!(sw.phase(), Phase::Idle);
        assert_eq!(sw.elapsed(Nanos::from_secs(100)), Duration::ZERO);
    }

    #[test]
    fn split_while_running_records_cumulative_elapsed() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));

        assert!(sw.apply(Action::Split, Nanos::from_secs(4)));
        assert_eq!(sw.phase(), Phase::Running);
        assert_eq!(sw.splits(), &[Duration::from_secs(3)]);
    }

    #[test]
    fn split_while_idle_or_paused_is_ignored() {
        let mut sw = Stopwatch::new();
        assert!(!sw.apply(Action::Split, Nanos::from_secs(1)));
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Pause, Nanos::from_secs(2));

        assert!(!sw.apply(Action::Split, Nanos::from_secs(3)));
        assert!(sw.splits().is_empty());
    }

    #[test]
    fn splits_stay_chronological_and_cumulative() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Split, Nanos::from_secs(3));
        sw.apply(Action::Pause, Nanos::from_secs(4));
        sw.apply(Action::Start, Nanos::from_secs(10));
        sw.apply(Action::Split, Nanos::from_secs(12));

        assert_eq!(
            sw.splits(),
            &[Duration::from_secs(2), Duration::from_secs(5)]
        );
    }

    #[test]
    fn reset_clears_splits_and_stops_timer() {
        let mut sw = Stopwatch::new();
        sw.apply(Action::Start, Nanos::from_secs(1));
        sw.apply(Action::Split, Nanos::from_secs(3));

        assert!(sw.apply(Action::Reset, Nanos::from_secs(4)));
        assert_eq!(sw.phase(), Phase::Idle);
        assert!(sw.splits().is_empty());
        assert_eq!(sw.elapsed(Nanos::from_secs(5)), Duration::ZERO);
    }

    #[test]
    fn format_truncates_to_centiseconds() {
        assert_eq!(format_elapsed(Duration::from_nanos(0)), "00:00:00.00");
        assert_eq!(
            format_elapsed(Duration::from_nanos(1_999_999_999)),
            "00:00:01.99"
        );
        assert_eq!(
            format_elapsed(Duration::from_nanos(61_500_000_000)),
            "00:01:01.50"
        );
    }

    #[test]
    fn format_widens_hours_beyond_two_digits() {
        assert_eq!(format_elapsed(Duration::from_secs(360_000)), "100:00:00.00");
    }
}
