"""Summarise a GLB: nodes, skins, animations, materials, textures, UV sets."""
import json, struct, sys
def load(p):
    b = open(p, "rb").read()
    n = struct.unpack_from("<I", b, 12)[0]
    return json.loads(b[20:20 + n])
for path in sys.argv[1:]:
    g = load(path)
    print("==", path.split("/")[-1])
    meshes = g.get("meshes", [])
    print(" nodes:", len(g.get("nodes", [])), "meshes:", len(meshes), [m.get("name") for m in meshes])
    for s in g.get("skins", []):
        print(" skin joints:", [g["nodes"][j]["name"] for j in s["joints"]])
    print(" animations:", [a.get("name") for a in g.get("animations", [])])
    print(" materials:", [m.get("name") for m in g.get("materials", [])])
    tex = [m.get("name") for m in g.get("materials", []) if "baseColorTexture" in m.get("pbrMetallicRoughness", {})]
    print(" textured materials:", tex, "images:", [(i.get("name"), i.get("mimeType")) for i in g.get("images", [])])
    print(" samplers:", g.get("samplers"))
    uv = sorted({k for m in meshes for p in m["primitives"] for k in p["attributes"] if k.startswith("TEXCOORD")})
    print(" uv sets:", uv, "skinned prims:", sum("JOINTS_0" in p["attributes"] for m in meshes for p in m["primitives"]))
    named = [n["name"] for n in g.get("nodes", []) if "mesh" in n]
    print(" mesh nodes:", named)
