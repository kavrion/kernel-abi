# kernel-abi

Contrato de ABI de userspace de Linux para kernel. Es la frontera pública: si esto
cambia mal, los binarios Arch dejan de funcionar.

## Contenido

| Módulo | Qué define |
|---|---|
| `errno` | `Errno` (`repr(i32)`), `Result` |
| `types` | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, constantes `AT_*`, `SEEK_*`, `W*` |
| `flags` | `OpenFlags`, `MapFlags`, `ProtFlags`, `CloneFlags`, `EpollFlags`, `FutexFlags`, `AccessMode` |
| `signal` | números de señal y flags de `sigaction` |
| `structs` | `Timespec`, `Timeval`, `UtsName`, `IoVec`, `PollFd`, `SockaddrIn`, `SockaddrUn`, `Rlimit`, `Statx`, `EpollEvent` |
| `syscall` | números x86_64 (`nr::*`) y `MAX_NR` |
| `time` | `CLOCK_*`, helpers de `Timespec` |

## Reglas

- `no_std`, sin dependencias, sin `unsafe` (`#![forbid(unsafe_code)]`).
- `repr(C)` en todo lo que cruza la syscall.
- Solo se añade; nunca se cambia un struct o un número existente.
- Los tests de host verifican tamaños/alineaciones contra Linux x86_64.

## Estado

Esqueleto inicial (F0). `Statx` es un prefijo conservador; se completará en F2
cuando `pacman`/`coreutils` lo necesiten. `syscall::nr` cubre L0-L3; el resto se
añade al implementar cada nivel.

## Build

```bash
cargo test -p kernel-abi
```

## License

GPL-3.0-or-later. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See `LICENSE`.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../kernel-*`); check out the full workspace to build.
