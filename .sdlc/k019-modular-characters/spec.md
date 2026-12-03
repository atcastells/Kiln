# Spec: piezas de personaje modular que encajan en un cuerpo con rig (K019)

- **Derived from**: `intent.md`
- **Status**: approved
- **Approved by**: product owner (Aaron Castells, 2026-12-03, «apruebo»; acepta la propuesta de la pregunta abierta: combinaciones de referencia como fichas)

## Lo medido (2026-12-03)

Colono de prueba hecho con `bpy` (`probe/probe_colonist.py`):

- **Cuerpo**: rig rígido de 9 huesos (`pelvis`, `torso`, `head`, `arm_l/r`,
  `hand_l/r`, `leg_l/r`) y 12 mallas por segmento, cada una con peso 1,0 a
  un hueso. Cabeza con UV de cara sobre un atlas PNG de 64×32 con dos
  expresiones y filtro `Closest`. Acciones `idle` y `walk`.
- **Pelo**: malla rígida sin rig, modelada en el marco del cuerpo.
- **Chaqueta**: tres mallas con piel sobre los mismos 9 huesos, sin
  acciones.

Herramientas: Blender 5.2.3, Godot 4.7.1, glTF Validator 2.0.0-dev.3.10 y
Kiln en `6950256`. Todo se probó en una copia de `examples` fuera de los
repos. Las fichas y los guiones están en `probe/`.

| Paso | Resultado |
|---|---|
| Exportar la pieza (`kiln godot`) | Se conservan la `skin` de 9 huesos, los 12 segmentos con nombre, `idle`/`walk`, `TEXCOORD_0`, la imagen PNG y el muestreo *nearest* (`magFilter 9728`). |
| `build`, `verify` y `publish` del cuerpo | Se conserva todo lo anterior. Los materiales salen como `body/<zona>`. Pasan las tres comprobaciones. |
| `paint` del cuerpo, base y variante `rust_uniform` | Se conservan rig, clips, cara y muestreo. La variante cambia Uniforme y Piel. `publish` exige volver a verificar el GLB repintado, que es lo correcto. |
| Pelo (rígido) | Se une en una malla, lo que vale para una pieza rígida. **Se recentra por la base**: con `at = [0, 1.42, 0]` queda 3 cm más alto y 1 cm desplazado en Z respecto al marco del cuerpo. |
| Chaqueta con `at = [0, 0.67, 0]` | Pasa `build` y `verify`. En Godot, **su esqueleto queda desplazado 0,67 m del cuerpo**. Nada avisa. |
| Chaqueta con `at = [0, 0, 0]` | Encaja: el desfase de huesos en reposo frente al cuerpo es 0,0. Los `bind_name` de la piel son los nombres de hueso del cuerpo, así que Godot puede atarla al esqueleto del cuerpo. |
| Chaqueta declarando `animations` | `verify` falla («la animación 'idle' está declarada y no está en el GLB»). Una prenda no trae clips: los toma del cuerpo. |
| Chaqueta sin `animations` | Pasa, pero `verify` ya no exige `skins`. Una prenda que perdiera la piel pasaría sin aviso. |
| `slot = "hair"` y `compatible_with` en `[asset]` | `kiln check` da 0 errores: los campos que no conoce se ignoran en silencio (`Asset` no tiene `deny_unknown_fields`). |
| Ancla `hand_l` (`[[anchors]]`, clase `hand` con `fits = ["grip"]`) | Sale como nodo vacío hijo de la raíz. Durante `walk` **se queda quieta** mientras el hueso `hand_l` se mueve: no sigue al hueso. |

Conclusiones:

1. **El rig, la UV, el atlas y las variantes ya funcionan.** El cuerpo con
   cara sale de Kiln íntegro. La pregunta abierta del intent sobre `paint`
   con rig queda resuelta: funciona.
2. **Lo que falta es la relación entre piezas.** Kiln trata cada pieza como
   un asset suelto:
   - no sabe que la chaqueta va sobre `probe_body`;
   - no comprueba que sus huesos sean los del cuerpo;
   - no conserva el marco común: recentra la pieza rígida y desplaza la
     pieza con rig;
   - no rechaza ninguna combinación.
