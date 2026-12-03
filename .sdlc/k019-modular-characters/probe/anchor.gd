extends SceneTree
func _init() -> void:
	var body: Node3D = load("res://probe_body.glb").instantiate(); root.add_child(body)
	await process_frame
	var a: Node3D = body.find_child("anchor_hand_l", true, false)
	print("ANCHOR parent=", a.get_parent().name, " class=", a.get_parent().get_class(), " pos=", a.global_position)
	var sk: Skeleton3D = body.find_children("*", "Skeleton3D", true, false)[0]
	var ap: AnimationPlayer = body.find_children("*", "AnimationPlayer", true, false)[0]
	ap.play("walk"); ap.seek(0.25, true); sk.force_update_all_bone_transforms() if sk.has_method("force_update_all_bone_transforms") else null
	await process_frame
	var hb: Vector3 = (sk.global_transform * sk.get_bone_global_pose(sk.find_bone("hand_l"))).origin
	print("ANCHOR after walk pos=", a.global_position, " hand_l bone=", hb)
	quit(0)
