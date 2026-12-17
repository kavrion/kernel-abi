# kernel-abi — estructura

Referencia de organización del crate `kernel-abi`: qué hay en `src/`, qué
responsabilidad tiene cada archivo, dónde va el código nuevo y qué no debe
entrar en el repo.

## 1. Vista general

```text
kernel-abi/
├── Cargo.toml            # sin dependencias
├── README.md
├── LICENSE / NOTICE
├── rust-toolchain.toml
├── docs/
│   ├── README.md
│   ├── tecnica.md
│   └── estructura.md
└── src/
    ├── lib.rs
    ├── errno.rs
    ├── types.rs
    ├── flags.rs
    ├── mount.rs
    ├── signal.rs
    ├── socket.rs
    ├── structs.rs
    ├── syscall.rs
    └── time.rs
```

No hay carpeta `tests/`: los tests de host viven dentro de cada módulo.

## 2. Responsabilidad por archivo

| Archivo | Líneas | Responsabilidad | API principal |
|---|---:|---|---|
| `lib.rs` | 26 | Declara módulos y re-exporta los tipos base. | `Errno`, `Result`, `CloneArgs`, `Pid`, `Uid`, `Gid`, `Mode`, `Ino`, `Off`, `Size`, `SyscallResult`. |
| `errno.rs` | 223 | Números de error Linux x86_64 y conversiones. | `Errno` (`repr(i32)`), `Result`, `as_i32`, `as_i64`, `from_i32`. |
| `types.rs` | 92 | Newtypes escalares y constantes de argumentos. | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `SyscallResult`; módulos `at`, `seek`, `wait`, `rename`; `STD*_FILENO`. |
| `flags.rs` | 281 | Flags de syscall como structs `repr(transparent)`. | `OpenFlags`, `AccessMode`, `MapFlags`, `ProtFlags`, `CloneFlags` (`NEWUTS`/`NEWIPC`/`NEWTIME` Linux), `StatxMask`, `EpollFlags`, `FutexFlags`. |
| `mount.rs` | 118 | Constantes de la API nueva de montaje Linux. | `FSOPEN_CLOEXEC`, `FSMOUNT_CLOEXEC`, `MOVE_MOUNT_*`, `MOUNT_ATTR_*`, `fsconfig::{SET_*, CMD_*}`. |
| `signal.rs` | 87 | Números de señal y flags de `sigaction`/`sigprocmask`. | `Signal`, constantes `SIG*`, módulos `action` y `sig`. |
| `socket.rs` | 43 | Estructuras de control de sockets (`SCM_CREDENTIALS` y `SCM_RIGHTS`). | `Ucred` (12 bytes), `CmsgHdr` (16 bytes). |
| `structs.rs` | 583 | Estructuras `repr(C)` que cruzan la syscall. | `Timespec`, `Timeval`, `Stat`, `UtsName`, `OpenHow`, `XattrArgs`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `SockaddrIn`, `SockaddrNl`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `CloneArgs`, `EpollEvent`, `LinuxDirent`, `LinuxDirent64`; reexporta `Ucred`/`CmsgHdr`. |
| `syscall.rs` | 457 | Números de syscall x86_64, `MAX_NR=466`, encoding `ioprio` y módulo `inotify`. | `MAX_NR`, módulo `nr` (incluye `NAME_TO_HANDLE_AT`, `BPF`, `COPY_FILE_RANGE`, `SETXATTRAT` 463-466), módulo `ioprio`, módulo `inotify`. |
| `time.rs` | 71 | Constantes de reloj y helpers de tiempo. | `CLOCK_*`, `NSEC_PER_SEC`, `USEC_PER_SEC`, `Timespec::{new,from_nanos,as_nanos}`, `Timeval::from_micros`. |

## 3. Mapa de módulos

```text
lib
├── errno
├── types ──────> errno::Result
├── flags
├── mount
├── signal
├── socket
├── structs
├── syscall
└── time ───────> structs (Timespec, Timeval)
```

El resto de módulos son independientes entre sí. No hay dependencias externas
ni ciclos. `structs` no depende de ningún otro módulo del crate; `time`
re-exporta y extiende los tipos de tiempo de `structs`.

## 4. Dónde añadir código

### Nueva syscall

1. Añade la constante a `pub mod nr` en `syscall.rs` con el número exacto de
   Linux x86_64.
2. Mantén el orden numérico y no renumeres constantes existentes.
3. Si el número supera `MAX_NR`, actualízalo.
4. Añade una comprobación en el test `common_syscall_numbers`.

### Nuevo errno

Añade la variante a `Errno` en `errno.rs` con su valor Linux. No reordenes ni
renumeres. Si debe poder reconstruirse desde un entero, añade el caso a
`from_i32` y un test de ida y vuelta.

### Nuevos flags

