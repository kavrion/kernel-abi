# kernel-abi — documentación

Índice de la documentación de `kernel-abi`, el contrato binario entre el
kernel y el userland Linux x86_64.

## Propósito

`kernel-abi` define los tipos, constantes y números que ambos lados de la
frontera de syscall comparten: `errno`, flags, estructuras `repr(C)`, números
de syscall, señales y tipos escalares. No contiene lógica de kernel ni de
userland y no tiene dependencias. Es la frontera pública: un cambio
incompatible aquí rompe los binarios Arch.

Reglas del contrato:

- `no_std` y `#![forbid(unsafe_code)]`.
- `#[repr(C)]` en todo lo que cruza la syscall.
- Solo se añade; no se renumeran syscalls ni se cambia el layout de un struct
  existente.
- Los tests de host verifican tamaños, alineaciones y offsets contra Linux
  x86_64.

## Estado actual

- `errno`, `types`, `flags`, `signal`, `structs`, `syscall` y `time`
  implementados.
- `Stat` replica el layout Linux x86_64 de 144 bytes; `Termios` el de 60,
  `WinSize` el de 8 y `Statx` el de 256 bytes.
- `LinuxDirent` y `LinuxDirent64` documentan las cabeceras de `getdents` y
  `getdents64`.
- `syscall::nr` cubre los números usados por los niveles L0-L3; el resto se
  añade al implementar cada nivel.
- 22 tests de host en los módulos de `src/`.

## Por dónde empezar

1. `../README.md`: tabla de módulos, reglas y comando de test.
2. `tecnica.md`: decisiones de diseño, layouts y estado por nivel.
3. `estructura.md`: árbol de `src/`, dónde añadir cada tipo y qué no debe
   entrar.

Si vas a **consumir** el contrato, empieza por `tecnica.md`. Si vas a **añadir**
un syscall, un struct o un flag, empieza por `estructura.md`.

## Documentos

| Documento | Contenido |
|---|---|
| `../README.md` | Resumen del crate, tabla de módulos, reglas y build/test. |
| `tecnica.md` | Decisiones de diseño, interfaz pública, niveles y tests. |
| `estructura.md` | Árbol de `src/`, mapa de módulos, dónde añadir código y límites. |

## Verificación

```bash
cargo test -p kernel-abi --offline
cargo check -p kernel-abi --target x86_64-unknown-none --offline
```

Los tests son de host. La comparación automática contra headers de Linux queda
como trabajo futuro; hoy se usan valores y offsets canónicos en los tests.
