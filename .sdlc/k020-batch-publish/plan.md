# Plan: tanda de piezas (K020)

- **Derived from**: `spec.md`
- **Status**: APPROVED BY ENGINEER (Aaron Castells, 2026-12-17)
- **Nothing is implemented until this file is approved.**
- **Rama**: `k020-batch-publish`, desde `origin/main` (`caacedc`), al aprobarse el plan.

## Done means

En ASTRA, `kiln batch --project . --assets 'crew_base_hair_*,<10 accesorios de CHAR-09>'`
monta, verifica y publica las 28 piezas en menos de 3 minutos de reloj. El
hash estructural de cada GLB coincide con el de la orden suelta, y
`godot/assets/kiln/` queda con las mismas versiones (sin cambios si nada
cambió). `cargo test --workspace` y Clippy en verde.

## Stop and ask if

- Varias instancias de Blender o de Godot a la vez se pisan algo compartido
  (caché de shaders, preferencias) y la solución no cabe en un punto.
- Con `--jobs` por defecto la máquina se queda sin memoria, o la tanda no
  baja de 3 minutos: decidir si se agrupa la verificación en un solo
  proyecto de Godot (otro punto).
- Hay que tocar `assemble.py`, `paint.py` o `import_check.gd`.
- Un test existente falla por algo ajeno: antes se mide la línea base en `main`.

## Tasks

| # | Task | Files | Test that proves it | Requirement | Runs on | Depends | Est | Status |
|---|------|-------|---------------------|-------------|---------|---------|-----|--------|
| T1 | `select(specs, patrones)`: ids y `*`, orden alfabético, sin repetidos; error si un patrón no casa o si cae una receta | `crates/kiln-cli/src/batch.rs` (nuevo) | `batch::tests`, una tabla: id exacto, patrón, repetido, patrón vacío → error, receta → error | R1 | main | — | 1m/170k | done (cause: hecho en la sesión principal, junto con T2; sin implementer) |
| T2 | Grupo de trabajos: `run_pool(items, jobs, f)` con hilos acotados, resultado por pieza, el fallo de una no para a las demás; `[tools] jobs` en la config | `crates/kiln-cli/src/batch.rs`, `crates/kiln-core/src/config.rs` | `batch::tests::pool_runs_at_most_n_and_keeps_going`: con N=2, nunca más de 2 a la vez; un fallo deja el resto hecho | R3, R6 | main | T1 | 1m/170k | done (cause: none) |
| T3 | Montaje en tanda: exportar `.blend` una vez, fichas compartidas desfasadas en serie (unión de `spec::order` sin las pedidas), las pedidas en el grupo; `build_one` deja de exportar si se le pide | `crates/kiln-cli/src/batch.rs`, `crates/kiln-cli/src/production.rs` | `batch::tests::shared_child_built_once` con Blender falso (guion que apunta en un archivo cada montaje): el cuerpo compartido se monta una vez, antes que las piezas | R3, R8 | main | T2 | 5m/1M | done (cause: la prueba con Blender falso se sustituyó por `blender_batch` con Blender real; una pieza pedida que es compartida se monta siempre, fallo visto en la primera ejecución; además, los cuerpos de la tanda se montan antes que sus piezas) |
| T4 | Tanda en `publish`: `stage` de todas, una `godot --import`, `commit` de las importadas; la que no, conserva su versión | `crates/kiln-cli/src/ops/publish.rs` | `publish::tests::batch_imports_once_and_keeps_a_failed_one` con Godot falso que no importa una: una sola llamada a Godot, dos piezas suben de versión y la tercera conserva la suya | R5, R6 | main | T2 | 5m/1M | done (cause: la prueba se escribió tras el código, no se vio en rojo) |
| T5 | Orden `kiln batch` (`--assets`, `--steps`, `--jobs`), verificación en el grupo, tabla final y código de salida; herramienta MCP `batch` como un trabajo | `crates/kiln-cli/src/main.rs`, `crates/kiln-cli/src/batch.rs`, `crates/kiln-cli/src/mcp/production.rs`, `crates/kiln-cli/src/ops/production.rs` | Recorrido en una copia de `examples` con Blender y Godot reales (test ignorado `blender_batch`): tres piezas con una que falla a propósito → tabla con dos listas y una fallida, salida 1 | R2, R4, R6, R7 | main | T3, T4 | 5m/2M | done (cause: `coverage.rs` y `mcp_guards.rs` fijan la superficie: se añadió `batch` a las dos tablas) |
| T6 | Medida real en ASTRA (tanda de CHAR-09) y comparación de hashes con la orden suelta; documentar en el README de Kiln y en los comandos del CLAUDE.md de ASTRA; `e2e.md` | `.sdlc/k020-batch-publish/e2e.md`, `README.md`, ASTRA `CLAUDE.md` | La medida misma: < 3 min, hashes iguales | R8 | main | T5 | 5m/2M | done (cause: la primera medida dio 235 s; se añadió exportar los `.blend` en paralelo y verificar cada pieza al montarla: 129 s. Medido sobre una copia de ASTRA y con 10 prendas en lugar de los accesorios de CHAR-09, que no están en la rama; ver e2e.md) |

## Pruebas

Por decisión del desarrollador (modo ágil de ASTRA, 2026-12-16), solo las
pruebas de lo tocado más `cargo test --workspace` de Kiln al cerrar, como
pide su CLAUDE.md. Sin verificador independiente salvo que se pida.