3. **Las anclas existentes no sirven para la mano.** Son estáticas en el
   marco del asset. Su mecanismo de clases (`fits`) sí sirve como modelo de
   compatibilidad.

## Requirements

| # | Requirement | Traces to (intent) | Acceptance criterion |
|---|-------------|--------------------|----------------------|
| R1 | Una ficha declara que es una pieza de personaje: su ranura, los cuerpos en los que encaja, las ranuras que oculta y, si es rígida, el hueso del que cuelga | «Cada pieza declara slot, body_variant, rig_version, [...] hides_slots y compatible_with» | `[piece] slot = "hair", on = ["probe_body"], hides = [], bone = "head"` se lee. Un campo desconocido dentro de `[piece]` es un error de `check`. Una ficha sin `[piece]` se comporta como hoy. |
| R2 | Una pieza con `on` conserva el marco del cuerpo: no se recentra ni se desplaza | «Kiln comprueba que las piezas encajan con el cuerpo» | El pelo y la chaqueta de prueba, montados, quedan en Godot donde estaban en Blender (diferencia < 0,001 m). Una pieza con `on` y un `at` distinto de `[0, 0, 0]` es un error de `check` que lo explica. |
| R3 | `verify` comprueba que una pieza con piel encaja en el esqueleto de cada cuerpo de `on` | ídem | Error que nombra pieza, cuerpo y hueso si un hueso de la pieza falta en el cuerpo o tiene otra pose de reposo (> 0,0001 m). Una pieza con piel que pierde la `skin` hace fallar `verify` aunque no declare `animations`. Error si `bone` no existe en el cuerpo. |
| R4 | Kiln rechaza una combinación incompatible con un mensaje que la nombra | «rechaza una combinación declarada incompatible con un mensaje que la nombra» | Una combinación declarada (ver Design) con dos piezas en la misma ranura no oculta, o con una pieza cuyo `on` no incluye al cuerpo, es un error de `check` que nombra la combinación, las piezas y la regla. Una combinación válida pasa. |
| R5 | Un ancla puede ir atada a un hueso y lo sigue | «Anclajes hand_l y hand_r con orientación conocida» | `[[anchors]] bone = "hand_l"` sale en el GLB como hijo del nodo del hueso, con su `at` y `turn` relativos al hueso. En Godot sin ventana sigue a `hand_l` durante `walk` (diferencia < 0,001 m en 9 instantes). Sin `bone`, se comporta como hoy. |
| R6 | `asset.json` publica el contrato de la pieza para que el juego componga | «las piezas publicadas se combinan en Godot» | `asset.json` lleva `piece` (`slot`, `on`, `hides`, `bone`) y, si hay rig, los nombres de los huesos. El ensayo de Godot de `probe/compose.gd`, leyendo solo lo publicado, compone cuerpo + chaqueta + pelo y la chaqueta se mueve con `walk`. |
| R7 | El recorrido queda demostrado y documentado | «El colono de prueba [...] pasa por Kiln» | `e2e.md` con el colono de prueba: en positivo, con una chaqueta desplazada que falla y con una combinación incompatible que falla. README y `skills/asset` describen `[piece]`, `bone` y las combinaciones. |

## Design

Se amplía lo que ya hay y no se añade un camino nuevo. La pieza sigue
siendo un asset con su ficha, su build, su verify y su publish (decisión A
del intent: no se produce un GLB por combinación).

- **Dónde vive el contrato** (pregunta abierta del intent): **en la ficha de
  Kiln**, en una tabla `[piece]` con `deny_unknown_fields`. Kiln es quien
  puede comprobarlo al montar. Rim lo lee de `asset.json`.
  - `rig_version` no se declara: es el conjunto de huesos con su reposo, y
    R3 lo compara directamente. Así no puede desincronizarse.
  - `body_variant` es el `on`: los ids de los cuerpos.
  - `material_set` son las `[[variants]]` que ya existen.
