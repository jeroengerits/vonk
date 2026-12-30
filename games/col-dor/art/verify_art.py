import bpy
import json
import math
import struct
import sys
from pathlib import Path

root=Path(__file__).resolve().parent
if not bpy.app.background or bpy.data.filepath:
    raise RuntimeError("Run with --background --factory-startup")


def packed(folder):
    models={}
    for file in sorted(folder.glob("*.mesh")):
        buf=memoryview(file.read_bytes())
        scenery=file.stem=="scenery"
        count=0
        while buf:
            nv=struct.unpack_from("<I",buf)[0]
            stride=9 if scenery else 10
            start=(8 if scenery else 4)+stride*nv
            ni=struct.unpack_from("<I",buf,4)[0] if scenery else (len(buf)-start)//2
            assert nv and ni and ni%3==0 and start+ni*2<=len(buf)
            assert max(i[0] for i in struct.iter_unpack("<H",buf[start:start+ni*2]))<nv
            if not scenery:
                parts=set(buf[10:start:10])
                if file.stem in ("supporter","crowd"):
                    assert parts=={16,31,32,33,34}
                else:
                    assert parts==set(range(31))-{16}
            models[f"{file.stem}.{count}"]=[nv,ni//3]
            buf=buf[start+ni*2:]
            count+=1
        assert count==((25 if folder==root else 14) if scenery else 1)
    assert len(models)==(29 if folder==root else 16)
    return dict(models=models,bytes=sum(p.stat().st_size for p in folder.glob("*.mesh")))


def studio(name):
    bpy.ops.wm.open_mainfile(filepath=str(root/("verge.blend" if name=="verge" else name+"-studio.blend")))
    scene=bpy.context.scene
    if name=="verge":
        assert set(scene.objects.keys())=={"Meadow","Fir tassels"}
    else:
        assert scene.camera and scene.render.resolution_x>=2560
    meshes={o.data for o in scene.objects if o.type=="MESH" and o.name!="Shadow floor"}
    materials=set()
    collapsed=0
    for mesh in meshes:
        assert mesh.uv_layers.active and not mesh.validate(),mesh.name
        uv=mesh.uv_layers.active.data
        for loop in uv:
            assert all(math.isfinite(x) and -.001<=x<=1.001 for x in loop.uv),mesh.name
        mesh.calc_loop_triangles()
        assert len(mesh.loop_triangles)>0
        for tri in mesh.loop_triangles:
            a,b,c=(uv[i].uv for i in tri.loops)
            if abs((b-a).cross(c-a))<1e-13:
                collapsed+=1
        materials.update(mesh.materials)
    for m in materials:
        assert {"BSDF_PRINCIPLED","BUMP","TEX_NOISE"}.issubset({n.type for n in m.node_tree.nodes}),m.name
    return dict(meshes=len(meshes),materials=len(materials),collapsed_uv_triangles=collapsed,
                missing_files=bpy.utils.blend_paths(absolute=True,packed=False))


report={"original":packed(root.parent/"art-original"),"runtime":packed(root)}
print("Packed bytes",report["original"]["bytes"],"->",report["runtime"]["bytes"],flush=True)
for name in sys.argv[sys.argv.index("--")+1:]:
    report[name]=studio(name)
    print(name,report[name],flush=True)
    assert not report[name]["missing_files"]
    assert report[name]["collapsed_uv_triangles"]==0
if {"peloton","scenery","verge"} <= report.keys():
    (root.parent/"portfolio"/"verification.json").write_text(json.dumps(report,indent=2))
