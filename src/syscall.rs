//! Linux x86_64 syscall numbers.
//!
//! Only the calls required by the target compatibility levels are listed
//! explicitly; the kernel returns `-ENOSYS` for everything else.

pub const MAX_NR: u64 = 466;

pub mod nr {
    pub const READ: u64 = 0;
    pub const WRITE: u64 = 1;
    pub const OPEN: u64 = 2;
    pub const CLOSE: u64 = 3;
    pub const STAT: u64 = 4;
    pub const FSTAT: u64 = 5;
    pub const LSTAT: u64 = 6;
    pub const POLL: u64 = 7;
    pub const LSEEK: u64 = 8;
    pub const MMAP: u64 = 9;
    pub const MPROTECT: u64 = 10;
    pub const MUNMAP: u64 = 11;
    pub const BRK: u64 = 12;
    pub const RT_SIGACTION: u64 = 13;
    pub const RT_SIGPROCMASK: u64 = 14;
    pub const RT_SIGRETURN: u64 = 15;
    pub const IOCTL: u64 = 16;
    pub const PREAD64: u64 = 17;
    pub const PWRITE64: u64 = 18;
    pub const READV: u64 = 19;
    pub const WRITEV: u64 = 20;
    pub const ACCESS: u64 = 21;
    pub const PIPE: u64 = 22;
    pub const SELECT: u64 = 23;
    pub const SCHED_YIELD: u64 = 24;
    pub const MREMAP: u64 = 25;
    pub const MSYNC: u64 = 26;
    pub const MINCORE: u64 = 27;
    pub const MADVISE: u64 = 28;
    pub const SHMGET: u64 = 29;
    pub const SHMAT: u64 = 30;
    pub const SHMCTL: u64 = 31;
    pub const DUP: u64 = 32;
    pub const DUP2: u64 = 33;
    pub const PAUSE: u64 = 34;
    pub const NANOSLEEP: u64 = 35;
    pub const GETITIMER: u64 = 36;
    pub const ALARM: u64 = 37;
    pub const SETITIMER: u64 = 38;
    pub const SCHED_SETPARAM: u64 = 142;
    pub const SCHED_GETPARAM: u64 = 143;
    pub const SCHED_SETSCHEDULER: u64 = 144;
    pub const SCHED_GETSCHEDULER: u64 = 145;
    pub const SCHED_GET_PRIORITY_MAX: u64 = 146;
    pub const SCHED_GET_PRIORITY_MIN: u64 = 147;
    pub const SETTIMEOFDAY: u64 = 164;
    pub const KCMP: u64 = 312;
    pub const GETPID: u64 = 39;
    pub const SENDFILE: u64 = 40;
    pub const SOCKET: u64 = 41;
    pub const CONNECT: u64 = 42;
    pub const ACCEPT: u64 = 43;
    pub const SENDTO: u64 = 44;
    pub const RECVFROM: u64 = 45;
    pub const SENDMSG: u64 = 46;
    pub const RECVMSG: u64 = 47;
    pub const SHUTDOWN: u64 = 48;
    pub const BIND: u64 = 49;
    pub const LISTEN: u64 = 50;
    pub const GETSOCKNAME: u64 = 51;
    pub const GETPEERNAME: u64 = 52;
    pub const SOCKETPAIR: u64 = 53;
    pub const SETSOCKOPT: u64 = 54;
    pub const GETSOCKOPT: u64 = 55;
    pub const CLONE: u64 = 56;
    pub const FORK: u64 = 57;
    pub const VFORK: u64 = 58;
    pub const EXECVE: u64 = 59;
    pub const EXIT: u64 = 60;
    pub const WAIT4: u64 = 61;
    pub const KILL: u64 = 62;
    pub const UNAME: u64 = 63;
    pub const SEMGET: u64 = 64;
    pub const SEMOP: u64 = 65;
    pub const SEMCTL: u64 = 66;
    pub const SHMDT: u64 = 67;
    pub const MSGGET: u64 = 68;
    pub const MSGSND: u64 = 69;
    pub const MSGRCV: u64 = 70;
    pub const MSGCTL: u64 = 71;
    pub const FCNTL: u64 = 72;
    pub const FLOCK: u64 = 73;
    pub const FSYNC: u64 = 74;
    pub const FDATASYNC: u64 = 75;
    pub const TRUNCATE: u64 = 76;
    pub const FTRUNCATE: u64 = 77;
    pub const GETDENTS: u64 = 78;
    pub const GETCWD: u64 = 79;
    pub const CHDIR: u64 = 80;
    pub const FCHDIR: u64 = 81;
    pub const RENAME: u64 = 82;
    pub const MKDIR: u64 = 83;
    pub const RMDIR: u64 = 84;
    pub const CREAT: u64 = 85;
    pub const LINK: u64 = 86;
    pub const UNLINK: u64 = 87;
    pub const SYMLINK: u64 = 88;
    pub const READLINK: u64 = 89;
    pub const CHMOD: u64 = 90;
    pub const FCHMOD: u64 = 91;
    pub const CHOWN: u64 = 92;
    pub const FCHOWN: u64 = 93;
    pub const LCHOWN: u64 = 94;
    pub const UMASK: u64 = 95;
    pub const GETTIMEOFDAY: u64 = 96;
    pub const GETRLIMIT: u64 = 97;
    pub const GETRUSAGE: u64 = 98;
    pub const SYSINFO: u64 = 99;
    pub const TIMES: u64 = 100;
    pub const PTRACE: u64 = 101;
    pub const GETUID: u64 = 102;
    pub const SYSLOG: u64 = 103;
    pub const GETGID: u64 = 104;
    pub const SETUID: u64 = 105;
    pub const SETGID: u64 = 106;
    pub const GETEUID: u64 = 107;
    pub const GETEGID: u64 = 108;
    pub const SETPGID: u64 = 109;
    pub const GETPPID: u64 = 110;
    pub const GETPGRP: u64 = 111;
    pub const SETSID: u64 = 112;
    pub const SETREUID: u64 = 113;
    pub const SETREGID: u64 = 114;
    pub const GETGROUPS: u64 = 115;
    pub const SETGROUPS: u64 = 116;
    pub const SETRESUID: u64 = 117;
    pub const GETRESUID: u64 = 118;
    pub const SETRESGID: u64 = 119;
    pub const GETRESGID: u64 = 120;
    pub const GETPGID: u64 = 121;
    pub const SETFSUID: u64 = 122;
    pub const SETFSGID: u64 = 123;
    pub const GETSID: u64 = 124;
    pub const CAPGET: u64 = 125;
    pub const CAPSET: u64 = 126;
    pub const RT_SIGPENDING: u64 = 127;
    pub const RT_SIGTIMEDWAIT: u64 = 128;
    pub const RT_SIGQUEUEINFO: u64 = 129;
    pub const RT_SIGSUSPEND: u64 = 130;
    pub const RT_TGSIGQUEUEINFO: u64 = 297;
    pub const SIGALTSTACK: u64 = 131;
    pub const UTIME: u64 = 132;
    pub const MKNOD: u64 = 133;
    pub const STATFS: u64 = 137;
    pub const FSTATFS: u64 = 138;
    pub const PIVOT_ROOT: u64 = 155;
    pub const PRCTL: u64 = 157;
    pub const ARCH_PRCTL: u64 = 158;
    pub const SETRLIMIT: u64 = 160;
    pub const CHROOT: u64 = 161;
    pub const SYNC: u64 = 162;
    pub const MOUNT: u64 = 165;
    pub const UMOUNT2: u64 = 166;
    pub const REBOOT: u64 = 169;
    pub const SETHOSTNAME: u64 = 170;
    pub const SETDOMAINNAME: u64 = 171;
    pub const IOPERM: u64 = 173;
    pub const GETTID: u64 = 186;
    pub const SETXATTR: u64 = 188;
    pub const LSETXATTR: u64 = 189;
    pub const FSETXATTR: u64 = 190;
    pub const GETXATTR: u64 = 191;
    pub const LGETXATTR: u64 = 192;
    pub const FGETXATTR: u64 = 193;
    pub const LISTXATTR: u64 = 194;
    pub const LLISTXATTR: u64 = 195;
    pub const FLISTXATTR: u64 = 196;
    pub const REMOVEXATTR: u64 = 197;
    pub const LREMOVEXATTR: u64 = 198;
    pub const FREMOVEXATTR: u64 = 199;
    pub const TKILL: u64 = 200;
    pub const TIME: u64 = 201;
    pub const FUTEX: u64 = 202;
    pub const SCHED_SETAFFINITY: u64 = 203;
    pub const SCHED_GETAFFINITY: u64 = 204;
    pub const EPOLL_CREATE: u64 = 213;
    pub const GETDENTS64: u64 = 217;
    pub const SET_TID_ADDRESS: u64 = 218;
    pub const RESTART_SYSCALL: u64 = 219;
    pub const SEMTIMEDOP: u64 = 220;
    pub const FADVISE64: u64 = 221;
    pub const TIMER_CREATE: u64 = 222;
    pub const TIMER_SETTIME: u64 = 223;
    pub const TIMER_GETTIME: u64 = 224;
    pub const TIMER_GETOVERRUN: u64 = 225;
    pub const TIMER_DELETE: u64 = 226;
    pub const CLOCK_SETTIME: u64 = 227;
    pub const CLOCK_GETTIME: u64 = 228;
    pub const CLOCK_GETRES: u64 = 229;
    pub const CLOCK_NANOSLEEP: u64 = 230;
    pub const EXIT_GROUP: u64 = 231;
    pub const EPOLL_WAIT: u64 = 232;
    pub const EPOLL_CTL: u64 = 233;
    pub const TGKILL: u64 = 234;
    pub const UTIMES: u64 = 235;
    pub const GET_MEMPOLICY: u64 = 239;
    pub const WAITID: u64 = 247;
    pub const ADD_KEY: u64 = 248;
    pub const REQUEST_KEY: u64 = 249;
    pub const KEYCTL: u64 = 250;
    pub const IOPRIO_SET: u64 = 251;
    pub const IOPRIO_GET: u64 = 252;
    pub const INOTIFY_INIT: u64 = 253;
    pub const INOTIFY_ADD_WATCH: u64 = 254;
    pub const INOTIFY_RM_WATCH: u64 = 255;
    pub const OPENAT: u64 = 257;
    pub const MKDIRAT: u64 = 258;
    pub const MKNODAT: u64 = 259;
    pub const FCHOWNAT: u64 = 260;
    pub const FUTIMESAT: u64 = 261;
    pub const NEWFSTATAT: u64 = 262;
    pub const UNLINKAT: u64 = 263;
    pub const RENAMEAT: u64 = 264;
    pub const LINKAT: u64 = 265;
    pub const SYMLINKAT: u64 = 266;
    pub const READLINKAT: u64 = 267;
    pub const FCHMODAT: u64 = 268;
    pub const FACCESSAT: u64 = 269;
    pub const PSELECT6: u64 = 270;
    pub const PPOLL: u64 = 271;
    pub const UNSHARE: u64 = 272;
    pub const SET_ROBUST_LIST: u64 = 273;
    pub const GET_ROBUST_LIST: u64 = 274;
    pub const SPLICE: u64 = 275;
    pub const TEE: u64 = 276;
    pub const SYNC_FILE_RANGE: u64 = 277;
    pub const VMSLICE: u64 = 278;
    pub const UTIMENSAT: u64 = 280;
    pub const EPOLL_PWAIT: u64 = 281;
    pub const SIGNALFD: u64 = 282;
    pub const TIMERFD_CREATE: u64 = 283;
    pub const EVENTFD: u64 = 284;
    pub const FALLOCATE: u64 = 285;
    pub const TIMERFD_SETTIME: u64 = 286;
    pub const TIMERFD_GETTIME: u64 = 287;
    pub const ACCEPT4: u64 = 288;
    pub const SIGNALFD4: u64 = 289;
    pub const EVENTFD2: u64 = 290;
    pub const EPOLL_CREATE1: u64 = 291;
    pub const DUP3: u64 = 292;
    pub const PIPE2: u64 = 293;
    pub const INOTIFY_INIT1: u64 = 294;
    pub const PREADV: u64 = 295;
    pub const PWRITEV: u64 = 296;
    pub const RECVMMSG: u64 = 299;
    pub const NAME_TO_HANDLE_AT: u64 = 303;
    pub const OPEN_BY_HANDLE_AT: u64 = 304;
    pub const PRLIMIT64: u64 = 302;
    pub const SYNC_FS: u64 = 306;
    pub const SENDMMSG: u64 = 307;
    pub const SETNS: u64 = 308;
    pub const GETCPU: u64 = 309;
    pub const RENAMEAT2: u64 = 316;
    pub const SECCOMP: u64 = 317;
    pub const GETRANDOM: u64 = 318;
    pub const MEMFD_CREATE: u64 = 319;
    pub const BPF: u64 = 321;
    pub const EXECVEAT: u64 = 322;
    pub const COPY_FILE_RANGE: u64 = 326;
    pub const STATX: u64 = 332;
    pub const RSEQ: u64 = 334;
    pub const PIDFD_SEND_SIGNAL: u64 = 424;
    pub const OPEN_TREE: u64 = 428;
    pub const MOVE_MOUNT: u64 = 429;
    pub const FSOPEN: u64 = 430;
    pub const FSCONFIG: u64 = 431;
    pub const FSMOUNT: u64 = 432;
    pub const FSPICK: u64 = 433;
    pub const PIDFD_OPEN: u64 = 434;
    pub const CLONE3: u64 = 435;
    pub const CLOSE_RANGE: u64 = 436;
    pub const OPENAT2: u64 = 437;
    pub const PIDFD_GETFD: u64 = 438;
    pub const FACCESSAT2: u64 = 439;
    pub const PROCESS_MADVISE: u64 = 440;
    pub const EPOLL_PWAIT2: u64 = 441;
    pub const MOUNT_SETATTR: u64 = 442;
    pub const QUOTACTL_FD: u64 = 443;
    pub const LANDLOCK_CREATE_RULESET: u64 = 444;
    pub const LANDLOCK_ADD_RULE: u64 = 445;
    pub const LANDLOCK_RESTRICT_SELF: u64 = 446;
    pub const MEMFD_SECRET: u64 = 447;
    pub const FUTEX_WAITV: u64 = 449;
    pub const FCHMODAT2: u64 = 452;
    pub const MAP_SHADOW_STACK: u64 = 453;
    pub const FUTEX_WAKE: u64 = 454;
    pub const FUTEX_WAIT: u64 = 455;
    pub const FUTEX_REQUEUE: u64 = 456;
    pub const STATMOUNT: u64 = 457;
    pub const LISTMOUNT: u64 = 458;
    pub const MSEAL: u64 = 462;
    pub const SETXATTRAT: u64 = 463;
    pub const GETXATTRAT: u64 = 464;
    pub const LISTXATTRAT: u64 = 465;
    pub const REMOVEXATTRAT: u64 = 466;
}

