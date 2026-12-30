import bpy
from mathutils import Vector as V
from math import sin, cos, tau, exp
from pathlib import Path
from random import Random
from struct import pack

if not bpy.app.background or bpy.data.filepath:
    raise RuntimeError("Run in a fresh background process")
scene = bpy.context.scene
for obj in list(scene.objects):
    bpy.data.objects.remove(obj, do_unlink=True)

folder = Path(__file__).parent
rng = Random(713)
rand = rng.uniform
materials = {}
atlas = bytearray()
verts, faces, paints = [], [], []
X,Y,Z = V((1,0,0)), V((0,1,0)), V((0,0,1))
ivory, slate, red, blue, gold = "f8f6e8","203347","d94138","17589d","ffca20"
steel, bark, tile, glass = "adb9bd","69492e","b15136","354e59"


def face(col, *points):
    faces.append(tuple(range(len(verts),len(verts)+len(points))))
    verts.extend(points)
    paints.append(col)


def box(col,x,y,z,w,d,h):
    p = V((x-w/2,y-d/2,z))
    a,b,c = X*w,Y*d,Z*h
    for q,u in [(p,a),(p+a,b),(p+a+b,-a),(p+b,-b)]:
        face(col,q,q+u,q+u+c,q+c)
    face(col,p+c,p+a+c,p+a+b+c,p+b+c)
    face(col,p,p+b,p+a+b,p+a)


def stem(col,a,b,r,t,n=6):
    a,b=V(a),V(b)
    axis=(b-a).normalized()
    u=axis.cross(X if abs(axis.x)<.85 else Y).normalized()
    v=axis.cross(u)
    last=u
    for i in range(1,n+1):
        nxt=u*cos(tau*i/n)+v*sin(tau*i/n)
        face(col,a+r*last,a+r*nxt,b+t*nxt,b+t*last)
        last=nxt


def crown(col,p,w,h,n=7):
    p=V(p)
    rows=[]
    for z,r in [(-.82,.38),(-.32,1.),(.38,.86),(.89,.30)]:
        row=[]
        for i in range(n):
            angle=tau*i/n+z*.37
            radius=rand(.73,1.22)*r*w
            row.append(p+V((cos(angle)*radius,sin(angle)*radius,h*(z+rand(-.14,.14)))))
        rows.append(row)
    for a,b in zip(rows,rows[1:]):
        for i in range(n):
            face(col,a[i-1],a[i],b[i],b[i-1])
    face(col,*rows[-1])
    face(col,*reversed(rows[0]))


