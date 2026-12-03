# Plan: piezas de personaje modular que encajan en un cuerpo con rig (K019)

- **Derived from**: `spec.md`
- **Status**: APPROVED BY ENGINEER (Aaron Castells, 2026-12-03)
- **Nothing is implemented until this file is approved.**
- **Rama**: `k019-modular-characters`, desde `main` (`6950256`), al aprobarse el plan.

## Done means

El colono de prueba hecho por script pasa
`kiln check → build → verify → publish` en una copia de `examples`. Lleva un
cuerpo con rig de 9 huesos, cara en atlas e `idle`/`walk`, un pelo rígido
con `bone = "head"` y una chaqueta con piel. En ese recorrido:

- el pelo y la chaqueta conservan el marco del cuerpo (diferencia
  < 0,001 m);
- el ancla `hand_l` sigue a su hueso durante `walk`;
- `asset.json` lleva `piece`;
- una chaqueta desplazada, o con un hueso que el cuerpo no tiene, hace
  fallar `verify` y el mensaje nombra pieza, cuerpo y hueso;
- una combinación `level = "character"` con dos piezas `hair` hace fallar
  `check` y el mensaje la nombra.

`compose.gd`, leyendo solo lo publicado, compone las tres piezas y la
chaqueta se mueve con `walk`. `cargo test --workspace` y Clippy en verde.
Los tests ignorados pasan con Blender y Godot reales. El hash estructural de
`hoist` y el de `crew_member` (K008) no cambian.

## Stop and ask if

- The task needs to open windows or apps on the developer's screen.
- Cambia el hash estructural de `hoist`, el de `crew_member` (K008) o el de
  una pieza de ASTRA.
- T1 muestra que Blender no exporta el vacío con padre de tipo hueso como
  hijo del nodo del hueso, y arreglarlo pide más de un punto (por ejemplo,
  posprocesar el glTF en Rust).
- Una ficha `level = "character"` rompe `kiln index`, el árbol o `build`.
  Hoy `tree.rs` la lee, pero ningún test lo demuestra.
- Hay que tocar `paint.py`, `repaint.py` o `split.py`.
- Un test existente falla por algo ajeno a este cambio. Antes de
  diagnosticarlo, se mide la línea base en `main`.

## Tasks

