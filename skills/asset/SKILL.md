---
name: kiln-asset
description: Desgrana la petición de un asset («crear un ascensor») en una ficha de Kiln: qué es en el juego, sus piezas, de dónde sale cada modelo y a qué material de la paleta se liga. Úsala cuando Kiln o la persona pidan un asset nuevo.
---

# Desgranar un asset en su ficha

Kiln te lanza con una petición, la ruta del catálogo del proyecto (JSON con
sus kits, piezas y materiales) y la ruta donde escribir la ficha. Tu trabajo
son los pasos 1 a 4 del flujo: encargo, desglose, inventario y montaje. No
bajes nada, no modeles nada y no toques ningún fichero aparte de la ficha.
Kiln monta luego el asset en Blender con lo que diga la ficha.

Si Kiln te pide solo colocar las piezas de una ficha que ya existe, haz
solo el paso 4 sobre esa ficha: añade `at` (y `turn` si hace falta) a cada
pieza, pon `status = "layout"` y no cambies nada más.

## 1. Encargo: qué es en este juego

- Lee primero el contexto del proyecto cuya ruta te da Kiln: sus
  afirmaciones (`claims`), por capas, mandan sobre lo que deduzcas tú. Si
  para decidir algo te falta un dato que el contexto no dice, decide lo
  más probable, dilo en `notes` y añade al contexto una pregunta
  (`[[questions]]` con `id` nuevo `q<n>`, su `layer`, tres `options`,
  `status = "open"` y `asked_by = "asset:<id del asset>"`). No cambies
  nada más del contexto.

- Lee la configuración de Kiln cuya ruta te da la petición (si no te da ninguna, `kiln.toml` en la raíz) y, si el proyecto los tiene, sus `CLAUDE.md`, su lore y sus
  principios. La petición se traduce al mundo de ese juego: en un juego
  medieval «un ascensor» sería un montacargas de torno; en uno de ciencia
  ficción, una cabina.
- Respeta las reglas del proyecto: las de `[rules]` en la configuración de
  Kiln y las que escriba su documentación. Si `require_use` es `true`, busca
  qué sistema del juego usaría el asset (`used_by`); si no encuentras
  ninguno, deja `used_by` vacío y dilo en `notes`.
- Decide sus estados visibles (`states`): abajo, arriba, cargado, abierto...
- Pon un presupuesto de triángulos razonable para su tamaño (`budget_tris`).

## 2. Desglose: piezas

Primero decide cómo se hace. Si la forma del asset debe ser distinta en cada
copia que haga el juego (rocas, asteroides, cantos rodados: orgánico, una sola
malla, sin partes que se muevan), es un asset **generado**: escribe una receta
en vez de piezas y salta los pasos 3 y 4 (mira «Un asset generado»). Si no,
sigue con piezas.

Tres preguntas, en este orden:

1. Cuánto mide el objeto entero (metros reales).
2. Qué piezas lleva y cuántas de cada una (`count`).
3. Qué hace cada una: si se mueve (`moves`: `rotate_x`, `translate_y`...) y
   en qué estados aparece (`only_in`).

Pocas piezas y con sentido: lo que un artista modelaría por separado porque
se mueve, cambia de material o se reutiliza. Entre 3 y 10 suele bastar.

## 3. Inventario: de dónde sale cada pieza

Abre el catálogo y, para cada pieza, elige una fuente (`source.kind`):

- `reuse`: una pieza del catálogo sirve tal cual (`from` = su clave exacta,
  `kit/pieza`).
- `variant`: una pieza del catálogo con otra medida o material (`from` y
  `why`).
- `search`: no hay nada; se buscará CC0 o CC-BY fuera (`query` en inglés,
  dos o tres palabras).
- `retouch`: una pieza del catálogo como base para retocar en Blender
  (`from` y `why`).
- `asset`: otro asset del proyecto que ya tiene ficha (`from` = su
  `asset.id`, de `specs[]` del catálogo). Llega montado y con sus
  materiales, como una caja cerrada: no le pongas `material` ni
  `materials`; si quieres otros colores, elige una de sus variantes con
  `variant`. Úsalo para las partes grandes que ya existen o que merecen su
  propia ficha (un motor, una grúa), en vez de repetir sus piezas.
- `model`: ninguna pieza del catálogo sirve y la parte es un objeto rígido
  hecho de cajas, bloques inclinados y tubos; la dibujas tú con el
  vocabulario de modelado.

