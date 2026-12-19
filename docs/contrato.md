# kernel-abi — contrato

## Propósito

Contrato de ABI de userspace de Linux para kernel. Es la frontera pública: si esto
cambia mal, los binarios Arch dejan de funcionar.

## Contenido

| Módulo | Qué define |
|---|---|
| `caps` | `CAP_LAST_CAP=40`, `CAP_*` (0..=40), `LINUX_CAPABILITY_VERSION_3`, `CapUserHeader` (8 bytes) y `CapUserData` (12 bytes) |
| `errno` | `Errno` (`repr(i32)`), `Result` y conversiones `as_i32`/`as_i64`/`from_i32` |
| `identity` | `SYSNAME` (`Linux`), `PRODUCT` (`Kavrion`), `PRODUCT_VERSION` (`0.1.0`), `RELEASE` (`0.1.0-kavrion`), `VERSION` (`#1 Kavrion 0.1.0`), `MACHINE` (`x86_64`), `VERSION_LINE`, `OS_RELEASE` y `VERSION_SYSCTL` |
| `types` | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `SyscallResult`; constantes `AT_*`, `SEEK_*`, `W*`, `RENAME_*`, `STD*_FILENO` |
| `flags` | `OpenFlags`, `MapFlags`, `ProtFlags`, `CloneFlags`, `EpollFlags`, `FutexFlags`, `StatxMask`, `AccessMode`; módulo `xattr` y `XATTR_*` |
| `quota` | `USRQUOTA`/`GRPQUOTA`/`PRJQUOTA`/`MAXQUOTAS`, `qcmd`, comandos `Q_*` y `Dqblk` (72 bytes) de `quotactl_fd` |
| `mount` | Constantes y `struct mount_attr` de la API nueva de montaje: `FSOPEN_CLOEXEC`, `FSMOUNT_CLOEXEC`, `OPEN_TREE_*`, `AT_RECURSIVE`/`AT_SYMLINK_NOFOLLOW`/`AT_EMPTY_PATH`, `MountAttr`, `MOVE_MOUNT_*`, `MOUNT_ATTR_*` y `fsconfig::*` |
| `seccomp` | `AUDIT_ARCH_X86_64`, `SECCOMP_*`, `SockFilter`, `SockFprog` y `SeccompData` |
| `signal` | `Signal`, números de señal, flags de `sigaction`, modos de `sigprocmask`, `sfd::*` y `SI_*` |
| `socket` | `Ucred` (12 bytes) y `CmsgHdr` (16 bytes) de `SCM_CREDENTIALS`; payload `int[]` de `SCM_RIGHTS` |
| `statfs` | Magias `*_MAGIC` y bits de `f_flags` en el módulo `st` |
| `structs` | `Timespec`, `Timeval`, `Stat`, `UtsName`, `OpenHow`, `XattrArgs`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `Itimerspec`, `Itimerval`, `SigEvent`, `SignalfdSiginfo`, `Fsid`, `Statfs`, `SockaddrIn`, `SockaddrNl`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `CloneArgs`, `LinuxDirent`, `LinuxDirent64`, `EpollEvent`; reexporta `Ucred`/`CmsgHdr` |
| `syscall` | números x86_64 (`nr::*`, incluidos `GETRUSAGE=98`, `SETHOSTNAME=170`, `SETDOMAINNAME=171`, `IOPRIO_SET=251`/`IOPRIO_GET=252`, `OPEN_TREE=428`..`FSPICK=433`, `OPENAT2=437`, `MOUNT_SETATTR=442`, `QUOTACTL_FD=443`), `MAX_NR=466`, encoding de prioridad (`ioprio::WHO_*`/`CLASS_*`/`prio_value`/`prio_class`/`prio_data`), máscaras/flags de `inotify` y `waitid` |
| `time` | `CLOCK_*`, `tfd::*`, helpers de `Timespec` y `Timeval` |

## Reglas

- `no_std`, sin dependencias, sin `unsafe` (`#![forbid(unsafe_code)]`).
- `repr(C)` en todo lo que cruza la syscall.
- Solo se añade; nunca se cambia un struct o un número existente.
- Los tests de host verifican tamaños/alineaciones contra Linux x86_64.

## Referencias canónicas

- Decisiones de diseño, layouts, offsets y niveles cubiertos: [`tecnica.md`](tecnica.md) §3-§5.
- Archivos, API pública y tests por módulo: [`docs/README.md`](README.md) y [`estructura.md`](estructura.md).
- Estado, deuda y próximos pasos: [`estado.md`](estado.md), [`docs/README.md`](README.md) § Límites, deuda y próximos pasos y [`tecnica.md`](tecnica.md) §7.
