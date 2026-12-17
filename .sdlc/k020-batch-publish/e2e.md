# E2E: tanda de piezas (K020)

Fecha: 2026-12-17. Mac de 16 núcleos y 48 GB, Blender y Godot 4.7.1 reales.

## Medida en ASTRA

Sobre una copia de ASTRA (`kiln.toml`, `kiln/`, `assets/`, `godot/`) en la
carpeta temporal de la sesión, para no tocar `godot/assets/kiln/` del árbol
real. Tanda: los 18 peinados `crew_base_hair_*` y 10 prendas
(`crew_base_{boots,coverall,gloves,jacket,vest}_*`). Los accesorios de
CHAR-09 no están en la rama de ASTRA donde se midió y se sustituyeron por
estas 10 prendas.

| Ejecución | Reloj | CPU media | Resultado |
|-----------|-------|-----------|-----------|
| Una pieza suelta (`build` + `verify` + importación de `publish`) | ~52 s | ~1 núcleo | — |
| Primera versión de la tanda (exportación en serie, verificación tras todos los montajes) | 235 s | 475 % | 28 ok, 28 «sin cambios» |
| Versión final (exportación en paralelo, cada pieza verificada al montarse) | **129 s** | 524 % | 28 ok, 28 «sin cambios» |

«Sin cambios» quiere decir que el contrato publicado de cada pieza (con el
sha256 de cada salida) es el mismo que ya había en ASTRA: el resultado de la
tanda coincide con el de las órdenes sueltas (R8).

En la copia, las 27 exportaciones de `.blend` estaban pendientes, igual que
en el árbol real, cuya caché solo registra 4 piezas `crew`. Cada exportación
cuesta unos 7 s; un montaje con la exportación hecha, ~28 s; una
verificación, ~12 s.

## Pruebas

- `cargo test --workspace`: 723 pasan, 0 fallan, 35 ignorados.
- `cargo clippy --workspace --all-targets -- -D warnings`: limpio.
- `blender_batch` (ignorado, Blender y Godot reales): una tanda de
  `cargo_*,hoist,broken` acaba con salida 1, `broken` falla en `build`,
  `cargo_quay` y `hoist` se publican, `hoist` se monta una sola vez y Godot
  importa una sola vez.
- `publish::tests::batch_imports_once_and_keeps_a_failed_one`, con Godot
  falso: una sola llamada a Godot; la pieza que no se importa conserva su
  versión publicada.

## Cambio de comportamiento fuera de la tanda

`kiln build` de una pieza suelta, cuando una de sus exportaciones de `.blend`
falla, ahora intenta también las demás (de una en una) y registra las que
funcionan antes de devolver el primer error. Antes se paraba en la primera.

## Desviaciones del plan

- T3: la prueba planeada con un Blender falso se sustituyó por `blender_batch`
  con Blender real, que comprueba lo mismo (una sola vez el montaje
  compartido) sobre el ejemplo `cargo_quay` y `hoist`.
- La prueba de T4 se escribió después del código, no antes: no se vio en rojo.
- Fuera del plan: la exportación de `.blend` en paralelo y la verificación
  pegada a cada montaje. Sin ellas la tanda tardaba 235 s y no bajaba de 3
  minutos.