Añade una instancia de la macro `flags!` en `flags.rs` o amplía una existente
con el valor Linux exacto. Los flags de dominios distintos no se mezclan: cada
tipo es un newtype. Añade un test de `bits`/`contains`/unión si el valor es
nuevo. Las constantes de la API nueva de montaje viven en `mount.rs` y fijan
los valores de `include/uapi/linux/mount.h`.

### Nueva estructura ABI

1. Añade el struct a `structs.rs` con `#[repr(C)]` y los campos en el orden
   exacto de Linux x86_64.
2. Usa `Default` si el resto del kernel lo necesita; no añadas lógica.
3. Añade tests de `size_of`, `align_of` y `offset_of!` para cada campo
   relevante. Si el struct tiene arrays flexibles, documenta el tamaño de la
   cabecera y el offset de `d_name` como en `LinuxDirent`.
4. Si la estructura es solo interna de un driver, no va aquí: pertenece a
   `kernel-drivers` o al crate que la use.

### Nuevas señales o constantes de tiempo

- Señales y flags de `sigaction`: `signal.rs`.
- Relojes y helpers de `Timespec`/`Timeval`: `time.rs`.
- Newtypes escalares y constantes de argumentos (`AT_*`, `SEEK_*`, `W*`,
  `RENAME_*`): `types.rs`.

### Nuevos tests

- Unitarios: `#[cfg(test)] mod tests` al final del archivo afectado, con
  `use super::*;`.
- Los tests deben fijar valores canónicos de Linux (números, tamaños, offsets),
  no solo el comportamiento interno.
- No crees un directorio `tests/` en este repo. La conformidad contra headers
  de Linux y los e2e van en `kernel-tests` o en un helper futuro.

## 5. Tests actuales

| Módulo | Tests | Cubre |
|---|---:|---|
| `caps` | 3 | Layout de `cap_user_header_t`/`cap_user_data_t` y constantes. |
| `errno` | 2 | Valores Linux y conversión `from_i32`. |
| `types` | 2 | Transparencia de newtypes y constantes `AT_*`. |
| `flags` | 4 | Unión/intersección, `CloneFlags`, `StatxMask` y constantes de xattr. |
| `mount` | 4 | Flags de descriptores, comandos `fsconfig`, flags de `move_mount` y atributos de montaje Linux. |
| `signal` | 2 | Señales comunes y flags de `signalfd`. |
| `statfs` | 2 | Magias de filesystem y bits de flags. |
| `socket` | 1 | Layout de `Ucred` (12 bytes) y `CmsgHdr` (16 bytes) usados por `SCM_CREDENTIALS`; `SCM_RIGHTS` lleva un array nativo de `int` tras el `cmsghdr`. |
| `structs` | 18 | Tamaños, alineaciones y offsets de todos los structs, incluidos `SockaddrNl`, `OpenHow`, `XattrArgs` y `CloneArgs` VER0/VER1/VER2. |
| `syscall` | 2 | Números de syscall comunes y encoding `ioprio`. |
| `time` | 1 | `Timespec::from_nanos` y `as_nanos`. |
| **Total** | **44** | |

Comandos:

```bash
cargo test -p kernel-abi --offline
cargo check -p kernel-abi --target x86_64-unknown-none --offline
```

## 6. Qué no debe entrar

- `unsafe`: el crate declara `#![forbid(unsafe_code)]`; solo describe el
  contrato, no toca memoria.
- Crates externos: el crate no tiene dependencias.
- `std` fuera de tests, `alloc` y cualquier asignación dinámica.
- Lógica de kernel o userland: implementaciones de syscalls, tablas de
  procesos, VFS, drivers o scheduler.
- `KernelError` y errores internos del kernel: aquí se usa `Errno`/`Result`.
- Ensamblador, port I/O, MMIO o detalles de arquitectura.
- Cambios incompatibles: renumerar syscalls, reordenar campos o cambiar
  tamaños existentes. Si un layout debe evolucionar, se añade un struct nuevo.

## 7. Límites de dependencia y tamaño

```text
kernel-abi -> (nada)
```

- Es la base del grafo: ningún otro crate puede ser dependencia de
  `kernel-abi`.
- Lo consumen hoy `kernel-core`, `kernel`, `kernel-fs`, `kernel-net`,
  `kernel-drivers` y `kernel-user`. `kernel-gfx` aún no lo declara en su
  `Cargo.toml`.
- Sin dependencias circulares; el grafo de `Cargo.toml` manda.
- Límite blando: 600 líneas por archivo; duro: 800 (estándar 19 §2.1). El
  máximo actual es `structs.rs` con 585 líneas y `socket.rs` con 43, dentro de
  límite. Si `structs.rs` crece, divide por dominio (`structs/fs.rs`,
  `structs/time.rs`, `structs/ipc.rs`, `tests.rs`) antes de superar 600.
