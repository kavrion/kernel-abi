# kernel-abi — estado y pendientes

## Estado

Estado F2 (bloque ABI inicial). `Stat` replica el `struct stat` de Linux
x86_64 (144 bytes), `Termios` el layout de 60 bytes (`c_cc` en el offset 17 y
las velocidades en 52/56), `WinSize` ocupa 8 bytes y `Statx` ya es el struct
completo de 256 bytes: `stx_mnt_id` en 0x90 y `__spare[13]` hasta 0x100.
`StatxMask` define `STATX_BASIC_STATS = 0x7ff`. `CloneArgs` replica el
`struct clone_args` de Linux x86_64 (88 bytes) con `SIZE_VER0`/`SIZE_VER1`/
`SIZE_VER2` en 64/80/88 y los offsets de todos sus campos fijados por tests.
`LinuxDirent` (18 bytes de cabecera, `d_name` desde 18) y `LinuxDirent64`
(19 bytes, `d_type` en 18) documentan los dos formatos de `getdents`.
`syscall::nr` cubre L0-L3; el resto se añade al implementar cada nivel. Los
`AT_*` de `types` siguen los valores Linux (`AT_FDCWD = -100`,
`AT_EMPTY_PATH = 0x1000`). `CloneFlags` fija `NEWUTS=0x04000000`,
`NEWIPC=0x08000000` y `NEWTIME=0x80` según Linux; `structs` añade `OpenHow`
(24 bytes) y `XattrArgs` (16 bytes), y `syscall::nr` incluye
`NAME_TO_HANDLE_AT`, `OPEN_BY_HANDLE_AT`, `BPF`, `COPY_FILE_RANGE`,
`SETXATTRAT` y los números 464-466 (`MAX_NR=466`). La suite de host suma 44
tests (incluye el test de encoding `ioprio`, layouts de `open_how`/`xattr_args`
y los números nuevos). El módulo `mount` añade las constantes Linux de la API nueva de montaje (`fsopen`/`fsconfig`/`fsmount`/`move_mount` y `MOUNT_ATTR_*`). El módulo `socket` define `Ucred` (12 bytes: `pid` 0, `uid` 4, `gid` 8) y `CmsgHdr` (16 bytes: `cmsg_len` 0, `cmsg_level` 8, `cmsg_type` 12) para `SCM_CREDENTIALS`/`SCM_RIGHTS`; `SCM_RIGHTS` añade un array nativo de `int`; `SockaddrNl` (12 bytes) queda en `structs`.

## Roadmap y pendientes

La fuente canónica de los próximos pasos es [`tecnica.md`](tecnica.md) §7. El
inventario de deuda y límites está en [`docs/README.md`](README.md) § Límites, deuda
y próximos pasos. Esta página no duplica esas listas.

- Próximos tipos y flags: [`tecnica.md`](tecnica.md) §7.
- Estado de fases del workspace y límites del contrato: [`docs/README.md`](README.md) § Límites, deuda y próximos pasos.
- Tests y verificación: [`uso.md`](uso.md).
