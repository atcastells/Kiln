# T1: ancla atada a un hueso (medida, 2026-12-03)

- **Datos**: medida real; Blender 5.2.3, Godot 4.7.1, cuerpo de `probe/probe_colonist.py`.
- **Coste**: ~5 min, 4 llamadas.
- **Guiones**: `probe/bone_anchor.py` y `probe/anchor_follow.gd`.

| Intento | glTF | Godot en reposo | Sigue a `hand_l` en `walk` (9 instantes) |
|---|---|---|---|
| Vacío con `parent_type = 'BONE'`, colocado con `matrix_world` con el rig en pose | Hijo del nodo `hand_l`, que es un hueso de la `skin` | `BoneAttachment3D` en `(0,319, 0,607, -0,225)`: **0,23 m fuera** | Sí, error 0,0 |
| El mismo, con `matrix_parent_inverse` identidad y `matrix_basis = (rig @ bone.matrix_local @ T(0, length, 0))⁻¹ @ deseado` | Ídem | `(0,305, 0,55, 0,0)`: **exacto** | Sí, error 0,0 |

**Causa del desfase**: el primer intento colocó el ancla con el cuerpo en la
pose de la acción activa, no en reposo. El exportador escribe la posición
local respecto al reposo del hueso, y el hijo de un hueso cuelga de su cola.

**Decisión de diseño para T8**: `assemble.py` crea el vacío con padre de tipo
hueso y le pone `matrix_parent_inverse` identidad y `matrix_basis` calculado
contra la cola del hueso en reposo (`bone.matrix_local`), nunca contra la
pose. El `at` y el `turn` de la ficha se leen en el marco del asset (pies en
el origen), igual que las anclas de hoy. No hace falta posprocesar el glTF.

**Para T10**: Godot importa el ancla como `BoneAttachment3D` con el nombre
del hueso. `import_check.gd` puede medir el ancla contra
`get_bone_global_pose` en 9 instantes, como hace `probe/anchor_follow.gd`.