/// `inotify` event masks and control flags (Linux x86_64).
///
/// `IN_NONBLOCK`/`IN_CLOEXEC` reuse the equivalent `O_*` bits from
/// [`crate::flags::OpenFlags`]; only the event and control values live here.
pub mod inotify {
    pub const ACCESS: u32 = 0x0000_0001;
    pub const MODIFY: u32 = 0x0000_0002;
    pub const ATTRIB: u32 = 0x0000_0004;
    pub const CLOSE_WRITE: u32 = 0x0000_0008;
    pub const CLOSE_NOWRITE: u32 = 0x0000_0010;
    pub const OPEN: u32 = 0x0000_0020;
    pub const MOVED_FROM: u32 = 0x0000_0040;
    pub const MOVED_TO: u32 = 0x0000_0080;
    pub const CREATE: u32 = 0x0000_0100;
    pub const DELETE: u32 = 0x0000_0200;
    pub const DELETE_SELF: u32 = 0x0000_0400;
    pub const MOVE_SELF: u32 = 0x0000_0800;
    pub const UNMOUNT: u32 = 0x0000_2000;
    pub const Q_OVERFLOW: u32 = 0x0000_4000;
    pub const IGNORED: u32 = 0x0000_8000;
    pub const ONLYDIR: u32 = 0x0100_0000;
    pub const DONT_FOLLOW: u32 = 0x0200_0000;
    pub const EXCL_UNLINK: u32 = 0x0400_0000;
    pub const MASK_CREATE: u32 = 0x1000_0000;
    pub const MASK_ADD: u32 = 0x2000_0000;
    pub const ISDIR: u32 = 0x4000_0000;
    pub const ONESHOT: u32 = 0x8000_0000;
    pub const ALL_EVENTS: u32 = 0x0000_0fff;
}

