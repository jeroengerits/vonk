import bpy
import sys
import json
import math
import runpy
from pathlib import Path
from mathutils import Vector

root = Path(__file__).resolve().parent
scene = bpy.context.scene
if not bpy.app.background or bpy.data.filepath:
    raise RuntimeError("Use a fresh --background --factory-startup process")
mode, asset, width, samples, *selection = sys.argv[sys.argv.index("--")+1:]
assert mode in ("before", "draft", "after") and asset in ("peloton", "scenery")
out = root.parent / "portfolio" / mode
out.mkdir(parents=True, exist_ok=True)
source = root.parent / "art-original" if mode == "before" else root
bpy.ops.wm.open_mainfile(filepath=str(source / (asset+".blend")))
scene = bpy.context.scene
bpy.context.preferences.filepaths.save_version = 0
models = list(scene.objects)
groups = {}
for o in models:
    key = o.name
    if asset == "peloton":
        part = o["part"]
        key = "Supporter" if part == 16 or part >= 31 else "Rider"
    groups.setdefault(key, []).append(o)

shots = {
    "Sprint": (["Rider"], (3, 1.65, .85), (0,.03,.77), 3.18),
    "Chase": (["Rider"], (-1.6,-3,1.3), (0,.03,.79), 3.31),
    "Supporter": (["Supporter"], (-1.4,4,.65), (1.5,0,.98), 3.59),
    "Village": (["Mas"], (-4,-5,2.4), (11,0,3.44), 17.5),
    "Balcony": (["Mas"], (5,-2,1.1), (11,0,3.52), 15.9),
    "Grove": (["Silver fir","Downy oak","Cypress"], (1,-6,1.1), (-6,0,4.05), 18.9),
    "Verge": (["Lavender","Limestone"], (1,-5,1.7), (4.5,0,.29), 5.85),
    "Finish": (["Arrivee"], (1,-5,1), (0,12,2.91), 11.6),
    "Furniture": (["Tricolore","Crowd rail","Bollard"], (-3,-5,1.5), (18,.6,2.1), 8.95),
    "Course": (["Road","Dash","Line","Bollard","Lavender","Limestone"], (1,-2,1.5), (0,24,0), 14.8),
    "Summits": (["Alps"], (0,-1,.063), (0,236,-78), 274),
    "Cheer": (["Supporter"], (2,4,.65), (1.5,.08,1.56), 1.77),
    "SupporterBack": (["Supporter"], (2,-4,.9), (1.5,.03,.98), 3.68),
    "Rail": (["Crowd rail","Bollard"], (-4,2,1.45), (19,.85,.58), 3.95),
    "FlagsBack": (["Tricolore","Crowd rail","Bollard"], (3,5,1.25), (18,.65,2.1), 8.95),
    "Banner": (["Tricolore"], (1,5,.65), (16.62,0,3.8), 2.45),
    "FinishBack": (["Arrivee"], (-2,5,1.7), (0,12,2.91), 12.5),
    "VergeBack": (["Lavender","Limestone"], (-2,5,1.75), (4.5,0,.32), 5.85),
    "GroveBack": (["Silver fir","Downy oak","Cypress"], (-1,6,1.6), (-6,0,4.05), 18.9),
}

def audit():
    return {name:dict(objects=len(obs), vertices=sum(len(o.data.vertices) for o in obs),
                      triangles=sum(len(o.data.loop_triangles) for o in obs),
                      uv=sum(bool(o.data.uv_layers) for o in obs),
                      modifiers=sum(len(o.modifiers) for o in obs),
                      degenerate=sum(p.area < 1e-12 for o in obs for p in o.data.polygons))
            for name,obs in groups.items()}

if mode != "before":
    runpy.run_path(str(root / "finish.py"))["refine"](groups)
