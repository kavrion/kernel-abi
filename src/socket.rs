//! Socket control-message ABI structures.
//!
//! These `repr(C)` structures cross the syscall boundary in `recvmsg(2)` and
//! `sendmsg(2)` ancillary data (`SCM_CREDENTIALS`).

/// `struct ucred` carried by `SCM_CREDENTIALS` control messages.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ucred {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

/// `struct cmsghdr` (x86_64 Linux layout, 16 bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CmsgHdr {
    pub cmsg_len: usize,
    pub cmsg_level: i32,
    pub cmsg_type: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn credential_control_layouts() {
        assert_eq!(size_of::<Ucred>(), 12);
        assert_eq!(align_of::<Ucred>(), 4);
        assert_eq!(offset_of!(Ucred, pid), 0);
        assert_eq!(offset_of!(Ucred, uid), 4);
        assert_eq!(offset_of!(Ucred, gid), 8);

        assert_eq!(size_of::<CmsgHdr>(), 16);
        assert_eq!(align_of::<CmsgHdr>(), 8);
        assert_eq!(offset_of!(CmsgHdr, cmsg_len), 0);
        assert_eq!(offset_of!(CmsgHdr, cmsg_level), 8);
        assert_eq!(offset_of!(CmsgHdr, cmsg_type), 12);
    }
}
