//! Time ABI constants and helpers.

pub use crate::structs::{Timespec, Timeval};

pub const CLOCK_REALTIME: i32 = 0;
pub const CLOCK_MONOTONIC: i32 = 1;
pub const CLOCK_PROCESS_CPUTIME_ID: i32 = 2;
pub const CLOCK_THREAD_CPUTIME_ID: i32 = 3;
pub const CLOCK_MONOTONIC_RAW: i32 = 4;
pub const CLOCK_REALTIME_COARSE: i32 = 5;
pub const CLOCK_MONOTONIC_COARSE: i32 = 6;
pub const CLOCK_BOOTTIME: i32 = 7;

pub const NSEC_PER_SEC: i64 = 1_000_000_000;
pub const USEC_PER_SEC: i64 = 1_000_000;

/// `timerfd_create`/`timerfd_settime` flags.
pub mod tfd {
    /// Install the descriptor close-on-exec.
    pub const CLOEXEC: u32 = 0o2000000;
    /// Return `EAGAIN` instead of blocking before the next expiration.
    pub const NONBLOCK: u32 = 0o4000;
    /// `timerfd_settime`: `it_value` is an absolute clock value.
    pub const TIMER_ABSTIME: u32 = 1;
    /// `timerfd_settime`: cancel the timer when the realtime clock is set.
    pub const TIMER_CANCEL_ON_SET: u32 = 2;
}

impl Timespec {
    pub const ZERO: Self = Self {
        tv_sec: 0,
        tv_nsec: 0,
    };

    pub const fn new(tv_sec: i64, tv_nsec: i64) -> Self {
        Self { tv_sec, tv_nsec }
    }

    pub const fn from_nanos(nanos: i64) -> Self {
        Self {
            tv_sec: nanos.div_euclid(NSEC_PER_SEC),
            tv_nsec: nanos.rem_euclid(NSEC_PER_SEC),
        }
    }

    pub const fn as_nanos(self) -> i128 {
        (self.tv_sec as i128) * (NSEC_PER_SEC as i128) + (self.tv_nsec as i128)
    }
}

impl Timeval {
    pub const fn from_micros(micros: i64) -> Self {
        Self {
            tv_sec: micros.div_euclid(USEC_PER_SEC),
            tv_usec: micros.rem_euclid(USEC_PER_SEC),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timespec_from_nanos() {
        let t = Timespec::from_nanos(1_500_000_001);
        assert_eq!(t.tv_sec, 1);
        assert_eq!(t.tv_nsec, 500_000_001);
        assert_eq!(t.as_nanos(), 1_500_000_001);
    }
}
