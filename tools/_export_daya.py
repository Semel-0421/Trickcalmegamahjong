import bpy
src = r"D:\Trickcalmegamahjong\asset-work\daya-pureshine\daya-prototype.blend"
dst = r"D:\Trickcalmegamahjong\asset-work\daya-pureshine\daya-prototype.glb"
bpy.ops.wm.open_mainfile(filepath=src)
bpy.ops.object.select_all(action="DESELECT")
arm = bpy.data.objects["ApostleRig"]
arm.select_set(True)
for obj in bpy.data.objects:
    if obj.parent == arm:
        obj.select_set(True)
bpy.context.view_layer.objects.active = arm
bones = {}
for obj in bpy.data.objects:
    if obj.parent == arm and obj.type == "MESH":
        bones[obj.parent_bone or "(object)"] = bones.get(obj.parent_bone or "(object)", 0) + 1
print("BIND", bones)
bpy.ops.export_scene.gltf(filepath=dst, export_format="GLB", use_selection=True, export_animations=True, export_yup=True)
print("WROTE", dst)
