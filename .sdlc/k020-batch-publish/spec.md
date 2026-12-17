# Spec: tanda de piezas (K020)

- **Derived from**: `intent.md`

## Requisitos

- **R1 — Selección.** `kiln batch --project DIR --assets LISTA` acepta ids y
  patrones con `*` separados por comas. Un patrón que no casa con ninguna
  ficha es un error y no se hace nada. Una ficha de receta (`[generator]`)
  en la selección es un error que la nombra. La lista se resuelve en orden
  alfabético y sin repetidos.
- **R2 — Pasos.** `--steps build,verify,publish` (por defecto los tres, en
  ese orden). Una pieza solo pasa al paso siguiente si el anterior le fue
  bien.
- **R3 — Montaje en paralelo.** Primero se exportan una sola vez los `.blend`
  que usa la tanda. Después se montan en serie las fichas compartidas que
  estén desfasadas (por ejemplo, el cuerpo sobre el que van los peinados).
  Por último se montan las piezas pedidas, hasta `--jobs N` a la vez (por
  defecto, la mitad de los núcleos; `[tools] jobs` en `kiln.toml` lo
  cambia). Ninguna ficha se monta dos veces en la misma tanda.
- **R4 — Verificación en paralelo.** Con el mismo límite. Cada pieza usa su
  proyecto de prueba de siempre (`<cache>/verify/<id>`).
- **R5 — Una importación.** `publish` copia todo lo verificado y lanza una
  sola importación de Godot del juego. Cada pieza cuya `.import` aparece
  escribe su contrato y sube de versión; la que Godot no importó conserva la
  versión publicada anterior, como hoy.
- **R6 — Fallos independientes.** Si una pieza falla, las demás siguen. Al
  final sale una tabla por pieza (paso alcanzado, resultado, primera línea
  del error) y el código de salida es 1 si alguna falló. El registro de cada
  pieza sigue en `<build>/<id>/.kiln/logs/`.
- **R7 — MCP.** La herramienta `batch` (mismos argumentos) devuelve un solo
  trabajo que se sigue con `job`; su resultado es la misma tabla.
- **R8 — Mismo resultado.** El GLB montado y el contrato publicado de una
  pieza son los mismos que con `build`, `verify` y `publish` sueltos (mismo
  hash estructural).

## Fuera de alcance

Recetas (`generate`), `paint` y `review` en tanda; la página web.
