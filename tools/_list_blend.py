import bpy
for path in [
    r"D:\Trickcalmegamahjong\asset-work\daya-pureshine\daya-prototype.blend",
    r"D:\Trickcalmegamahjong\asset-work\daya-pureshine\motion\daya-motion.blend",
]:
    bpy.ops.wm.open_mainfile(filepath=path)
    print("FILE", path)
    for obj in bpy.data.objects:
        parent = obj.parent.name if obj.parent else "-"
        print(f"  {obj.type:8} {obj.name} parent={parent}")
