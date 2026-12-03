extends SceneTree
# Composes the published colonist the way the game would, reading only the published files:
# the top's meshes are bound to the body's skeleton, the hair hangs from the bone its asset.json names.
func _init() -> void:
	var body: Node3D = load("res://colonist_body.glb").instantiate(); root.add_child(body)
	var sk: Skeleton3D = body.find_children("*", "Skeleton3D", true, false)[0]
	var ap: AnimationPlayer = body.find_children("*", "AnimationPlayer", true, false)[0]
	var top: Node3D = load("res://colonist_top.glb").instantiate()
	var unbound := 0
	for mi in top.find_children("*", "MeshInstance3D", true, false):
		var m := mi as MeshInstance3D
		var t := m.global_transform if m.is_inside_tree() else Transform3D.IDENTITY
		m.get_parent().remove_child(m); sk.add_child(m)
		m.skeleton = NodePath("..")
		for i in m.skin.get_bind_count():
			if sk.find_bone(m.skin.get_bind_name(i)) < 0: unbound += 1
	var info: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://colonist_hair.json"))
	var att := BoneAttachment3D.new(); att.bone_name = info["piece"]["bone"]; sk.add_child(att)
	var hair: Node3D = load("res://colonist_hair.glb").instantiate()
	att.add_child(hair)
	await process_frame
	# the hair keeps the body frame: undo the bone's rest so the authored position stands
	hair.transform = (sk.get_bone_global_rest(sk.find_bone(att.bone_name))).affine_inverse()
	await process_frame
	var hair0 := hair.global_position
	var arm := sk.find_bone("arm_l"); var head := sk.find_bone("head")
	var arm0 := sk.get_bone_global_pose(arm).basis
	ap.play("walk"); ap.seek(0.25, true); await process_frame
	var arm_turn := arm0.get_rotation_quaternion().angle_to(sk.get_bone_global_pose(arm).basis.get_rotation_quaternion())
	print("COMPOSE unbound_binds=", unbound, " top_meshes_on_body=", sk.find_children("jacket_*", "MeshInstance3D", false, false).size(),
		" arm_l_turns_deg=", snappedf(rad_to_deg(arm_turn), 0.1), " hair_rest=", hair0, " hair_now=", hair.global_position)
	quit(0)