/// `ioprio_set(2)`/`ioprio_get(2)` selectors and priority encoding.
///
/// The 16-bit priority word packs a 3-bit class above a 13-bit data field.
/// `NONE` and `IDLE` carry no levels; `RT` and `BE` use levels `0..=7`.
pub mod ioprio {
    pub const WHO_PROCESS: u32 = 1;
    pub const WHO_PGRP: u32 = 2;
    pub const WHO_USER: u32 = 3;

    pub const CLASS_NONE: u32 = 0;
    pub const CLASS_RT: u32 = 1;
    pub const CLASS_BE: u32 = 2;
    pub const CLASS_IDLE: u32 = 3;

    pub const CLASS_SHIFT: u32 = 13;
    pub const CLASS_MASK: u32 = 0x7;
    pub const DATA_MASK: u32 = (1 << CLASS_SHIFT) - 1;
    pub const NR_LEVELS: u32 = 8;

    /// Build a priority word from a class and its data/level field.
    pub const fn prio_value(class: u32, data: u32) -> u32 {
        (class << CLASS_SHIFT) | (data & DATA_MASK)
    }

    /// Extract the priority class from `prio`.
    pub const fn prio_class(prio: u32) -> u32 {
        (prio >> CLASS_SHIFT) & CLASS_MASK
    }

