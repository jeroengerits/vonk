import bpy
import bmesh
import math
import random
from mathutils import Vector as V


def kind(key, obj, mat):
    name = obj.name.split(".")[0]
    color = mat.name.split(".")[0]
    if key in ("Rider","Supporter"):
        if name in ("Tan sidewall","Slick 700C","Saddle","Sole","Outsole","Hood"):
            return "Rubber"
        if name in ("Aero frame","Aero helmet","Fork blade","Seat stay","Chain stay","Stem"):
            return "Lacquer"
        if (name=="Visor" and key=="Rider") or name=="Shades":
            return "Mirror"
        if color=="Titanium": return "Alloy"
        if color=="Skin": return "Skin"
        if color=="Chestnut": return "Hair"
        if color in ("Carbon","Tyre"): return "Carbon"
        return "Knit"
    if color=="adb9bd": return "Alloy"
    if color=="69492e": return "Timber"
    if key in ("Downy oak","Cypress","Silver fir","Lavender"): return "Leaf"
    if key=="Limestone": return "Rock"
    if key=="Alps": return "Snow" if color in ("dde7eb","fffdf8") else "Cliff"
    if key=="Mas":
        if color=="354e59": return "Mirror"
        if color in ("367773","774732","613b2b"): return "Timber"
        if color in ("b15136","c96543","b85839","883926"): return "Clay"
        return "Plaster"
    if key=="Tricolore": return "Knit"
    if key=="Road": return "Asphalt" if color in ("575b60","53565c") else "Gravel"
    if key in ("Dash","Line"): return "Gravel"
    return "Enamel"


surfaces = {
    "Alloy": (.26,.92,210,.05), "Lacquer": (.22,.32,95,.018),
    "Enamel": (.34,.19,65,.045), "Carbon": (.29,.48,380,.09),
    "Mirror": (.14,.74,100,.012), "Rubber": (.68,0,290,.17),
    "Skin": (.52,0,210,.05), "Hair": (.58,0,120,.21),
    "Knit": (.68,0,290,.22), "Timber": (.59,0,11,.27),
    "Rock": (.84,0,6,.46), "Plaster": (.76,0,32,.31),
    "Clay": (.64,0,21,.23), "Leaf": (.61,0,7,.21),
    "Snow": (.71,0,.9,.13), "Cliff": (.86,0,.24,.53),
    "Asphalt": (.86,0,140,.43), "Gravel": (.82,0,37,.32),
}


def finish_material(source, family):
    m=source.copy()
    m.name=family+" • "+source.name
    rough,metal,scale,strength=surfaces[family]
    nodes=m.node_tree.nodes
    connect=m.node_tree.links.new
    bs=next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
    bs.location=(140,240)
    next(n for n in nodes if n.type=="OUTPUT_MATERIAL").location=(480,240)
    bs.inputs["Roughness"].default_value=rough
    bs.inputs["Metallic"].default_value=metal
    if family in ("Lacquer","Enamel","Mirror"):
        bs.inputs["Coat Weight"].default_value=.36
    if family=="Skin":
        bs.inputs["Subsurface Weight"].default_value=.075
        bs.inputs["Subsurface Scale"].default_value=.004
    if family=="Knit": bs.inputs["Sheen Weight"].default_value=.19
    tex=nodes.new("ShaderNodeTexCoord")
    tex.location=(-1100,100)
    noise=nodes.new("ShaderNodeTexNoise")
    noise.location=(-750,100)
    noise.inputs["Scale"].default_value=scale
    noise.inputs["Detail"].default_value=4.5
    noise.inputs["Roughness"].default_value=.69
    connect(tex.outputs["Object"],noise.inputs["Vector"])
    ramp=nodes.new("ShaderNodeValToRGB")
    ramp.location=(-410,300)
    base=bs.inputs["Base Color"].default_value[:3]
    contrast=.43 if family in ("Leaf","Rock","Gravel","Timber","Cliff","Clay","Asphalt") else .12
    for stop,pos,sign in zip(ramp.color_ramp.elements,[.24,.76],[-1,1]):
        stop.position=pos
        stop.color=tuple(min(1,c*(1+sign*contrast)) for c in base)+(1,)
    connect(noise.outputs["Fac"],ramp.inputs[0])
    connect(ramp.outputs[0],bs.inputs["Base Color"])
    bump=nodes.new("ShaderNodeBump")
    bump.location=(-170,-155)
    bump.inputs["Strength"].default_value=strength
    bump.inputs["Distance"].default_value=.21/scale
    connect(noise.outputs["Fac"],bump.inputs["Height"])
    connect(bump.outputs["Normal"],bs.inputs["Normal"])
    return m