| # | Task | Files | Test that proves it | Requirement (spec) | Runs on | Depends | Est | Status |
|---|------|-------|---------------------|--------------------|---------|---------|-----|--------|
| T1 | Medir si Blender 5.2.3 exporta un vacío con `parent_type = 'BONE'` como hijo del nodo del hueso, y si Godot 4.7.1 lo hace seguir al hueso. Anotar el resultado y la decisión de diseño | `.sdlc/k019-modular-characters/work/t1-bone-anchor.md` | La medida misma (`probe/anchor.gd` adaptado) | R5 | main | — | 5m/1M | done (cause: none; el desfase de 0,23 m venía de colocar el ancla en pose, ver work/t1-bone-anchor.md) |
| T2 | `Piece { slot, on, hides, bone }` opcional en `Spec`, con `deny_unknown_fields`; `Anchor.bone: Option<String>` | `crates/kiln-core/src/spec.rs` | `spec::tests`: lee `[piece]` y `bone`; un campo desconocido en `[piece]` es error de lectura; una ficha sin `[piece]` se serializa como hoy | R1 | implementer | — | 1m/170k | done (cause: none) |
| T3 | Hallazgos de ficha: `piece_at` (pieza con `on` y un `at` distinto de `[0, 0, 0]`) y `piece_on` (`on` con una ficha que no existe) | `crates/kiln-core/src/spec.rs` | `spec::tests`, un test de tabla: `at` desplazado → `piece_at`; `on` desconocido → `piece_on`; pieza válida → sin hallazgos | R1, R2 | implementer | T2 | 1m/170k | done (cause: none) |
| T4 | Combinaciones: una ficha `level = "character"` con `children` tiene un solo cuerpo (el único hijo sin `[piece]`); el `on` de cada pieza incluye ese cuerpo; las ranuras no se repiten salvo que otra pieza las oculte. El error `combo` nombra combinación, piezas y regla | `crates/kiln-core/src/check.rs` | `check::tests`, un test de tabla: una combinación válida pasa; ranura repetida, un `on` que deja fuera al cuerpo y dos cuerpos dan `combo` con sus nombres | R4 | implementer | T2 | 1m/170k | done (cause: `cargo fmt` reformateó 45 ficheros; main devolvió a HEAD los ajenos y extrajo solo los cambios de K019) |
| T5 | Función pura `fit_findings(pieza, cuerpo)` sobre dos `Structure`: cada hueso de la pieza existe en el cuerpo con la misma pose de reposo (< 0,0001 m); una pieza sin `bone` debe tener `skin`; una con `bone` no la tiene y ese hueso existe en el cuerpo | `crates/kiln-core/src/validate.rs` (y `glb.rs` si `Structure` no expone la pose de los huesos en el mundo) | `validate::tests`, un test de tabla con glTF escritos a mano: encaja; hueso que falta; reposo desplazado; piel perdida; `bone` que no existe | R3 | implementer | T2 | 1m/170k | done (cause: ~135 líneas por la tabla de 7 casos) |
| T6 | Fixture `rig_colonist.py`: el colono de la prueba (cuerpo, pelo y chaqueta) como kit `colonist` | `crates/kiln-cli/tests/fixtures/rig_colonist.py` | `blender_colonist::pieces_keep_rig_and_face` (ignorado, Blender real): cuerpo con 9 huesos, `idle`/`walk` e imagen con muestreo *nearest*; chaqueta con piel y sin clips | R7 | main | — | 5m/1M | done (cause: none; verde a la primera, caracteriza lo que Kiln ya conserva) |
| T7 | El plan de montaje lleva `keep_origin` en las partes de una ficha con `[piece] on`, y `bone` en cada ancla | `crates/kiln-core/src/build.rs` | `build::tests`: un elemento lleva `keep_origin` solo con `[piece]`; un ancla lleva `bone`; el plan de `hoist` queda idéntico | R2, R5 | implementer | T2 | 1m/170k | done (cause: fixture de test mal planteada, dos ejecuciones de más) |
| T8 | `assemble.py`: con `keep_origin`, una pieza rígida se une sin `base_to_origin`; un ancla con `bone` se ata al hueso como decida T1 | `crates/kiln-cli/blender/assemble.py` | `blender_colonist::pieces_keep_the_body_frame` (ignorado): el pelo y la chaqueta montados coinciden en Godot con su fuente (< 0,001 m) y el ancla `hand_l` es hija del hueso; `blender_contract` da el mismo hash para `hoist` | R2, R5 | main | T1, T6, T7 | 5m/2M | done (cause: el rojo no se vio en el test; lo había medido la sonda: pelo desplazado 3 cm y ancla quieta) |
| T9 | `verify` aplica `fit_findings` contra el GLB montado de cada cuerpo de `on`; un cuerpo sin montar da aviso | `crates/kiln-cli/src/verify.rs` | `blender_colonist::verify_rejects_a_piece_that_does_not_fit` (ignorado): la chaqueta buena pasa; una con `torso` desplazado falla y nombra pieza, cuerpo y hueso | R3 | main | T5, T8 | 5m/2M | done (cause: además, `glb_anchor` pedía las anclas en la raíz; ahora un ancla de hueso cuelga del hueso y se mide en el mundo. Se cerró también el hueco de T10: el ancla declarada con `bone` tiene que llegar a Godot bajo ese hueso) |
| T10 | `import_check.gd` mide que las anclas de hueso sigan al hueso en 9 instantes de cada animación; una función pura de `godot.rs` lo convierte en hallazgo | `crates/kiln-cli/godot/import_check.gd`, `crates/kiln-core/src/godot.rs` | `godot::tests`: un ancla que sigue pasa; una quieta da hallazgo; el informe de hoy (sin anclas) se sigue leyendo | R5 | implementer | T1 | 1m/170k | done (cause: la medida es casi tautológica; la protección real es `godot_anchor_bone`, añadida en T9) |
| T11 | Bloque `piece` y nombres de los huesos en `asset.json`, ausentes si no hay `[piece]` ni rig | `crates/kiln-core/src/asset.rs` | `asset::tests`: con `[piece]` lleva slot, on, hides, bone y los nombres de los huesos; sin ellos, el contrato es idéntico al de hoy | R6 | implementer | T2 | 1m/170k | done (cause: none) |
| T12 | Batería entera, tests ignorados y recorrido real en una copia de `examples`, en positivo y en negativo (chaqueta desplazada; combinación con dos `hair`); `compose.gd` compone desde lo publicado; escribir `e2e.md` | `.sdlc/k019-modular-characters/e2e.md`, `.sdlc/k019-modular-characters/probe/compose.gd` | El recorrido mismo | R6, R7 | main | T3, T4, T9, T10, T11 | 5m/2M | done (cause: la ficha de combinación daba `no_parts` y `build` montaba un GLB vacío; el PO eligió «no se monta», ~20 líneas y 1 test más) |
| T13 | Documentar `[piece]`, `bone` en las anclas, las combinaciones `level = "character"` y sus límites (tinte de la cara; capturas 40/60/80 fuera) | `README.md`, `skills/asset/SKILL.md` | Lectura: cada límite del spec aparece; las fichas de ejemplo pasan `kiln check` | R7 | implementer | T12 | 1m/170k | done (cause: +79 líneas, por encima de ~60) |
| T14 | Verificación independiente del cambio y de dos flujos vecinos (`hoist` completo; `crew_member` de K008 con `blender_rig`) | — | Informe del verificador | R2, R7 | verifier | T13 | 5m/1.2M | done (cause: ámbar sin hallazgos importantes; se arreglaron dos menores: `fit_findings` compara también el giro del hueso y `piece_at` vigila `turn`) |

