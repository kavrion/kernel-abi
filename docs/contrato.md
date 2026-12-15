# kernel-abi — contrato

## Propósito

Contrato de ABI de userspace de Linux para kernel. Es la frontera pública: si esto
cambia mal, los binarios Arch dejan de funcionar.

## Contenido

| Módulo | Qué define |
|---|---|
| `errno` | `Errno` (`repr(i32)`), `Result` y conversiones `as_i32`/`as_i64`/`from_i32` |
| `types` | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `SyscallResult`; constantes `AT_*`, `SEEK_*`, `W*`, `RENAME_*`, `STD*_FILENO` |
| `flags` | `OpenFlags`, `MapFlags`, `ProtFlags`, `CloneFlags`, `EpollFlags`, `FutexFlags`, `StatxMask`, `AccessMode` |
| `mount` | Constantes de la API nueva de montaje: `FSOPEN_CLOEXEC`, `FSMOUNT_CLOEXEC`, `MOVE_MOUNT_*`, `MOUNT_ATTR_*` y `fsconfig::*` |
| `signal` | `Signal`, números de señal, flags de `sigaction` y modos de `sigprocmask` |
| `socket` | `Ucred` (12 bytes) y `CmsgHdr` (16 bytes) de `SCM_CREDENTIALS`; payload `int[]` de `SCM_RIGHTS` |
| `structs` | `Timespec`, `Timeval`, `Stat`, `UtsName`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `SockaddrIn`, `SockaddrNl`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `CloneArgs`, `LinuxDirent`, `LinuxDirent64`, `EpollEvent`; reexporta `Ucred`/`CmsgHdr` |
| `syscall` | números x86_64 (`nr::*`, incluidos `IOPRIO_SET=251`/`IOPRIO_GET=252`), `MAX_NR`, encoding de prioridad (`ioprio::WHO_*`/`CLASS_*`/`prio_value`/`prio_class`/`prio_data`) y máscaras/flags de `inotify` |
| `time` | `CLOCK_*`, helpers de `Timespec` y `Timeval` |

## Reglas

- `no_std`, sin dependencias, sin `unsafe` (`#![forbid(unsafe_code)]`).
- `repr(C)` en todo lo que cruza la syscall.
- Solo se añade; nunca se cambia un struct o un número existente.
- Los tests de host verifican tamaños/alineaciones contra Linux x86_64.

## Referencias canónicas

- Decisiones de diseño, layouts, offsets y niveles cubiertos: [`tecnica.md`](tecnica.md) §3-§5.
- Archivos, API pública y tests por módulo: [`docs/README.md`](README.md) y [`estructura.md`](estructura.md).
- Estado, deuda y próximos pasos: [`estado.md`](estado.md), [`docs/README.md`](README.md) § Límites, deuda y próximos pasos y [`tecnica.md`](tecnica.md) §7.