def save(name,location):
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(verts,[],faces)
    mesh.update()
    palette=list(dict.fromkeys(paints))
    for col in palette:
        if col not in materials:
            m=bpy.data.materials.new(col)
            m.use_nodes=True
            shader=next(n for n in m.node_tree.nodes if n.type=="BSDF_PRINCIPLED")
            rgba=tuple((c/255)**2.2 for c in bytes.fromhex(col))+(1.,)
            shader.inputs["Base Color"].default_value=rgba
            m.diffuse_color=rgba
            materials[col]=m
        mesh.materials.append(materials[col])
    for poly,col in zip(mesh.polygons,paints):
        poly.material_index=palette.index(col)
    obj=bpy.data.objects.new(name,mesh)
    scene.collection.objects.link(obj)
    obj.location=location
    mesh.calc_loop_triangles()
    points={}
    indices=bytearray()
    normals={}
    if name in ("Alps","Silver fir","Downy oak","Cypress"):
        for tri in mesh.loop_triangles:
            for idx in tri.vertices:
                pos=tuple(mesh.vertices[idx].co)
                normals[pos]=normals.get(pos,V())+tri.normal
        for normal in normals.values(): normal.normalize()
    for tri in mesh.loop_triangles:
        if name=="Mas" and abs(tri.normal.z)>.9 and paints[tri.polygon_index] in {glass,ivory,"367773"}:
            continue
        if name=="Mas" and paints[tri.polygon_index] in {"cb4562","694a39","91462f","613b2b"}:
            continue
        normal=tri.normal
        light=.73+.22*normal.z+.29*max(0.,normal.dot(V((-.61,-.3,.73))))
        light=round(light*18)/18
        rgb=bytes.fromhex(paints[tri.polygon_index])
        tint=tuple(min(255,round(c*light)) for c in rgb)
        for i in tri.vertices:
            if name in ("Silver fir","Downy oak","Cypress"):
                p=mesh.vertices[i].co
                n=normals[tuple(p)]
                shade=.76+.13*n.z+.28*max(0.,n.dot(V((-.61,-.3,.73))))
                shade*=.85+.17*min(1,p.z/6)+.06*sin(p.x*7+p.y*5+p.z*8)
                tint=tuple(min(255,round(c*shade)) for c in rgb)
            if name=="Alps":
                x,y,z=mesh.vertices[i].co
                n=normals[x,y,z]
                light=.78+.15*n.z+.26*max(0.,n.dot(V((-.61,-.3,.73))))
                level=z+3*sin(.14*x+.21*y)+1.8*cos(.33*x-.2*y)
                stops=[(-100,"294938"),(3,"42654c"),(16,"6c8065"),(25,"666f7b"),
                       (36,"949fa8"),(41,"d6e0e9"),(53,"fffdf8"),(130,"fffdf8")]
                for (low,a),(high,b) in zip(stops,stops[1:]):
                    if level<=high:
                        w=max(0,(level-low)/(high-low))
                        tint=tuple(min(255,round((u+(v-u)*w)*light)) for u,v in zip(bytes.fromhex(a),bytes.fromhex(b)))
                        break
            data=pack("<hhhBBB",*(round(x*100) for x in mesh.vertices[i].co),*tint)
            indices.extend(pack("<H",points.setdefault(data,len(points))))
    atlas.extend(pack("<II",len(points),len(indices)//2))
    atlas.extend(b"".join(points))
    atlas.extend(indices)
    print(name,len(points),len(indices)//6)
    verts.clear()
    faces.clear()
    paints.clear()


stem(bark,(0,0,-.3),(.06,0,8.5),.24,.037,9)
for k in range(11):
    z=1.65+k*.6
    width=2.1-.155*k
    for j in range(8):
        a=j*tau/8+k*2.39
        u=V((cos(a),sin(a),0))
        v=Z.cross(u)
        p=Z*z
        tip=p+u*width*rand(.75,1.19)-Z*rand(.12,.59)
        mid=p.lerp(tip,.63)
        col=rng.choice(["23533e","346342","3d7049","2c6046","47794b"])
        for sign in [-1,1]:
            edge=mid+v*(width*.31*sign)-Z*.17
            face(col,p+Z*.83,edge,tip)
            face(col,p+Z*.83,p-Z*.19,edge)
            shoulder=mid+Z*.27
            end=tip+v*(sign*.18)-Z*.2
            arc=[edge]
            for step in (1,2,3):
                t=step/4
                arc.append(edge.lerp(end,t)+v*sign*(.09*sin(t*tau/2))+Z*(.09 if step==2 else -.105))
            arc.append(end)
            for a0,b0 in zip(arc,arc[1:]):
                face(col,shoulder,a0,b0)
save("Silver fir",(-12,0,0))

stem(bark,(0,0,-.35),(.19,.12,3.8),.29,.116,9)
for i in range(13):
    a=i*2.4
    tip=V((cos(a),sin(a),0))*rand(.95,1.93)+Z*(3.25+.19*i)
    mid=tip*.57+Z*1.14
    stem(bark,(.1,.07,1.75+i*.09),mid,.125,.076)
    stem(bark,mid,tip,.08,.033)
    crown(rng.choice(["52773a","779748","608344","859f48"]),tip,1.29,1.39)
    crown("8ba84f",tip+Z*.69+X*.42,.72,.69,5)
crown("759444",(0,0,5.88),1.69,1.22)
save("Downy oak",(-5,0,0))

stem(bark,(0,0,-.3),(0,0,6),.155,.044)
for i in range(19):
    a=i*2.4
    t=i/19
    crown(rng.choice(["284e35","376139","426b41"]),(.31*cos(a),.31*sin(a),1.9+t*5.4),.62-.39*t,1.53-.41*t,5)
save("Cypress",(0,0,0))

for i in range(34):
    x,y=rand(-.84,.84),rand(-.41,.41)
    tip=(x+rand(-.19,.19),y,rand(.19,.59))
    face("6e803c",(x-.06,y,-.04),(x+.06,y,-.04),tip)
    if i%2==0:
        stem(rng.choice(["8973b9","ac8fcd","6955a1"]),tip,V(tip)+Z*.14,.038,.015,3)
save("Lavender",(3,0,0))

for i in range(5):
    crown(rng.choice(["887e70","a29b88","b7aa93"]),(rand(-.8,.8),rand(-.6,.6),.06),rand(.32,.68),rand(.28,.85),5)
save("Limestone",(6,0,0))

box("f1d5aa",0,0,-1.,5.6,6.,6.38)
for side in [-1,1]:
    face("ebc99c",(-2.8,side*3,5.38),(2.8,side*3,5.38),(0,side*3,7.05))
    for i in range(12):
        a,b=i/12,(i+1)/12
        p=V((side*a*3.13,-3.29,7.13-1.88*a))
        q=V((side*b*3.13,-3.29,7.13-1.88*b))
        face(rng.choice([tile,"c96543","b85839"]),p,q,q+Y*6.58,p+Y*6.58)
        face("883926",q,q+Y*6.58,q+Y*6.58-Z*.056,q-Z*.056)
    box(bark,side*3.07,0,5.13,.14,6.6,.15)
    for level in [.82,3.42]:
        for y in [-1.66,1.66]:
            box(ivory,side*2.82,y,level-.08,.09,1.26,1.56)
            box(glass,side*2.89,y,level,.06,1.06,1.36)
            box(ivory,side*2.93,y,level,.04,.05,1.36)
            box(ivory,side*2.93,y,level+.73,.04,1.06,.05)
            for sign in [-1,1]:
                box("367773",side*2.88,y+sign*.88,level,.12,.49,1.38)
            box("ab5738",side*3.,y,level-.16,.39,1.18,.23)
            for k in range(5):
                crown("cb4562",(side*3.,y-.42+k*.21,level+.08),.131,.134,4)
        box(ivory,side*1.51,-3.04,level-.1,1.26,.1,1.56)
        box(glass,side*1.51,-3.11,level,1.05,.08,1.34)
        box(ivory,side*1.51,-3.17,level,.05,.05,1.34)
        for sign in [-1,1]:
            box("367773",side*1.51+sign*.87,-3.09,level,.48,.12,1.33)
    for y in [-2.84,2.84]:
        stem("694a39",(side*2.88,y,0),(side*2.88,y,5.25),.049,.049)
    for level in [.82,3.42]:
        box(ivory,side*1.51,-3.17,level+.73,1.08,.05,.05)
        box("c9ac85",side*1.51,-3.14,level-.14,1.42,.34,.09)
    stem("91462f",(side*3.1,-3.3,5.22),(side*3.1,3.3,5.22),.085,.085)
stem(tile,(0,-3.35,7.13),(0,3.35,7.13),.115,.115,10)
box("774732",0,-3.06,0,1.22,.16,2.25)
for x in [-.31,.31]:
    box("613b2b",x,-3.16,.19,.47,.045,.72)
    box(glass,x,-3.16,1.14,.47,.045,.85)
box("d9c4a0",0,-3.27,0,1.52,.52,.11)
box(gold,.46,-3.21,.97,.072,.076,.16)
box(ivory,0,-3.15,2.24,1.58,.36,.19)
box("ecc592",1.3,1.36,5.99,.64,.58,1.52)
box(tile,1.3,1.36,7.49,.78,.74,.15)
save("Mas",(11,0,0))

stem(steel,(0,0,-.1),(0,0,4.27),.042,.024)
crown(gold,(0,0,4.27),.063,.075,6)
def cloth(i,j):
    t=i/15
    return (t*1.37,.16*sin(t*8+j*.32)*t,4.16-.24*t-.19*j+.049*sin(t*10))
for i in range(15):
    for j in range(4):
        face([blue,ivory,red][i//5],cloth(i,j),cloth(i+1,j),cloth(i+1,j+1),cloth(i,j+1))
save("Tricolore",(16,0,0))

for y in [.045,1.955]:
    stem(steel,(0,y,0),(0,y,1.09),.034,.034)
    box(slate,0,y,0,.49,.1,.049)
for z in [.18,1.07]:
    stem(steel,(0,0,z),(0,2,z),.035,.035)
for i in range(1,10):
    box(steel,0,i*.2,.18,.025,.025,.88)
box(blue,-.045,1,.26,.04,1.96,.68)
for i in range(3):
    y=.48+i*.34
    face([ivory,ivory,gold][i],(-.07,y,.38),(-.07,y+.25,.38),(-.07,y+.58,.83),(-.07,y+.33,.83))
save("Crowd rail",(18,0,0))

box(ivory,0,0,-.12,.15,.13,.98)
box(red,0,0,.86,.16,.14,.18)
box(ivory,0,0,1.04,.15,.13,.055)
box("fff3bc",0,-.077,.89,.091,.022,.07)
save("Bollard",(20,0,0))

for side in [-1,1]:
    x=side*3.75
    box(blue,x,0,0,.69,1.04,2.53)
    for y in [-.42,.42]:
        for offset in [-.28,.28]:
            stem(steel,(x+offset,y,2.5),(x+offset,y,5.77),.047,.047)
        for i in range(6):
            stem(steel,(x-.28*(-1)**i,y,2.5+.54*i),(x+.28*(-1)**i,y,3.04+.54*i),.029,.029,4)
    for j in range(3):
        box([blue,ivory,red][j],x,-.55,1.38+j*.25,.69,.08,.25)
box(slate,0,0,4.32,8.32,1.,1.53)
box(gold,0,-.52,4.38,8.2,.06,1.41)
box(gold,0,.52,4.38,8.2,.06,1.41)
for side in [-1,1]:
    for i in range(4):
        for j in range(4):
            box([slate,ivory][(i+j)%2],side*(2.85+.33*i),-.57,4.42+j*.33,.33,.06,.33)
            box([slate,ivory][(i+j)%2],side*(2.85+.33*i),.57,4.42+j*.33,.33,.06,.33)
letters=["01110100011000111111100011000110001","11110100011000111110101001001010001",
         "11111001000010000100001000010011111","10001100011000110001010100101000100",
         "11111100001000011110100001000011111"]
for i,glyph in enumerate([0,1,1,2,3,4,4]):
    for k,c in enumerate(letters[glyph]):
        if c=="1":
            box(slate,(i*6+k%5-20)*.121,-.59,5.42-k//5*.14,.123,.064,.142)
            box(slate,-(i*6+k%5-20)*.121,.59,5.42-k//5*.14,.123,.064,.142)
save("Arrivee",(0,12,0))

for x,w,col in [(0,6.6,"575b60"),(-2.,.41,"53565c"),(2.,.41,"53565c")]:
    h=0 if x==0 else .002
    face(col,(x-w/2,0,h),(x+w/2,0,h),(x+w/2,2,h),(x-w/2,2,h))
for side in [-1,1]:
    for a,b,h,col in [(3.04,3.15,.008,ivory),(3.3,3.8,0,"c5b694"),(3.8,8,0,"8d9f51"),
                    (8,10,0,"85994c"),(10,13,0,"819849"),(13,16,0,"7c9549"),(16,19,0,"79904a"),
                    (19,24,0,"758f48"),(24,31,0,"718d46"),(31,40,0,"6e8944"),(40,54,0,"698644"),(54,72,0,"648443")]:
        left,right=sorted((side*a,side*b))
        face(col,(left,0,h),(right,0,h),(right,2,h),(left,2,h))
    for i in range(29):
        x,y=side*rand(3.36,3.97),rand(.05,1.95)
        face("918370",(x-.04,y,.007),(x+.06,y,.007),(x,y+.05,.007))
save("Road",(0,19,0))
face(ivory,(-.05,0,.008),(.05,0,.008),(.05,2,.008),(-.05,2,.008))
save("Dash",(0,23,0))
for i in range(22):
    for j in range(2):
        x,y=i*.3-3.3,j*.3
        face([slate,ivory][(i+j)%2],(x,y,.021),(x+.3,y,.021),(x+.3,y+.3,.021),(x,y+.3,.021))
save("Line",(0,27,0))

peaks=[(rand(-1.6,1.6),rand(34,81),rand(.073,.25)) for _ in range(24)]
rows=[]
for j in range(17):
    t=j/16
    row=[]
    for i in range(241):
        a=(i-120)*.014
        radius=171+111*t
        x,y=radius*sin(a),radius*cos(a)
        u=a+.049*sin(11*a+5*t)+.014*sin(.19*x+.12*y)
        summit=max(h*exp(-abs(u-center)/w) for center,h,w in peaks)
        folds=sin(.083*x+.14*y)+.72*sin(.126*x-.065*y)+.38*cos(.22*x+.31*y)
        spur=sin(.048*y-.092*x+1.4*sin(.077*y+.03*x))
        height=-76*(1-t)**3.5+summit*t**1.65+folds*3.1+spur*6.8+rand(-1.25,1.25)
        row.append((radius*sin(a),radius*cos(a),height))
    rows.append(row)
for row in rows:
    heights=[p[2] for p in row]
    for i in range(1,len(row)-1):
        row[i]=(*row[i][:2],.54*heights[i]+.23*(heights[i-1]+heights[i+1]))
for j in range(16):
    for i in range(240):
        a,b,c,d=rows[j][i],rows[j][i+1],rows[j+1][i+1],rows[j+1][i]
        for p,q,r in [(a,b,c),(c,d,a)]:
            h=(p[2]+q[2]+r[2])/3+rand(-3,3)+4*sin(.14*p[0]+.21*p[1])
            col="456850" if h<10 else "63796c" if h<21 else "7c8893" if h<37 else "dde7eb" if h<48 else "fffdf8"
            face(col,p,q,r)
save("Alps",(0,0,-100))
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(folder/"scenery.blend"),compress=True)
import runpy
groups={o.name:[o] for o in scene.objects}
lavender_base=len(groups["Lavender"][0].data.polygons)
studio=runpy.run_path(str(folder/"finish.py"))
studio["refine"](groups,runtime=True)
for key in ("Downy oak","Cypress"):
    groups[key][0].modifiers.new("Canopy budget","DECIMATE").ratio=.56
deps=bpy.context.evaluated_depsgraph_get()
for key in ["Silver fir","Downy oak","Cypress","Lavender","Limestone","Mas"]:
    points={}
    indices=bytearray()
    for obj in groups[key]:
        sprays=obj.name.startswith("Sprays")
        if key=="Silver fir" and not sprays: continue
        blocks=obj.name in ("Terracotta courses","Louvres")
        if obj.name in ("Downy oak","Cypress","Limestone"):
            mesh=obj.evaluated_get(deps).data
        else:
            mesh=obj.data
        mesh.calc_loop_triangles()
        colors=[bytes.fromhex(m.name.split(" • ")[-1].split(".")[0]) for m in mesh.materials]
        for tri in mesh.loop_triangles:
            if sprays and (tri.polygon_index//4)%(15 if key=="Silver fir" else 4): continue
            if obj.name=="Terracotta courses" and tri.normal.z<.5: continue
            if obj.name=="Louvres" and abs(tri.normal.x)<.8 and tri.normal.y>-.8: continue
            if key=="Lavender" and tri.polygon_index>=lavender_base:
                stalk,local=divmod(tri.polygon_index-lavender_base,106)
                if local>=6 and (stalk%2 or local>=26): continue
            rgb=colors[tri.material_index]
            packed=[]
            for idx in tri.vertices:
                vert=mesh.vertices[idx]
                p=vert.co
                normal=tri.normal if blocks or key=="Mas" else vert.normal
                shade=.76+.16*normal.z+.32*max(0.,normal.dot(V((-.61,-.3,.73))))
                if key in ("Silver fir","Downy oak","Cypress") and rgb[1]>rgb[0]:
                    shade*=.80+.19*min(1,p.z/6)+.10*sin(p.x*7+p.y*5+p.z*8)
                    if sprays: shade+=.18
                if key=="Limestone":
                    shade*=.84+.18*sin(22*p.x+13*p.z)+.11*cos(16*p.y-7*p.x)
                if key=="Mas": shade=round(shade*12)/12
                tint=tuple(min(255,round(c*shade)) for c in rgb)
                packed.append(pack("<hhhBBB",*(round(x*100) for x in p),*tint))
            if key=="Silver fir":
                for idx,data in zip(tri.vertices,packed):
                    indices.extend(pack("<H",points.setdefault((idx,data),len(points))))
                continue
            if len({v[:6] for v in packed})<3: continue
            for data in packed:
                indices.extend(pack("<H",points.setdefault(data,len(points))))
    atlas.extend(pack("<II",len(points),len(indices)//2))
    if key=="Silver fir":
        assert len(points)%5==0 and len(indices)==len(points)//5*24
        atlas.extend(b"".join(data for idx,data in points))
    else:
        atlas.extend(b"".join(points))
    atlas.extend(indices)
    print("Close",key,len(points),len(indices)//6)
detail=Random(882)
for i in range(32):
    p=V((detail.uniform(-.62,.62),detail.uniform(-.91,.91),-.012))
    for j in range(4):
        a=j*2.4+i
        u=V((cos(a),sin(a),0))
        w=Z.cross(u)*detail.uniform(.018,.046)
        face(detail.choice(["769442","60853d","aec060","93a653"]),
             p-w,p+w,p+u*detail.uniform(.04,.18)+Z*detail.uniform(.09,.34))
save("Meadow",(-9,20,0))
for k in range(10):
    for j in range(8):
        a=j*tau/8+k*2.39
        u=V((cos(a),sin(a),0))
        v=Z.cross(u)
        width=2.1-.155*k
        p=Z*(1.65+k*.6)
        for side in (-1,1):
            root=p+u*width*.42+Z*.16
            edge=p+u*width*.72+v*(width*.23*side)
            for n in range(5):
                t=(n+.5)/5
                mid=root.lerp(edge,t)
                tip=mid+u*width*detail.uniform(.22,.40)+v*side*.17-Z*detail.uniform(.24,.56)
                face(detail.choice(["27583c","47794b","396c45","508050"]),
                     root.lerp(edge,t-.15),root.lerp(edge,t+.15),tip)
save("Fir tassels",(-12,0,0))
library=bpy.data.scenes.new("Col d’Or • Verge")
for name in ("Meadow","Fir tassels"):
    obj=scene.objects[name]
    studio["unwrap"](obj)
    for slot in obj.material_slots:
        slot.material=studio["finish_material"](slot.material,"Leaf")
    library.collection.objects.link(obj)
    obj.location=(3 if name=="Meadow" else 0,0,0)
bpy.data.libraries.write(str(folder/"verge.blend"),{library},fake_user=True,compress=True)
for key in ("Downy oak","Cypress"):
    obj=groups[key][0]
    obj.modifiers[-1].ratio=.095
    mesh=obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    mesh.calc_loop_triangles()
    for tri in mesh.loop_triangles:
        col=mesh.materials[tri.material_index].name.split(" • ")[-1].split(".")[0]
        face(col,*(mesh.vertices[i].co.copy() for i in tri.vertices))
    save("Distant "+key,(0,0,0))
for z,h,col in [(.18,.05,steel),(.26,.68,blue),(1.04,.06,steel)]:
    face(col,(0,0,z),(0,2,z),(0,2,z+h),(0,0,z+h))
for i in range(3):
    y=.48+i*.34
    face([ivory,ivory,gold][i],(-.02,y,.38),(-.02,y+.25,.38),(-.02,y+.58,.83),(-.02,y+.33,.83))
save("Distant rail",(0,0,0))
(folder/"scenery.mesh").write_bytes(atlas)
