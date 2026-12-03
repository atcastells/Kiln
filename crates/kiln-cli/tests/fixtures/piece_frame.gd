# Test fixture: where two imported GLBs of the same piece sit, and the bone anchors of the second.
#   godot --headless --path <project> --script piece_frame.gd -- res://a.glb res://b.glb out.json
# out.json: { delta_m, anchors: { name: { parent_class, follow_m } } }
# delta_m: the largest difference between the corners of the two boxes (all meshes, at rest).
# follow_m: how far each anchor strays from its bone at 9 instants of each animation.
extends SceneTree


func _box(root: Node) -> AABB:
	var box := AABB()
	var first := true
	for m in root.find_children("*", "MeshInstance3D", true, false):
		var b: AABB = (m as MeshInstance3D).global_transform * (m as MeshInstance3D).get_aabb()
		box = b if first else box.merge(b)
		first = false
	return box


func _anchors(root: Node) -> Dictionary:
	var out := {}
	var players := root.find_children("*", "AnimationPlayer", true, false)
	for a in root.find_children("anchor_*", "Node3D", true, false):
		var parent := a.get_parent()
		var follow := 0.0
		if parent is BoneAttachment3D and not players.is_empty():
			var sk: Skeleton3D = root.find_children("*", "Skeleton3D", true, false)[0]
			var bone := sk.find_bone((parent as BoneAttachment3D).bone_name)
			var off: Transform3D = (sk.global_transform * sk.get_bone_global_pose(bone)).affine_inverse() * (a as Node3D).global_transform
			var player: AnimationPlayer = players[0]
			for anim in player.get_animation_list():
				player.play(anim)
				for k in 9:
					player.seek(player.current_animation_length * k / 8.0, true)
					await process_frame
					var want: Vector3 = (sk.global_transform * sk.get_bone_global_pose(bone) * off).origin
					follow = max(follow, want.distance_to((a as Node3D).global_position))
		out[a.name] = {"parent_class": parent.get_class(), "follow_m": follow}
	return out


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var a: Node = (load(args[0]) as PackedScene).instantiate()
	var b: Node = (load(args[1]) as PackedScene).instantiate()
	get_root().add_child(a)
	get_root().add_child(b)
	await process_frame
	var ba := _box(a)
	var bb := _box(b)
	var delta: float = max((ba.position - bb.position).length(), (ba.end - bb.end).length())
	var report := {"delta_m": delta, "anchors": await _anchors(b)}
	var f := FileAccess.open(args[2], FileAccess.WRITE)
	f.store_string(JSON.stringify(report))
	f.close()
	quit(0)
