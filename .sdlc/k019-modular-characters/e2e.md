# E2E: el colono modular a través de Kiln (K019)

- **Fecha**: 2026-12-03
- **Rama**: `k019-modular-characters`, desde `main` en `6950256`
- **Herramientas**: Blender 5.2.3, Godot 4.7.1, glTF Validator
  2.0.0-dev.3.10. Todo sin ventana.
- **Proyecto**: una copia de `examples` fuera del repo. El kit `colonist`
  sale de `crates/kiln-cli/tests/fixtures/rig_colonist.py`.
- **Fichas**:
  - `colonist_body`: animaciones `idle`/`walk`, ancla `hand_l` con
    `bone = "hand_l"` y variante `rust_uniform`;
  - `colonist_hair`: `[piece] slot = "hair"`, `on = ["colonist_body"]`,
    `bone = "head"`;
  - `colonist_top`: `[piece] slot = "top"`, `on = ["colonist_body"]`;
  - `colonist_a`: `level = "character"` con las tres como `children`.

## En positivo

| Paso | Resultado |
|---|---|
| `kiln check` | 0 errores y 0 avisos, con la combinación `colonist_a` incluida |
| `build` → `verify` → `publish` de las tres piezas | Las tres pasan `kiln`, `gltf_validator` y `godot_import`, y se publican en la versión 1 |
| `paint --variant rust_uniform` del cuerpo, y luego `verify` | Pasa |
| `kiln build --asset colonist_a` | Se rechaza (sale con 2): «no se monta: «colonist_a» es una combinación de personaje; Kiln la comprueba y se compone en el juego» |
| `asset.json` publicado | El cuerpo lleva `rig.bone_names` (9 huesos). El pelo lleva `piece {slot: hair, on: [colonist_body], bone: head}`. La chaqueta lleva `piece {slot: top, on: [colonist_body]}` y sus 9 `bone_names` |
| Componer en Godot leyendo solo lo publicado (`probe/compose.gd`) | Las 3 mallas de la chaqueta se atan al esqueleto del cuerpo y no queda ningún hueso por resolver (`unbound_binds=0`). `arm_l` gira con `walk`. El pelo cuelga de un `BoneAttachment3D` en el hueso que dice su `asset.json` |

Medido en Godot con los tests ignorados (`blender_colonist`):

- el pelo y la chaqueta montados coinciden con su fuente: diferencia
  < 0,001 m;
- el ancla `hand_l` es un `BoneAttachment3D` y sigue al hueso en 9 instantes
  de cada animación: diferencia < 0,001 m.

## En negativo

| Caso | Resultado |
|---|---|
| Chaqueta con el hueso `torso` desplazado 5 cm (`rig_colonist.py ... shifted`) | `verify` falla (sale con 2): «el hueso torso de la pieza colonist_top está a 0.0500 m de su sitio en el cuerpo colonist_body» |
| Combinación `colonist_b` con `colonist_hair` y `colonist_hair_b` | `check` falla (sale con 1): «las piezas «colonist_hair» y «colonist_hair_b» de la combinación «colonist_b» ocupan la misma ranura «hair» y ninguna otra la oculta» |

## Regresión

- **Hash estructural**: igual que en `main`. `main` se extrajo con
  `git archive` en una carpeta aparte y se compiló allí.

  | Asset | `main` | rama |
  |---|---|---|
  | `hoist` | `2828a7494f723500…` | `2828a7494f723500…` |
  | `crew_member` (K008) | `e97a4c980daa5773…` | `e97a4c980daa5773…` |

- **Tests ignorados**: pasan los 31 de `kiln-cli` (`blender_*` y
  `godot_*`), incluidos `blender_rig` y `blender_contract`.
- **Tests no ejecutados**: los dos de `godot_canonical` necesitan
  `KILN_CANONICAL_RECIPES` (los assets de ASTRA). Es un requisito del
  entorno, ajeno a K019.

## Límites que quedan

- **Tinte de la cara**: el tono de piel va horneado en el atlas, y una
  variante de Piel no tiñe la cara. Se decide con el maestro V3.
- **Capturas 40/60/80 px**: siguen en Rim, a la espera de que se decida la
  cámara.
- **Medida del ancla en `import_check.gd`**: comprueba que el
  `BoneAttachment3D` se actualiza. La garantía de que el ancla cuelga del
  hueso que pide la ficha la dan `glb_anchor` y `godot_anchor_bone`.

## Verificación independiente (T14)

Veredicto ámbar, sin hallazgos importantes. Probó casos que este e2e no
cubría y todos se comportan como dice la spec:

- pieza con `at`;
- chaqueta con `bone`;
- `bone` inexistente;
- `on` desconocido;
- combinaciones con `hides`, sin cuerpo y con dos cuerpos;
- pieza sin cuerpo montado.

De sus notas menores:

- **Arreglado**: `fit_findings` comparaba solo la posición de los huesos;
  ahora también el giro (> 0,05°).
- **Arreglado**: `piece_at` no miraba `turn`; ahora sí.
- **Queda**: una pieza que oculta su propia ranura permite repetirla en una
  combinación. El test lo da por bueno.
- **Queda**: un ancla con un `bone` inexistente la detecta `build`, no
  `check`, porque `check` no lee el GLB.
