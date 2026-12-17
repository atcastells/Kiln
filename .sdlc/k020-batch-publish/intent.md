# Intent: montar, verificar y publicar varias piezas de una vez (K020)

- **Origen**: tarjeta TL-02 del tablero de ASTRA (2026-12-17).
- **Problema**: cada pieza pasa por tres órdenes seguidas (`build`, `verify`,
  `publish`), una detrás de otra. En CHAR-09, rehacer 18 peinados y publicar
  10 accesorios supuso más de 10 minutos de espera sin ninguna decisión.
- **Medido el 2026-12-17** (`crew_base_hair_coleta_female`, Mac de 16
  núcleos y 48 GB): montar 35,2 s (Blender, ~94 % de un núcleo; arrancar
  Blender cuesta 1,9 s), verificar 12,0 s (validador y dos arranques de Godot
  en un proyecto de prueba propio) y la importación de Godot del juego al
  publicar 4,4 s sin nada que reimportar. Unos 52 s por pieza, de los que
  ~47 s pueden ir en paralelo.
- **Objetivo**: una orden que acepta varias piezas, o un patrón
  (`crew_base_hair_*`). Monta y verifica en paralelo y hace una sola
  importación de Godot al final. La tanda de CHAR-09 (28 piezas) tarda menos
  de 3 minutos.
- **Fuera**: los assets de receta (`[generator]`, `kiln generate`), que ya se
  generan en Godot sin Blender; la página web de Kiln.
