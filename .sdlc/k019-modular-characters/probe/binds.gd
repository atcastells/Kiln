extends SceneTree
func _init() -> void:
	var top: Node = load("res://probe_top.glb").instantiate()
	for m in top.find_children("*", "MeshInstance3D", true, false):
		var s: Skin = m.skin
		var names := []
		for i in s.get_bind_count(): names.append(s.get_bind_name(i))
		print("BIND ", m.name, " ", names)
	quit(0)
