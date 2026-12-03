# Intent: Kiln soporta el colono maestro modular de Rim (handoff de personajes V3)

- **Originator**: desarrollador de Rim (PO de Rim)
- **Date**: 2026-12-03
- **Status**: approved by product owner (2026-12-03, «Apruebo»)
- **Slug**: k019-modular-characters

## The problem, in the originator's words

> se hacen mejoras necesarias a kiln para poder soportar esta tarea

«Esta tarea» es el handoff `rim-handoff-colonos-v3.pdf` (V3 exploratoria,
03-12-2026, 12 páginas). Lo que pide al pipeline:

> Construir y validar un único colono maestro V3 en Blender. Convertirlo
> después en patrón para la composición y las variantes de Kiln. No ampliar
> el catálogo hasta que pase las pruebas de lectura y movimiento. (p. 1)

> Conservar identidad, ropa y equipo como datos separados. [...] Cada pieza
> declara slot, body_variant, rig_version, material_set, hides_slots y
> compatible_with. Una combinación incompatible se rechaza o usa una
> sustitución explícita; no se corrige silenciosamente. (p. 6)

> Anclajes hand_l y hand_r con orientación conocida. Verificar agarre, giro
> y que el equipo no herede escala accidental. (p. 6)

> Composición Kiln: seleccionar piezas, paletas y variantes [...]. Validar
> encajes y generar informe. La carga de mallas maestras, UV y rig es
> capacidad propuesta, no confirmada. (p. 8)

> Si Kiln todavía no admite el maestro: usar una importación manual
> controlada como prototipo de arte [...]. Solo después proponer soporte de
> mallas base, secciones variables, anclajes, UV/atlas y rig, en ese orden
> según las carencias reales. (p. 8)

> Matriz: 3 tamaños × 4 orientaciones × 3 fondos = 36 capturas por variante
> [...] Abrir los PNG de Godot al 100 %. (p. 9)

## Who it affects

Quien produzca personajes para Rim con Kiln (el desarrollador y sus
agentes). Rim es un simulador de colonia: decenas de colonos que combinan
cuerpo, cabeza, pelo, ropa y equipo, así que el camino se usará en cada
pieza nueva del catálogo. ASTRA usa el mismo Kiln para su técnico con rig
(K008), y no debe verse afectada.

## What happens if we do nothing

Lo observado en Rim el 2026-12-03 con el kit de colonos V2:

- Un asset hecho de otros assets (`kind = "asset"`) llega como una sola
  malla por pieza anidada: cuerpo, cabeza y pelo pierden sus segmentos. Un
  colono compuesto en Kiln no se puede animar; solo sirve de vista previa.
- Una pieza con esqueleto se acepta una vez, como `reuse` y sin cambiar de
  tamaño (K008). No hay forma de declarar qué ranura ocupa una pieza, qué
  oculta ni con qué es compatible, ni de comprobar combinaciones.
- La revisión de Kiln saca una vista «al tamaño del juego», pero no la
  matriz de 40/60/80 px que pide el handoff, ni en Godot.

Sin cambios, el maestro V3 entra en Rim fuera de Kiln (importación manual)
y la composición y su validación se hacen a mano en Godot, sin el informe
reproducible que pide el handoff.

## How we will know it is solved

El colono de prueba (cuerpo con rig rígido y UV de cara, un pelo y una
prenda, cada uno su asset) pasa por Kiln (build → verify → publish)
conservando rig, animaciones, UV y textura de cara; Kiln comprueba que las
piezas encajan con el cuerpo y rechaza una combinación declarada
incompatible con un mensaje que la nombra; y las piezas publicadas se
combinan en Godot sin perder segmentos ni animaciones. Qué de esto falla hoy
lo dirá la medición al empezar el diseño.

## Answers from the originator

- **Dónde se compone el colono** (2026-12-03): «A». En Godot, en tiempo de
  juego. Kiln valida y publica cada pieza suelta (cuerpo con rig, pelo,
  prendas, equipo) y comprueba que encajan entre sí; no produce un GLB por
  combinación.
- **Cuándo se cambia Kiln** (2026-12-03): «A». Ya, con un maestro de
  prueba: un colono mínimo hecho por script en Blender, con rig rígido, UV
  de cara y dos piezas sueltas (pelo y prenda). Se mide qué conserva Kiln en
  build → verify → publish y la spec cubre solo lo que falle, como el
  humanoide mínimo de K008. El maestro artístico V3 no hace falta para esta
  entrega.

## Open questions
- **Contrato de piezas**: ¿los campos `slot`, `hides_slots`,
  `compatible_with`, `rig_version` los declara la ficha de Kiln, el kit o
  los datos de Rim?
- **Capturas 40/60/80 en Godot**: Kiln solo lanza Godot sin ventana, que no
  dibuja. ¿Entra en Kiln (contenedor con pantalla virtual, como ASTRA) o se
  queda en Rim?
- **Cámara de Rim**: sin cámara ni inclinación decididas, los tamaños de la
  matriz no son comprobables.
- **Variantes pintadas de un asset con rig** (`paint`): K008 las dejó fuera;
  el handoff las necesita (paletas por colono).
- **Datos que faltan**: el maestro V3 aún no existe; no se ha medido qué
  conserva Kiln de una malla de Blender con UV de cara y atlas de
  expresiones.

---
Next stage: Design reads this file and writes `spec.md`.
Requires product owner approval.