- **`spec.rs`**: `Piece { slot, on, hides, bone }` opcional en `Spec`.
  `Anchor` gana `bone: Option<String>`.
- **`assemble.py`**:
  - con `piece.on`, una pieza rígida se une como hoy pero sin
    `base_to_origin`;
  - una pieza con rig ya no se recentra (K008); se le impide el `at`
    distinto de cero;
  - un ancla con `bone` se crea con `parent_type = 'BONE'` y se exporta como
    hijo del hueso. Hay que comprobar que el exportador de glTF de Blender
    lo hace así; si no, se coloca en la jerarquía al exportar.
- **`check.rs`**:
  - errores de R1 y R2;
  - combinaciones de R4. Una combinación es una ficha de nivel superior
    que ya existe: `[asset] level = "character"` con
    `children = ["probe_body", "probe_hair", "probe_top"]`. Se comprueba:
    un solo cuerpo, cada pieza con `on` que lo incluye, y ranuras sin
    repetir salvo las que oculta `hides`.
  - Esto no monta nada: la composición sigue siendo de Godot.
- **`validate.rs`**:
  - R3 compara los nodos de hueso (nombre, reposo) del GLB de la pieza con
    los del GLB montado de cada cuerpo de `on`;
  - si el cuerpo no está montado, es un aviso, no un error.
- **`import_check.gd`**: con anclas de hueso, mide que sigan al hueso en 9
  instantes de cada animación (el mismo muestreo de K008).
- **`asset.rs`**: bloque `piece` en `asset.json`. Se omite si no hay
  `[piece]`, para que el hash y el contrato de los assets actuales no
  cambien.

No se mueven datos fuera de la máquina: todo son ficheros locales del
proyecto.

## Policy applied

- **Personal data**: none
- **Sensitive business data**: none
- **Credentials**: none
- **Decisions about people / high risk**: no

## Out of scope

- **Capturas 40/60/80 px en Godot**: siguen sin cámara de Rim decidida y
  Kiln no tiene Godot con ventana. Quedan en Rim hasta que se decidan.
- **Componer en Godot**: es de Rim. Kiln publica y comprueba; `compose.gd`
  es solo el ensayo de R6.
- **Cambiar de expresión** (desplazar la UV a otra celda del atlas): se hace
  en tiempo de juego, en Rim.
- **Teñir la cara con la piel**: el atlas trae el tono de piel horneado, y
  una variante de Piel no lo cambia. Ver Risks.
- Redireccionar animaciones entre esqueletos distintos y varias versiones
  de rig a la vez.
- Formas clave e IK.
- Un modo estricto para los campos desconocidos de `[asset]`: rompería
  fichas existentes. Solo `[piece]` es estricta.

## Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| El exportador de glTF no escribe un vacío con padre de tipo hueso como hijo del nodo del hueso | R5 no se cumple como se ha diseñado | Medirlo primero, en la tarea 1 del plan. Si falla, `export_piece`/`assemble` reparenta el nodo al exportar. |
| La cara horneada no casa con las variantes de piel | Colonos con cara de otro tono | Convención de arte: el atlas en gris claro y la zona `Face` teñida por la paleta (`baseColorFactor` multiplica la textura). Se decide con el maestro V3; no bloquea K019. |
| Quitar el recentrado cambia el montaje de assets actuales | Regresión en ASTRA y en los kits de Rim | Solo se aplica con `[piece]`. El hash estructural de `hoist` y el `crew_member` de K008 deben quedar idénticos. |
| Comparar el reposo depende de que el cuerpo esté montado antes | `verify` de una pieza falla o avisa según el orden | Aviso, no error, cuando falta el cuerpo. `check` de la combinación lo recuerda. |

## Open questions for approval

- **Combinaciones como fichas `level = "character"`**: ¿basta con declarar
  algunas combinaciones de referencia en Kiln, o Rim tiene que poder
  preguntar a Kiln por cualquier combinación en tiempo de diseño (un
  comando `kiln fit body pieza...`)? La spec propone lo primero.

---
Next stage: Build reads this file and writes `plan.md`.
Requires product owner approval.