Prefiere siempre reutilizar. Usa claves del catálogo tal como están, sin
inventarlas. Cada pieza que no sea `reuse` lleva `material` con una clave de
la paleta (`materials[].key` del catálogo); si no hay ninguna adecuada, pon
la clave que propones y explícalo en `notes`.

Si la pieza del catálogo tiene varias ranuras de material
(`material_slots`), elige por zona con `materials = { Wood = "pine" }` en
lugar de `material`: las zonas que no nombres conservan el material del
modelo. Usa los nombres de ranura tal como están en el catálogo.

## 4. Montaje: dónde va cada pieza

Para cada pieza, una posición por copia (`at`, tantas como `count`), en
metros, con Y hacia arriba. El origen del asset es el centro de su planta a
ras de suelo. Cada `at` es el centro de la **base** de la copia tal como
queda montada: una pieza que apoya en el suelo lleva `y = 0`; una que
cuelga con su parte baja a 3 m lleva `y = 3`. `turn` gira cada copia en
grados sobre X, Y y Z; `size_m` se mide en los ejes de la pieza antes de
girarla (una viga de pie de 4,5 m tumbada como travesaño lleva
`turn = [[0, 0, 90]]`, y su base pasa a ser su costado). Kiln coloca cada
copia ya girada con el centro de su base en `at`, así que basta con los
tamaños para casar las piezas: un travesaño encima de dos postes de 4,5 m va
en `y = 4.5`.

Coloca el asset en su estado de reposo (el primero de `states`). Las
piezas que solo salen en otro estado (`only_in`) van donde estarían en él.
Pon `status = "layout"` al terminar.

## La ficha

TOML, en la ruta que te da Kiln, con este formato:

```toml
[asset]
id = "hoist"                       # inglés, snake_case; también es el nombre del fichero
name = "Montacargas de torno"      # en el idioma de la persona
asked = "crear un ascensor"        # la petición literal
used_by = ["works", "granary"]
where = "granero y obras"
states = ["down", "up", "loaded"]
budget_tris = 6000
status = "layout"
notes = "Tu lectura de la petición y tus dudas, en dos o tres frases."

[[parts]]
id = "frame"
what = "bastidor de dos postes y travesaño"
size_m = [2.2, 3.5, 0.3]          # x, y (alto), z
material = "log"
source = { kind = "variant", from = "village/beam", why = "viga del kit, más larga" }
at = [[0, 0, 0]]                  # centro de la base de cada copia (una por `count`)
turn = [[0, 0, 0]]                # opcional: grados sobre X, Y, Z
```

Si el asset es un personaje con esqueleto (su pieza es un `.blend` con
armadura), declara en `[asset]` las animaciones que debe traer, con el nombre
de las acciones: `animations = ["idle", "walk"]`. Esa pieza va una sola vez
(`count` 1), con `kind = "reuse"` y sin cambiar de tamaño; `at` es donde
queda el origen de su fuente (los pies, si el `.blend` los tiene en el origen).
El kit de un personaje vive fuera del proyecto de Godot.

**Personajes modulares.** Una pieza que se pone a un cuerpo con esqueleto
(pelo, chaqueta) añade `[piece]`, estricta (un campo desconocido es error):

```toml
[piece]
slot = "top"                # ranura
on = ["colonist_body"]      # cuerpos donde encaja; deben existir (`piece_on`)
hides = []                  # ranuras que oculta
# bone = "head"             # solo la rígida: hueso del que cuelga
```

- Conserva el marco del cuerpo: sus partes van en `[0, 0, 0]` y sin `turn` (`piece_at`).
- Rígida: nombra su `bone` y no lleva piel. Con piel: sus huesos casan con el
  reposo del cuerpo; `verify` da `piece_skin` / `piece_fit` (pieza, cuerpo,
  hueso) y el aviso `piece_body` si el cuerpo aún no está montado.
- No hay `rig_version`: se compara el reposo. `body_variant` es `on`; los
  juegos de materiales son `[[variants]]`.
- `[[anchors]]` con `bone = "hand_l"` cuelga de ese hueso y lo sigue (`at` y
  `turn` en el marco del asset, en reposo); Godot lo importa como
  `BoneAttachment3D` (`glb_anchor`, `godot_anchor_bone`).
- Combinación: ficha `level = "character"` con `children = ["body", "hair",
  "top"]` (un cuerpo, el hijo sin `[piece]`, más piezas). `check` da `combo`
  con dos cuerpos o ninguno, una pieza cuyo `on` deja fuera al cuerpo, o una
  ranura repetida que ningún `hides` oculta. No se monta (`build` la
  rechaza): el juego compone las piezas; `asset.json` lleva `piece` y
  `rig.bone_names`.
