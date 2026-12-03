extends SceneTree
func _init() -> void:
	var body: Node3D = load("res://body_anchor.glb").instantiate(); root.add_child(body)
	await process_frame
	var a: Node3D = body.find_child("anchor_hand_l", true, false)
	print("T1 parent=", a.get_parent().name, " (", a.get_parent().get_class(), ") rest pos=", a.global_position)
	var sk: Skeleton3D = body.find_children("*", "Skeleton3D", true, false)[0]
	var ap: AnimationPlayer = body.find_children("*", "AnimationPlayer", true, false)[0]
	var bi := sk.find_bone("hand_l")
	var off0: Transform3D = (sk.global_transform * sk.get_bone_global_pose(bi)).affine_inverse() * a.global_transform
	var worst := 0.0; var moved := 0.0
	for k in 9:
		ap.play("walk"); ap.seek(ap.current_animation_length * k / 8.0, true)
		await process_frame
		var bone_t: Transform3D = sk.global_transform * sk.get_bone_global_pose(bi)
		var expect: Vector3 = (bone_t * off0).origin
		worst = max(worst, expect.distance_to(a.global_position))
		moved = max(moved, a.global_position.distance_to(Vector3(0.305, 0.55, 0)))
	print("T1 worst=", snappedf(worst, 0.00001), " moved=", snappedf(moved, 0.001))
	quit(0)