def altitude(material):
    nodes=material.node_tree.nodes
    link=material.node_tree.links.new
    bs=next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
    tex=next(n for n in nodes if n.type=="TEX_COORD")
    noise=next(n for n in nodes if n.type=="TEX_NOISE")
    split=nodes.new("ShaderNodeSeparateXYZ")
    split.location=(-900,550)
    link(tex.outputs["Object"],split.inputs[0])
    norm=nodes.new("ShaderNodeMapRange")
    norm.location=(-680,590)
    norm.inputs["From Min"].default_value=-30
    norm.inputs["From Max"].default_value=70
    link(split.outputs["Z"],norm.inputs["Value"])
    perturb=nodes.new("ShaderNodeMath")
    perturb.operation="MULTIPLY_ADD"
    perturb.location=(-440,590)
    perturb.inputs[1].default_value=.31
    link(noise.outputs["Fac"],perturb.inputs[0])
    link(norm.outputs[0],perturb.inputs[2])
    ramp=next(n for n in nodes if n.type=="VALTORGB")
    ramp.location=(-190,560)
    link(perturb.outputs[0],ramp.inputs[0])
    stops=ramp.color_ramp.elements
    stops.remove(stops[1])
    for i,(pos,hexcode) in enumerate([(.23,"294839"),(.46,"406344"),(.58,"789061"),(.67,"636e79"),
                                      (.77,"929fa7"),(.84,"e1e9ee"),(.97,"fffdf6")]):
        stop=stops[0] if not i else stops.new(pos)
        stop.position=pos
        stop.color=tuple((v/255)**2.2 for v in bytes.fromhex(hexcode))+(1,)
    bs.inputs["Roughness"].default_value=.83


def topology(obj,key):
    mesh=obj.data
    bm=bmesh.new()
    bm.from_mesh(mesh)
    if key not in ("Rider","Supporter"):
        bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=.00001)
        bmesh.ops.dissolve_degenerate(bm,edges=list(bm.edges),dist=.000001)
        bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    for edge in bm.edges:
        edge.smooth=edge.is_manifold and edge.calc_face_angle()<math.radians(49)
    for f in bm.faces:
        f.smooth=key not in ("Dash","Line","Road")
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    mesh.validate()
    if obj.name.startswith("Sprays"): return
    if key in ("Downy oak","Cypress","Limestone","Alps"):
        mod=obj.modifiers.new("Soften silhouettes","SUBSURF")
        mod.levels=1
        mod.render_levels=1
    elif key in ("Mas","Bollard","Crowd rail","Arrivee","Rider","Supporter"):
        if obj.name.startswith(("Bib digit","Number bib","Bib header")): return
        if obj.name.split(".")[0] in ("Jaw","Ear","Nose","Hair","Hand","Trainer","Head","Cap",
                                       "Helmet adjuster","Saddle","Road shoe","Sole","Thumb","Elbow",
                                       "Shoulder","Slick 700C","Deep carbon rim","Tan sidewall"):
            mod=obj.modifiers.new("Round profile","SUBSURF")
            mod.levels=1
            mod.render_levels=2
        else:
            mod=obj.modifiers.new("Edge highlights","BEVEL")
            mod.width=min(.016,min(obj.dimensions)*.067)
            mod.segments=3
            mod.angle_limit=math.radians(42)
            mod.harden_normals=True
    elif key=="Tricolore":
        obj.modifiers.new("Fabric thickness","SOLIDIFY").thickness=.0025


def unwrap(obj):
    layer=bpy.context.view_layer
    layer.objects.active=obj
    obj.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(62),island_margin=.003,scale_to_bounds=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    obj.data.uv_layers.active.name="Surface"
    obj.select_set(False)


