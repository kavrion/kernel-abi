//! Linux quota ABI (`quotactl`/`quotactl_fd`, `struct dqblk`).
//!
//! The values mirror `include/uapi/linux/quota.h`. The kernel currently has
//! no filesystem with quota operations, so `quotactl_fd(2)` validates its
//! descriptor and quota type and answers `-ENOSYS`, as Linux does for a
//! superblock without `s_qcop` (for example tmpfs without quota enabled).

/// User quotas (`USRQUOTA`).
pub const USRQUOTA: u32 = 0;
/// Group quotas (`GRPQUOTA`).
pub const GRPQUOTA: u32 = 1;
/// Project quotas (`PRJQUOTA`).
pub const PRJQUOTA: u32 = 2;
/// Number of quota types (`MAXQUOTAS`).
pub const MAXQUOTAS: u32 = 3;

/// Mask of the quota type in the low bits of a quota command.
pub const SUBCMDMASK: u32 = 0x00ff;
/// Shift of the quota command in the high bits of a quota command word.
pub const SUBCMDSHIFT: u32 = 8;

/// `Q_SYNC`: sync disk copy of a filesystem's quotas.
pub const Q_SYNC: u32 = 0x800001;
/// `Q_QUOTAON`: turn quotas on.
pub const Q_QUOTAON: u32 = 0x800002;
/// `Q_QUOTAOFF`: turn quotas off.
pub const Q_QUOTAOFF: u32 = 0x800003;
/// `Q_GETFMT`: query the quota format.
pub const Q_GETFMT: u32 = 0x800004;
/// `Q_GETINFO`: query quota information.
pub const Q_GETINFO: u32 = 0x800005;
/// `Q_SETINFO`: set quota information.
pub const Q_SETINFO: u32 = 0x800006;
/// `Q_GETQUOTA`: query one quota record.
pub const Q_GETQUOTA: u32 = 0x800007;
/// `Q_SETQUOTA`: replace one quota record.
pub const Q_SETQUOTA: u32 = 0x800008;
/// `Q_GETNEXTQUOTA`: query the next quota record at or above an ID.
pub const Q_GETNEXTQUOTA: u32 = 0x800009;

/// `QIF_DQBLKSIZE`: block size used by quota limits (1 KiB).
pub const QIF_DQBLKSIZE_BITS: u32 = 10;
/// `QIF_DQBLKSIZE` as a byte count.
pub const QIF_DQBLKSIZE: u64 = 1 << QIF_DQBLKSIZE_BITS;

/// `dqb_valid` bit: byte limits are valid (`QIF_BLIMITS`).
pub const QIF_BLIMITS: u32 = 0x1;

/// Encode a quota command and type as the Linux command word.
pub const fn qcmd(cmd: u32, quota_type: u32) -> u32 {
    (cmd << SUBCMDSHIFT) | (quota_type & SUBCMDMASK)
}

/// Linux x86_64 `struct dqblk` (`struct if_dqblk`), 72 bytes with tail padding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dqblk {
    /// Absolute limit on allocated quota blocks.
    pub dqb_bhardlimit: u64,
    /// Preferred limit on allocated quota blocks.
    pub dqb_bsoftlimit: u64,
    /// Current quota block usage.
    pub dqb_curspace: u64,
    /// Maximum allocated inodes.
    pub dqb_ihardlimit: u64,
    /// Preferred allocated inodes.
    pub dqb_isoftlimit: u64,
    /// Current allocated inodes.
    pub dqb_curinodes: u64,
    /// Time limit for excessive disk use.
    pub dqb_btime: u64,
    /// Time limit for excessive inode use.
    pub dqb_itime: u64,
    /// Bitmask of `QIF_*` fields that are valid.
    pub dqb_valid: u32,
}

#[cfg(test)]
mod tests {
    use core::mem::{offset_of, size_of};

    use super::*;

    #[test]
    fn quota_commands_match_linux() {
        assert_eq!(USRQUOTA, 0);
        assert_eq!(GRPQUOTA, 1);
        assert_eq!(PRJQUOTA, 2);
        assert_eq!(MAXQUOTAS, 3);
        assert_eq!(qcmd(Q_GETQUOTA, USRQUOTA), 0x80000700);
        assert_eq!(qcmd(Q_SETQUOTA, USRQUOTA), 0x80000800);
        assert_eq!(qcmd(Q_GETQUOTA, PRJQUOTA), 0x80000702);
        assert_eq!(Q_SYNC, 0x800001);
        assert_eq!(Q_QUOTAON, 0x800002);
        assert_eq!(Q_QUOTAOFF, 0x800003);
        assert_eq!(Q_GETQUOTA, 0x800007);
        assert_eq!(Q_SETQUOTA, 0x800008);
    }

    #[test]
    fn dqblk_layout_matches_x86_64_linux() {
        assert_eq!(size_of::<Dqblk>(), 72);
        assert_eq!(offset_of!(Dqblk, dqb_bhardlimit), 0);
        assert_eq!(offset_of!(Dqblk, dqb_bsoftlimit), 8);
        assert_eq!(offset_of!(Dqblk, dqb_curspace), 16);
        assert_eq!(offset_of!(Dqblk, dqb_ihardlimit), 24);
        assert_eq!(offset_of!(Dqblk, dqb_isoftlimit), 32);
        assert_eq!(offset_of!(Dqblk, dqb_curinodes), 40);
        assert_eq!(offset_of!(Dqblk, dqb_btime), 48);
        assert_eq!(offset_of!(Dqblk, dqb_itime), 56);
        assert_eq!(offset_of!(Dqblk, dqb_valid), 64);
    }
}
