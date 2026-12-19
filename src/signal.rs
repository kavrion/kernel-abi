//! Signal numbers and related constants (x86_64 Linux).

pub type Signal = i32;

pub const SIGHUP: Signal = 1;
pub const SIGINT: Signal = 2;
pub const SIGQUIT: Signal = 3;
pub const SIGILL: Signal = 4;
pub const SIGTRAP: Signal = 5;
pub const SIGABRT: Signal = 6;
pub const SIGBUS: Signal = 7;
pub const SIGFPE: Signal = 8;
pub const SIGKILL: Signal = 9;
pub const SIGUSR1: Signal = 10;
pub const SIGSEGV: Signal = 11;
pub const SIGUSR2: Signal = 12;
pub const SIGPIPE: Signal = 13;
pub const SIGALRM: Signal = 14;
pub const SIGTERM: Signal = 15;
pub const SIGSTKFLT: Signal = 16;
pub const SIGCHLD: Signal = 17;
pub const SIGCONT: Signal = 18;
pub const SIGSTOP: Signal = 19;
pub const SIGTSTP: Signal = 20;
pub const SIGTTIN: Signal = 21;
pub const SIGTTOU: Signal = 22;
pub const SIGURG: Signal = 23;
pub const SIGXCPU: Signal = 24;
pub const SIGXFSZ: Signal = 25;
pub const SIGVTALRM: Signal = 26;
pub const SIGPROF: Signal = 27;
pub const SIGWINCH: Signal = 28;
pub const SIGIO: Signal = 29;
pub const SIGPWR: Signal = 30;
pub const SIGSYS: Signal = 31;
pub const SIGRTMIN: Signal = 34;
pub const SIGRTMAX: Signal = 64;

/// `sigaction` flags.
pub mod action {
    pub const SA_NOCLDSTOP: u32 = 0x0000_0001;
    pub const SA_NOCLDWAIT: u32 = 0x0000_0002;
    pub const SA_SIGINFO: u32 = 0x0000_0004;
    pub const SA_ONSTACK: u32 = 0x0800_0000;
    pub const SA_RESTART: u32 = 0x1000_0000;
    pub const SA_NODEFER: u32 = 0x4000_0000;
    pub const SA_RESETHAND: u32 = 0x8000_0000;
    pub const SA_RESTORER: u32 = 0x0400_0000;
}

/// How `kill`/`tgkill` target signals.
pub mod sig {
    pub const BLOCK: i32 = 0;
    pub const UNBLOCK: i32 = 1;
    pub const SETMASK: i32 = 2;
}

/// `signalfd4` creation flags (they share the `open(2)` numeric values).
pub mod sfd {
    /// Install the descriptor close-on-exec.
    pub const CLOEXEC: u32 = 0o2000000;
    /// Return `EAGAIN` instead of blocking on an empty queue.
    pub const NONBLOCK: u32 = 0o4000;
}

/// `sigevent.sigev_notify` selectors (x86_64 Linux).
pub mod sigev {
    /// Deliver `sigev_signo` with an `SI_TIMER` `siginfo`.
    pub const SIGNAL: i32 = 0;
    /// No notification; the timer only records state and overruns.
    pub const NONE: i32 = 1;
    /// Userspace (glibc) thread notification; the kernel rejects it.
    pub const THREAD: i32 = 2;
    /// Deliver to the thread named by `sigev_notify_thread_id`.
    pub const THREAD_ID: i32 = 4;
}

/// `ssi_code` value of a userspace-generated signal.
pub const SI_USER: i32 = 0;
/// `si_code` value for `sigqueue`/`rt_sigqueueinfo`.
pub const SI_QUEUE: i32 = -1;
/// `si_code` value for a POSIX timer expiration.
pub const SI_TIMER: i32 = -2;
/// `si_code` value reserved for `tgkill`; userspace may not forge it.
pub const SI_TKILL: i32 = -6;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_signals() {
        assert_eq!(SIGKILL, 9);
        assert_eq!(SIGSEGV, 11);
        assert_eq!(SIGCHLD, 17);
        assert_eq!(SIGSTOP, 19);
    }

    #[test]
    fn signalfd_flags_match_open_flags() {
        assert_eq!(sfd::CLOEXEC, 0o2000000);
        assert_eq!(sfd::NONBLOCK, 0o4000);
        assert_eq!(SI_USER, 0);
        assert_eq!(SI_TIMER, -2);
        assert_eq!(sigev::SIGNAL, 0);
        assert_eq!(sigev::NONE, 1);
        assert_eq!(sigev::THREAD, 2);
        assert_eq!(sigev::THREAD_ID, 4);
    }
}
