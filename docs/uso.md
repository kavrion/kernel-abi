# kernel-abi — uso y verificación

## Build

```bash
cargo test -p kernel-abi --offline
```

La suite de host suma **45 tests**.

## Verificación

La matriz completa de host (45 tests), compilación bare-metal, lint y smokes de
integración está en [`docs/README.md`](README.md) § Tests y verificación. El
crate no tiene binario bare-metal propio: los smokes ejercitan la ABI a través
de `kernel-core` y `kernel`.

## Workspace

Este repositorio forma parte del workspace del kernel Kavrion. Los crates entre
repos usan dependencias de path hermanas (`../kernel-*`); clona el workspace
completo para compilar.