Cada tarea delegada cubre un punto y menos de 100 líneas nuevas, y corre solo
sus tests. La batería entera corre una vez, en T12. Ninguna tarea añade más
de tres tests; los casos de error van en un test de tabla.

## Schedule

| Wave | Tasks (in parallel) | Longest | Then (main) |
|------|---------------------|---------|-------------|
| 1 | T1, T2, T6 | 5m | Leer el diff de T2 y el resultado de T1 |
| 2 | T3, T4, T5, T7, T11 | 1m | `git diff --stat`, leer los diffs (T3 comparte fichero con T2, que ya está cerrada) |
| 3 | T8, T10 | 5m | Leer los diffs |
| 4 | T9 | 5m | ídem |
| 5 | T12 | 5m | — |
| 6 | T13 | 1m | Leer el diff |
| 7 | T14 | 5m | Consolidar, PR |

- **Estimated wall-clock**: ~31 min, más ~12 min de comprobaciones de main.
- **Sequential sum**: 46 min.
- **Estimated tokens**: ~14,5M.

## Order and dependencies

T1 va primero porque es el único punto abierto del diseño, y su resultado
decide T8 y T10.

Después va lo que Kiln lee y comprueba sin herramientas externas (T2–T5, T7
y T11), para que cada parte pueda ponerse en rojo por sí sola.

Los guiones de Blender y Godot (T6, T8 y T9) van en la sesión principal,
porque sus tests necesitan las herramientas reales y la fixture.

T3 depende de T2 porque comparten `spec.rs`. T9 necesita la función pura
(T5) y el cuerpo y las piezas montados (T8).

## Test strategy

TDD: test rojo antes de implementar. Si un test falla, se arregla el código.

- **Unit**: ficha de pieza, combinaciones, `fit_findings` con glTF escritos
  a mano, plan de montaje, contrato y lectura de las anclas en el informe de
  Godot.
- **Integration**: `blender_colonist` (nuevo, ignorado, con tres tests: uno
  en T6, otro en T8 y otro en T9), con Blender 5.2.3 y Godot 4.7.1 reales,
  sin ventana. `blender_rig` y `blender_contract` sirven de guardia de K008
  y de `hoist`.
- **Manual verification**: el recorrido de T12 con `compose.gd` y lo que
  mire el verificador en T14.

## Policy applied

- **Personal data**: none
- **Sensitive business data**: none
- **Credentials**: none
- **Decisions about people / high risk**: no
