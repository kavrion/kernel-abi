# kernel-abi

Contrato de ABI de userspace de Linux para kernel. Es la frontera pública: si esto
cambia mal, los binarios Arch dejan de funcionar.

## Contenido

| Módulo | Qué define |
|---|---|
| `errno` | `Errno` (`repr(i32)`), `Result` y conversiones `as_i32`/`as_i64`/`from_i32` |
| `types` | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `SyscallResult`; constantes `AT_*`, `SEEK_*`, `W*`, `RENAME_*`, `STD*_FILENO` |
| `flags` | `OpenFlags`, `MapFlags`, `ProtFlags`, `CloneFlags`, `EpollFlags`, `FutexFlags`, `StatxMask`, `AccessMode` |
| `signal` | `Signal`, números de señal, flags de `sigaction` y modos de `sigprocmask` |
| `structs` | `Timespec`, `Timeval`, `Stat`, `UtsName`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `SockaddrIn`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `LinuxDirent`, `LinuxDirent64`, `EpollEvent` |
| `syscall` | números x86_64 (`nr::*`) y `MAX_NR` |
| `time` | `CLOCK_*`, helpers de `Timespec` y `Timeval` |

## Reglas

- `no_std`, sin dependencias, sin `unsafe` (`#![forbid(unsafe_code)]`).
- `repr(C)` en todo lo que cruza la syscall.
- Solo se añade; nunca se cambia un struct o un número existente.
- Los tests de host verifican tamaños/alineaciones contra Linux x86_64.

## Estado

Estado F2 (bloque ABI inicial). `Stat` replica el `struct stat` de Linux
x86_64 (144 bytes), `Termios` el layout de 60 bytes (`c_cc` en el offset 17 y
las velocidades en 52/56), `WinSize` ocupa 8 bytes y `Statx` ya es el struct
completo de 256 bytes: `stx_mnt_id` en 0x90 y `__spare[13]` hasta 0x100.
`StatxMask` define `STATX_BASIC_STATS = 0x7ff`. `LinuxDirent` (18 bytes de
cabecera, `d_name` desde 18) y `LinuxDirent64` (19 bytes, `d_type` en 18)
documentan los dos formatos de `getdents`. `syscall::nr` cubre L0-L3; el resto
se añade al implementar cada nivel. Los `AT_*` de `types` siguen los valores
Linux (`AT_FDCWD = -100`, `AT_EMPTY_PATH = 0x1000`). La suite de host suma
22 tests.

## Build

```bash
cargo test -p kernel-abi --offline
```

## Documentación

- `docs/README.md`: índice, propósito, estado y por dónde empezar.
- `docs/tecnica.md`: decisiones de diseño, layouts y niveles cubiertos.
- `docs/estructura.md`: árbol de `src/`, dónde añadir código y límites.

## License

Doble licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor <x@xscriptor.com>. See `LICENSE`, `LICENSE-GPL-3.0` and `COMMERCIAL.md`.

## Workspace

Este repositorio forma parte del workspace del kernel Kavrion. Los crates entre
repos usan dependencias de path hermanas (`../kernel-*`); clona el workspace
completo para compilar.
