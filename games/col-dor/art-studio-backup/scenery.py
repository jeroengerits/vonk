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
    for tri in mesh.loop_triangles:
        normal=tri.normal
        light=.73+.22*normal.z+.29*max(0.,normal.dot(V((-.61,-.3,.73))))
        light=round(light*18)/18
        rgb=bytes.fromhex(paints[tri.polygon_index])
        tint=tuple(min(255,round(c*light)) for c in rgb)
        for i in tri.vertices:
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
            face(col,mid+Z*.27,edge,tip+v*(sign*.18)-Z*.2)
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
for side in [-1,1]:
    for i in range(4):
        for j in range(4):
            box([slate,ivory][(i+j)%2],side*(2.85+.33*i),-.57,4.42+j*.33,.33,.06,.33)
letters=["01110100011000111111100011000110001","11110100011000111110101001001010001",
         "11111001000010000100001000010011111","10001100011000110001010100101000100",
         "11111100001000011110100001000011111"]
for i,glyph in enumerate([0,1,1,2,3,4,4]):
    for k,c in enumerate(letters[glyph]):
        if c=="1":
            box(slate,(i*6+k%5-20)*.121,-.59,5.42-k//5*.14,.123,.064,.142)
save("Arrivee",(0,12,0))

for x,w,col in [(0,6.6,"575b60"),(-2.,.41,"53565c"),(2.,.41,"53565c")]:
    h=0 if x==0 else .002
    face(col,(x-w/2,0,h),(x+w/2,0,h),(x+w/2,2,h),(x-w/2,2,h))
for side in [-1,1]:
    for a,b,h,col in [(3.04,3.15,.008,ivory),(3.3,3.8,0,"c5b694"),(3.8,8,0,"8d9f51"),(8,19,0,"79904a"),(19,72,0,"648443")]:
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
        u=a+.027*sin(a*22+t*3)+.008*sin(a*83+t*9)
        summit=max(h*exp(-abs(u-x)/w) for x,h,w in peaks)
        ridge=sin(86*u)+.45*sin(157*u+2)+.32*sin(247*u+4)
        radius=182+87*t+ridge*2.7
        height=-62*(1-t)**3+summit*t+ridge*(1.1+3.1*t)+rand(-1.3,1.3)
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
            h=(p[2]+q[2]+r[2])/3+rand(-4,4)
            col="456850" if h<10 else "63796c" if h<21 else "7c8893" if h<37 else "dde7eb" if h<48 else "fffdf8"
            face(col,p,q,r)
save("Alps",(0,0,-100))
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(folder/"scenery.blend"),compress=True)
(folder/"scenery.mesh").write_bytes(atlas)