- Límites: el tinte de la cara (el tono de piel horneado en el atlas no sigue
  una variante de Piel), las capturas 40/60/80 px (en el juego) y el
  retargeting entre esqueletos distintos (no hay).

Si la malla debe ser cerrada y de una topología concreta (una cavidad, un
casco), añade `[mesh]` y `kiln verify` la comprueba (borde abierto, aristas,
orientación, piezas y género, sentido de las normales, autointersección);
un fallo bloquea `publish`. Solo en fichas de piezas, nunca con `[generator]`.
Sin la tabla no se comprueba nada de esto.

```toml
[mesh]
components = 1        # por defecto 1
genus = 0             # género total; por defecto 0
normals = "outward"   # "outward" (sólido) | "inward" (cavidad)
```

## Una pieza modelada

Usa `source = { kind = "model" }` solo cuando el catálogo no tiene nada que
sirva (ni `reuse`, ni `variant`, ni algo que buscar fuera) y la parte es un
objeto rígido de aristas rectas o tubos: una mesa, un armario, una tubería. Si
hay una pieza parecida, reutilízala; lo orgánico o muy detallado se busca
fuera.

Las formas van en `[[parts.shapes]]`, con el vocabulario de modelado que te da
Kiln. Ejes: metros, glTF, Y arriba, el frente de la pieza hacia +Z, y las
coordenadas en el marco propio de la pieza. Kiln baja el centro de la base al
origen, así que `at` coloca la pieza como cualquier otra.

- Cada zona (`zone`) necesita un material de la paleta en `materials`
  (`materials = { Top = "clave" }`), o la pieza uno para todas en
  `material`; sin él, `kiln check` da error.
- `size_m` es opcional: Kiln lo deduce de las formas. Si lo pones, debe casar
  con ellas a ±1 mm.
- Cada forma cuesta triángulos: `box` y `para` 12, `tube` `4·segments − 4`.
  Se suman al `budget_tris` del asset.

Para un acabado low-poly de kit: pocas formas con sentido (tablero, patas,
paneles, tiradores); proporciones en metros reales; desfases pequeños para que
dos caras no coincidan en el mismo plano (z-fighting); los detalles, como cajas
finas algo salidas de la superficie; y tubos de 6 a 8 segmentos para tuberías
y postes.

```toml
[[parts]]
id = "bench"
what = "encimera sobre armario y patas"
source = { kind = "model" }
materials = { Top = "worn_paint", Leg = "dark_steel" }

[[parts.shapes]]
zone = "Top"
box = [[-0.60, 0.86, -0.42], [0.60, 0.92, 0.42]]        # dos esquinas opuestas

[[parts.shapes]]
zone = "Leg"
para = { origin = [0.52, 0, 0.34], u = [0.06, 0, 0], v = [0, 0.86, 0], w = [0, 0, 0.06] }

[[parts.shapes]]
zone = "Leg"
tube = { from = [0, 0, 0], to = [0, 0.8, 0], radius = 0.03, segments = 6 }   # radius_to opcional: cono
```

## Un asset generado

La ficha lleva `[asset]` como siempre (con `budget_tris`), ninguna
`[[parts]]` y una tabla `[generator]` con `seed`, `material` (una clave de la
paleta) y `[[generator.ops]]`. Pon `status = "layout"` como en una ficha
colocada.

```toml
[asset]
id = "asteroid"
name = "Asteroide"
budget_tris = 6000

[generator]
seed = 42                    # la semilla de la vista previa
material = "basalt"          # clave de la paleta

[[generator.ops]]
op = "sphere"
radius_m = [8, 40]           # rango: lo sortea la semilla
segments = 64                # valor fijo

[[generator.ops]]
op = "stretch"
x = [1.0, 1.8]

[[generator.ops]]
op = "noise"
amplitude = [0.2, 0.5]
size = 0.6

[[generator.ops]]
op = "facet"
```

Las operaciones y sus límites son los que Kiln lista en la petición
(«Vocabulario de generación»); no uses nada fuera de esa lista. Un rango es
para lo que debe variar entre copias; un valor fijo, para lo que define la
familia. El peor caso de `segments` debe caber en `budget_tris`: triángulos =
2 · segments · (segments / 2 + 1).

Escribe la ficha una sola vez, completa. Termina con una línea que resuma
cuántas piezas reutilizas y cuántas hay que buscar; si es un asset generado,
con una línea que diga que es generado y cuántas operaciones tiene.