(out / (asset+".json")).write_text(json.dumps(audit(),indent=2))
if asset=="scenery":
    route=bpy.data.collections.new("Presentation • road instances")
    scene.collection.children.link(route)
    groups["Route"]=[]
    for key,locations in {
        "Road":[(0,y,0) for y in range(7,42,2) if y!=19],
        "Dash":[(0,15,.003),(0,31,.003)],
        "Bollard":[(x,y,0) for y in (17,25,33) for x in (-3.68,3.68)],
        "Lavender":[(x,y,0) for x in (-4.65,4.7) for y in range(13,36,2)],
        "Limestone":[(x,y,0) for x in (-6.2,6.2) for y in (16,20,27,34)]
    }.items():
        for loc in locations:
            obj=groups[key][0].copy()
            obj.location=loc
            route.objects.link(obj)
            groups["Route"].append(obj)
    shots["Course"]=(["Road","Dash","Line","Route"],*shots["Course"][1:])
    shots["Crossing"]=(shots["Course"][0],(-1,2,1.1),(0,20,0),12.8)
    shots["Ridgeline"]=(["Alps"],(.45,-1,.19),(-42,230,-66),180)

def point(o, target):
    o.rotation_euler = (Vector(target)-o.location).to_track_quat("-Z","Y").to_euler()

def enum(obj, field, label):
    value = next(i.identifier for i in obj.bl_rna.properties[field].enum_items if i.name == label)
    setattr(obj, field, value)

rig = bpy.data.collections.new("Studio • cameras and softboxes")
scene.collection.children.link(rig)
cam = bpy.data.cameras.new("Product camera")
camera = bpy.data.objects.new(cam.name,cam)
rig.objects.link(camera)
scene.camera = camera
enum(cam,"type","Orthographic")
cam.clip_end = 3000
lights = []
for name, offset, power, color in [
    ("Key",(-.75,-.7,1.25),37,(1,.84,.67)),
    ("Sky",(.9,.6,1.1),25,(.68,.84,1)),
    ("Rim",(-.3,1,.62),28,(1,.91,.74))]:
    light = bpy.data.lights.new(name, next(i.identifier for i in bpy.types.Light.bl_rna.properties["type"].enum_items if i.name=="Area"))
    light.color = color
    lamp = bpy.data.objects.new(name,light)
    rig.objects.link(lamp)
    lights.append((lamp,Vector(offset),power))
ground = bpy.data.meshes.new("Seamless")
ground.from_pydata([(-1,-1,0),(1,-1,0),(1,1,0),(-1,1,0)],[],[(0,1,2,3)])
floor = bpy.data.objects.new("Shadow floor",ground)
rig.objects.link(floor)
mat = bpy.data.materials.new("Studio • blue slate")
mat.use_nodes=True
next(n for n in mat.node_tree.nodes if n.type=="BSDF_PRINCIPLED").inputs["Base Color"].default_value=(.105,.157,.2,1)
ground.materials.append(mat)
scene.world.use_nodes=True
bg=next(n for n in scene.world.node_tree.nodes if n.type=="BACKGROUND")
bg.inputs[0].default_value=(.43,.56,.75,1)
bg.inputs[1].default_value=.68
try:
    scene.render.engine="CYCLES"
except TypeError as error:
    raise RuntimeError(str(error)) from error
scene.cycles.samples=int(samples)
scene.cycles.max_bounces=4
scene.cycles.use_denoising=True
scene.render.resolution_x=int(width)
scene.render.resolution_y=int(width)*5//8
scene.render.resolution_percentage=100
scene.render.use_file_extension=True
scene.render.use_persistent_data=True

def frame(name):
    keys, direction, target, span = shots[name]
    for key,obs in groups.items():
        for o in obs:
            o.hide_render = key not in keys
    cam.ortho_scale = span
    camera.location=Vector(target)+Vector(direction).normalized()*span*2
    point(camera,target)
    floor.hide_render="Alps" in keys
    floor.location=(*target[:2],-.001)
    floor.hide_viewport=True
    floor.scale=(span*5,span*5,1)
    for lamp,offset,power in lights:
        lamp.location=Vector(target)+offset*span
        lamp.data.energy=power*span*span
        lamp.data.size=span*.76
        point(lamp,target)
    scene.render.filepath=str(out/(name+".png"))

for name,(keys,*_) in shots.items():
    if keys[0] in groups and (not selection or name in selection):
        frame(name)
        bpy.ops.render.render(write_still=True)
        print("Rendered",name,flush=True)
if mode=="after":
    frame("Sprint" if asset=="peloton" else "Village")
    scene.render.filepath="//renders/"+asset+".png"
    scene.render.use_persistent_data=False
    bpy.ops.wm.save_as_mainfile(filepath=str(root/(asset+"-studio.blend")),compress=True)