def details(groups):
    rng=random.Random(548)
    def batch(key,label,colors):
        base=groups[key][0]
        mesh=bpy.data.meshes.new(label)
        obj=bpy.data.objects.new(label,mesh)
        bpy.context.scene.collection.objects.link(obj)
        obj.location=base.location.copy()
        groups[key].append(obj)
        for color in colors:
            mesh.materials.append(bpy.data.materials[color])
        return mesh
    def cuboids(mesh,boxes):
        bm=bmesh.new()
        for pos,size,angle,material in boxes:
            verts=bmesh.ops.create_cube(bm,size=1)["verts"]
            for v in verts:
                x,y,z=[a*b for a,b in zip(v.co,size)]
                v.co=V(pos)+V((x*math.cos(angle)-z*math.sin(angle),y,x*math.sin(angle)+z*math.cos(angle)))
                for f in v.link_faces: f.material_index=material
        bm.to_mesh(mesh)
        bm.free()
    if "Mas" not in groups: return
    lavender=groups["Lavender"][0]
    bm=bmesh.new()
    bm.from_mesh(lavender.data)
    colors=[i for i,m in enumerate(lavender.data.materials) if m.name!="6e803c"]
    for face in list(bm.faces):
        if len(face.verts)!=3: continue
        top=max(face.verts,key=lambda v:v.co.z).co.copy()
        bottom=sum((v.co for v in face.verts),V())/3
        for i in range(6):
            a=i*2.4
            tip=bottom+V((.15*math.cos(a),.15*math.sin(a),rng.uniform(.08,.27)))
            mid=bottom.lerp(tip,.42)
            wide=V((-.028*math.sin(a),.028*math.cos(a),0))
            leaf=bm.faces.new([bm.verts.new(p) for p in (bottom,mid+wide,tip,mid-wide)])
            leaf.material_index=face.material_index
        for i in range(5):
            center=top+V((.016*math.cos(i*2.4),.016*math.sin(i*2.4),.026*i))
            bud=bmesh.ops.create_icosphere(bm,subdivisions=1,radius=.027)["verts"]
            for v in bud:
                v.co+=center
                for f in v.link_faces: f.material_index=colors[i%len(colors)]
    bm.to_mesh(lavender.data)
    bm.free()
    tiles=batch("Mas","Terracotta courses",["b15136","c96543","b85839"])
    boxes=[]
    for side in (-1,1):
        for i in range(12):
            x=(i+.52)*3.13/12
            for j in range(22):
                boxes.append(((side*x,(j-10.5)*.298,7.19-x*.6),(.317,.294,.086),-side*.56,rng.randrange(3)))
    cuboids(tiles,boxes)
    shutters=batch("Mas","Louvres",["367773"])
    boxes=[]
    for side in (-1,1):
        for y in (-1.66,1.66):
            for sign in (-1,1):
                for level in (.82,3.42):
                    for j in range(10):
                        z=level+.093+j*.13
                        boxes.append(((side*2.96,y+sign*.88,z),(.062,.41,.091),side*.27,0))
                        if y<0:
                            boxes.append(((side*1.51+sign*.87,-3.17,z),(.401,.071,.092),0,0))
    cuboids(shutters,boxes)
    for key,colors in [("Downy oak",["52773a","779748","8ba84f"]),
                       ("Cypress",["284e35","376139","426b41"]),
                       ("Silver fir",["23533e","346342","47794b"])]:
        leaves=batch(key,"Sprays • "+key,colors)
        points,faces=[],[]
        for vertex in groups[key][0].data.vertices:
            p=vertex.co.copy()
            if p.z<1 or p.xy.length<.28: continue
            if rng.random()>.49: continue
            if key!="Silver fir":
                p.x*=.91
                p.y*=.91
                p.z=(p.z-4.1)*.92+4.1
            for j in range(3):
                az=math.atan2(p.y,p.x)+rng.uniform(-1.5,1.5)
                u=V((math.cos(az),math.sin(az),rng.uniform(-.6,.9)))
                v=V((-u.y,u.x,0))
                size=rng.uniform(.19,.39) if key=="Downy oak" else rng.uniform(.096,.19)
                if key=="Silver fir": u.z-=.71
                mid=p+u*size*.48
                i=len(points)
                points.extend([p,mid+v*size*.31,p+u*size,mid-v*size*.31,mid+V((0,0,size*.21))])
                faces.extend([(i+k,i+(k+1)%4,i+4) for k in range(4)])
        leaves.from_pydata(points,[],faces)
        for poly in leaves.polygons: poly.material_index=(poly.index//4)%3
        leaves.update()


def refine(groups, runtime=False):
    scene=bpy.context.scene
    bpy.ops.object.select_all(action="DESELECT")
    cache={}
    details(groups)
    for key,obs in groups.items():
        collection=bpy.data.collections.new("Col d’Or • "+key)
        scene.collection.children.link(collection)
        for o in obs:
            if o.name.startswith("Sprays"):
                deps=bpy.context.evaluated_depsgraph_get()
                for i in range(0,len(o.data.vertices),5):
                    anchor=o.data.vertices[i].co.copy()
                    found,p,normal,_=obs[0].closest_point_on_mesh(anchor,depsgraph=deps)
                    if found:
                        for k in range(i,i+5):
                            o.data.vertices[k].co+=p-anchor-.003*normal
                o.data.update()
            for old in list(o.users_collection): old.objects.unlink(o)
            collection.objects.link(o)
            for slot in o.material_slots:
                source=slot.material
                family=kind(key,o,source)
                if (source,family) not in cache:
                    cache[source,family]=finish_material(source,family)
                    if key=="Alps":
                        altitude(cache[source,family])
                slot.material=cache[source,family]
            if not (runtime and key=="Silver fir" and o.name.startswith("Sprays")):
                topology(o,key)
            unwrap(o)
        print("Finished",key,len(obs),flush=True)