    /// Extract the data/level field from `prio`.
    pub const fn prio_data(prio: u32) -> u32 {
        prio & DATA_MASK
    }
}

/// `waitid(2)` selectors, options and `siginfo_t.si_code` values.
pub mod waitid {
    pub const P_ALL: i32 = 0;
    pub const P_PID: i32 = 1;
    pub const P_PGID: i32 = 2;
    pub const P_PIDFD: i32 = 3;

    pub const WNOHANG: i32 = 1;
    pub const WUNTRACED: i32 = 2;
    pub const WSTOPPED: i32 = 2;
    pub const WEXITED: i32 = 4;
    pub const WCONTINUED: i32 = 8;
    pub const WNOWAIT: i32 = 0x0100_0000;

    pub const CLD_EXITED: i32 = 1;
    pub const CLD_KILLED: i32 = 2;
    pub const CLD_DUMPED: i32 = 3;
    pub const CLD_STOPPED: i32 = 5;
    pub const CLD_CONTINUED: i32 = 6;
}

#[cfg(test)]
mod tests {
    use super::nr;

    #[test]
    fn common_syscall_numbers() {
        assert_eq!(nr::READ, 0);
        assert_eq!(nr::WRITE, 1);
        assert_eq!(nr::OPENAT, 257);
        assert_eq!(nr::CLONE, 56);
        assert_eq!(nr::EXECVE, 59);
        assert_eq!(nr::GETDENTS64, 217);
        assert_eq!(nr::CLOCK_GETTIME, 228);
        assert_eq!(nr::STATFS, 137);
        assert_eq!(nr::FSTATFS, 138);
        assert_eq!(nr::SIGNALFD4, 289);
        assert_eq!(nr::TIMERFD_CREATE, 283);
        assert_eq!(nr::TIMERFD_SETTIME, 286);
        assert_eq!(nr::TIMERFD_GETTIME, 287);
        assert_eq!(nr::STATX, 332);
        assert_eq!(nr::OPEN_TREE, 428);
        assert_eq!(nr::MOVE_MOUNT, 429);
        assert_eq!(nr::FSOPEN, 430);
        assert_eq!(nr::FSCONFIG, 431);
        assert_eq!(nr::FSMOUNT, 432);
        assert_eq!(nr::FSPICK, 433);
        assert_eq!(nr::CLONE3, 435);
        assert_eq!(nr::MOUNT_SETATTR, 442);
        assert_eq!(nr::QUOTACTL_FD, 443);
        assert_eq!(nr::IOPRIO_SET, 251);
        assert_eq!(nr::IOPRIO_GET, 252);
        assert_eq!(nr::RT_SIGTIMEDWAIT, 128);
        assert_eq!(nr::SIGALTSTACK, 131);
        assert_eq!(nr::SCHED_SETPARAM, 142);
        assert_eq!(nr::SCHED_GETPARAM, 143);
        assert_eq!(nr::SCHED_SETSCHEDULER, 144);
        assert_eq!(nr::SCHED_GETSCHEDULER, 145);
        assert_eq!(nr::SCHED_GET_PRIORITY_MAX, 146);
        assert_eq!(nr::SCHED_GET_PRIORITY_MIN, 147);
        assert_eq!(nr::SETTIMEOFDAY, 164);
        assert_eq!(nr::SETHOSTNAME, 170);
        assert_eq!(nr::SETDOMAINNAME, 171);
        assert_eq!(nr::IOPERM, 173);
        assert_eq!(nr::FADVISE64, 221);
        assert_eq!(nr::TIMER_CREATE, 222);
        assert_eq!(nr::TIMER_SETTIME, 223);
        assert_eq!(nr::TIMER_GETTIME, 224);
        assert_eq!(nr::TIMER_GETOVERRUN, 225);
        assert_eq!(nr::TIMER_DELETE, 226);
        assert_eq!(nr::GET_MEMPOLICY, 239);
        assert_eq!(nr::ADD_KEY, 248);
        assert_eq!(nr::NAME_TO_HANDLE_AT, 303);
        assert_eq!(nr::OPEN_BY_HANDLE_AT, 304);
        assert_eq!(nr::KCMP, 312);
        assert_eq!(nr::BPF, 321);
        assert_eq!(nr::COPY_FILE_RANGE, 326);
        assert_eq!(nr::RSEQ, 334);
        assert_eq!(nr::OPENAT2, 437);
        assert_eq!(nr::SETXATTRAT, 463);
        assert_eq!(nr::GETXATTRAT, 464);
        assert_eq!(nr::LISTXATTRAT, 465);
        assert_eq!(nr::REMOVEXATTRAT, 466);
        assert_eq!(super::MAX_NR, 466);
    }

    #[test]
    fn ioprio_encoding_matches_linux() {
        use super::ioprio;
        assert_eq!(ioprio::WHO_PROCESS, 1);
        assert_eq!(ioprio::WHO_PGRP, 2);
        assert_eq!(ioprio::WHO_USER, 3);
        assert_eq!(ioprio::CLASS_NONE, 0);
        assert_eq!(ioprio::CLASS_RT, 1);
        assert_eq!(ioprio::CLASS_BE, 2);
        assert_eq!(ioprio::CLASS_IDLE, 3);
        assert_eq!(ioprio::prio_value(ioprio::CLASS_BE, 4), 0x4004);
        assert_eq!(ioprio::prio_value(ioprio::CLASS_IDLE, 0), 0x6000);
        assert_eq!(ioprio::prio_class(0x4004), ioprio::CLASS_BE);
        assert_eq!(ioprio::prio_data(0x4004), 4);
        assert_eq!(ioprio::DATA_MASK, 0x1fff);
    }
}
