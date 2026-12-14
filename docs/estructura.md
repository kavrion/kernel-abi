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
    ├── signal.rs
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
| `flags.rs` | 275 | Flags de syscall como structs `repr(transparent)`. | `OpenFlags`, `AccessMode`, `MapFlags`, `ProtFlags`, `CloneFlags`, `StatxMask`, `EpollFlags`, `FutexFlags`. |
| `signal.rs` | 87 | Números de señal y flags de `sigaction`/`sigprocmask`. | `Signal`, constantes `SIG*`, módulos `action` y `sig`. |
| `structs.rs` | 583 | Estructuras `repr(C)` que cruzan la syscall. | `Timespec`, `Timeval`, `Stat`, `UtsName`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `SockaddrIn`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `CloneArgs`, `EpollEvent`, `LinuxDirent`, `LinuxDirent64`. |
| `syscall.rs` | 357 | Números de syscall x86_64. | `MAX_NR`, módulo `nr`. |
| `time.rs` | 71 | Constantes de reloj y helpers de tiempo. | `CLOCK_*`, `NSEC_PER_SEC`, `USEC_PER_SEC`, `Timespec::{new,from_nanos,as_nanos}`, `Timeval::from_micros`. |

## 3. Mapa de módulos

```text
lib
├── errno
├── types ──────> errno::Result
├── flags
├── signal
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
nuevo.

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
| `signal` | 2 | Señales comunes y flags de `signalfd`. |
| `statfs` | 2 | Magias de filesystem y bits de flags. |
| `structs` | 17 | Tamaños, alineaciones y offsets de todos los structs, incluidos `CloneArgs` VER0/VER1/VER2. |
| `syscall` | 1 | Números de syscall comunes. |
| `time` | 1 | `Timespec::from_nanos` y `as_nanos`. |
| **Total** | **34** | |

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
  máximo actual es `structs.rs` con 583 líneas, dentro de límite. Si
  `structs.rs` crece, divide por dominio (`structs/fs.rs`, `structs/time.rs`,
  `structs/ipc.rs`, `tests.rs`) antes de superar 600.
