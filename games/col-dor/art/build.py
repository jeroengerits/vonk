"""Run with Blender in a fresh background process to build the racing kit."""

import math
import struct
from pathlib import Path

import bpy
from mathutils import Vector


if not bpy.app.background or bpy.data.filepath:
    raise RuntimeError("Start a fresh background Blender process with factory settings")

folder = Path(__file__).parent
scene = bpy.context.scene
for obj in list(scene.objects):
    bpy.data.objects.remove(obj, do_unlink=True)

team, skin, carbon, white, navy, alloy, rubber, lens, hair, accent = range(10)
palette = [
    ("Race gold", "ffca11"), ("Skin", "d48b60"), ("Carbon", "222b36"),
    ("Porcelain", "f7f6ed"), ("Midnight", "162138"), ("Titanium", "9ea8b0"),
    ("Tyre", "16191f"), ("Blue mirror", "1694ae"), ("Chestnut", "55352d"),
    ("Vermilion", "ee4b29"),
]
materials = []
for name, hex_value in palette:
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    shader = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    rgba = tuple((v / 255) ** 2.2 for v in bytes.fromhex(hex_value)) + (1.,)
    shader.inputs["Base Color"].default_value = rgba
    shader.inputs["Roughness"].default_value = 0.26 if name in ("Titanium", "Blue mirror") else 0.58
    mat.diffuse_color = rgba
    materials.append(mat)

V = Vector
X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
parts = {}
joint = 0


def rings(name, color, rows, caps=True, loop=False):
    size = len(rows[0])
    vertices = [p for row in rows for p in row]
    faces = []
    for k in range(len(rows) if loop else len(rows) - 1):
        i, j = size * k, size * ((k + 1) % len(rows))
        for a in range(size):
            b = (a + 1) % size
            faces.append((i+a, i+b, j+b, j+a))
    if caps and not loop:
        faces.extend([tuple(reversed(range(size))), tuple(range(len(vertices)-size, len(vertices)))])
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces, shade_flat=False)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    mesh.materials.append(materials[color])
    obj["part"] = joint
    obj["paint"] = color


def circle(p, u, v, count):
    return [p + u*math.cos(math.tau*i/count) + v*math.sin(math.tau*i/count) for i in range(count)]


def shape(name, color, levels, count=12):
    rings(name, color, [circle(V((x,y,z)), X*w, Y*d, count) for x,y,z,w,d in levels])


def oval(name, color, p, a, b, c, count=10):
    x,y,z = p
    shape(name, color, [(x,y,z+c*t,a*r,b*r) for t,r in
                        [(-0.99,.1),(-.7,.71),(0.,1.),(.7,.71),(.99,.1)]], count)


def basis(a, b):
    axis = (b-a).normalized()
    side = (Y if abs(axis.x)>.92 else X)
    across = (side-axis*side.dot(axis)).normalized()
    return across, axis.cross(across)


def rod(name, color, a, b, radius, end=None, n=6):
    a,b = V(a),V(b)
    u,v = basis(a,b)
    end = radius if end is None else end
    rings(name,color,[circle(a,u*radius,v*radius,n),circle(b,u*end,v*end,n)])


def tube(name, color, path, width, n=6):
    for a,b in zip(path,path[1:]):
        rod(name,color,a,b,width,n=n)


def hoop(name, color, hub, radius, width, depth, count):
    sections = []
    for k in range(count):
        a = math.tau*k/count
        outward = Y*math.cos(a)+Z*math.sin(a)
        sections.append(circle(hub+outward*radius,X*width,-outward*depth,6))
    rings(name,color,sections,loop=True)


rear, front = V((0,-.50,.34)),V((0,.54,.34))
bb, seat, head = V((0,-.085,.285)),V((0,-.245,.905)),V((0,.37,.787))
for joint,hub in enumerate([rear,front],1):
    hoop("Slick 700C",rubber,hub,.326,.015,.014,40)
    hoop("Deep carbon rim",carbon,hub,.293,.012,.024,40)
    hoop("Tan sidewall",skin,hub,.318,.016,.003,36)
    rod("Hub",alloy,hub-X*.063,hub+X*.063,.022)
    for i in range(16):
        theta=math.tau*i/16
        rod("Spoke",alloy,hub+X*(.037*(-1)**i),hub+.282*(Y*math.sin(theta)+Z*math.cos(theta)),.0017,n=3)
    hoop("Disc brake",alloy,hub-X*.048,.068,.003,.009,14)
    for i in range(5):
        a=math.tau*i/5
        rotor=hub-X*.048
        rod("Rotor spider",alloy,rotor,rotor+(Y*math.cos(a)+Z*math.sin(a))*.066,.005,n=4)
    rod("Valve",carbon,hub+Z*.245,hub+Z*.274,.003,n=5)

joint=0
for a,b,r,t in [(bb,seat,.033,.014),(bb,head-Z*.12,.042,.026),
                (seat-Z*.161,head,.02,.031),(head-Z*.14,head,.034,.027)]:
    rod("Aero frame",team,a,b,r,t,9)
for sign in [-1,1]:
    axle=rear+X*.061*sign
    rod("Seat stay",carbon,axle,seat.lerp(bb,.29)+X*.012*sign,.011,.018)
    rod("Chain stay",carbon,axle,bb+X*.035*sign,.012,.023)
    rod("Fork blade",carbon,front+X*.052*sign,head-Z*.107+X*.023*sign,.013,.024)
    rod("Saddle rail",alloy,seat+X*.026*sign,seat+X*.026*sign-Y*.085+Z*.051,.006)
    tube("Compact drop",carbon,[(0,.49,.864),(.19*sign,.49,.864),(.20*sign,.55,.894),
                               (.205*sign,.575,.852),(.205*sign,.56,.792),(.205*sign,.46,.762)],.018)
    rod("Lever",alloy,(.202*sign,.574,.865),(.202*sign,.597,.791),.008)
rod("Stem",carbon,head,(0,.49,.864),.023)
oval("Saddle",rubber,(0,-.225,.944),.084,.144,.027)
rod("Seatpost",carbon,seat-Z*.165,seat,.018)
rod("Bottle",white,(0,.006,.42),(0,.164,.541),.037,.033,9)
rod("Bottle cap",accent,(0,.164,.541),(0,.188,.56),.024)
rod("Bottle band",team,(0,.06,.461),(0,.087,.482),.037)
for side in [-1,1]:
    tube("Bottle cage",carbon,[(side*.028,.02,.398),(side*.042,.003,.44),
                              (side*.041,.088,.506),(side*.026,.126,.48)],.004,5)
    rod("Hood",rubber,(side*.20,.525,.878),(side*.205,.578,.914),.021,.014,8)
    rod("Bar plug",alloy,(side*.205,.46,.762),(side*.205,.454,.762),.019)
hoop("Chainring",alloy,bb+X*.068,.095,.006,.011,24)
for i in range(5):
    a=i*math.tau/5
    rod("Crank spider",carbon,bb+X*.068,bb+X*.068+(Y*math.cos(a)+Z*math.sin(a))*.095,.014,.009,5)
for sign in [-1,1]:
    rod("Chain",alloy,bb+X*.068+Z*.095*sign,rear+X*.062+Z*.044*sign,.004,n=4)
rod("Cassette",alloy,rear+X*.036,rear+X*.065,.063,.029,10)
rod("Derailleur",carbon,rear+X*.067,rear+X*.067-Y*.035-Z*.083,.018)

joint=3
shape("Bib shorts",navy,[(0,-.212,.912,.088,.078),(0,-.222,.965,.151,.117),
                        (0,-.227,1.036,.174,.15),(0,-.206,1.111,.16,.135),
                        (0,-.16,1.163,.132,.114)],16)
shape("Fitted jersey",team,[(0,-.174,1.083,.156,.132),(0,-.162,1.128,.168,.17),
                           (0,-.102,1.195,.161,.188),(0,.006,1.265,.18,.216),
                           (0,.092,1.333,.208,.188),(0,.137,1.38,.202,.149),
                           (0,.171,1.409,.141,.097),(0,.195,1.42,.09,.062)],20)
shape("Waist gripper",navy,[(0,-.178,1.083,.161,.14),(0,-.164,1.106,.17,.165)],16)
bpy.context.view_layer.update()
jersey=scene.objects["Fitted jersey"]


def jersey_back(x,z,offset):
    hit,point,_,_=jersey.ray_cast((x,-1,z),Y)
    if not hit:
        raise ValueError((x,z))
    return point-Y*offset


for side in [-1,1]:
    rod("Side panel",navy,(side*.158,-.16,1.105),(side*.184,.109,1.351),.014,.026)
    tube("Pocket trim",white,[jersey_back(side*i*.027,1.178,.002) for i in range(6)],.003,5)


def panel(name,color,x1,x2,v1,v2,offset):
    rows=[]
    steps=8 if name=="Number bib" else 3
    for j in range(steps+1):
        v=v1+(v2-v1)*j/steps
        row=[]
        for i in range(7):
            x=x1+(x2-x1)*i/6
            row.append(jersey_back(x,1.196+.108*v,offset))
        rows.append(row)
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata([p for row in rows for p in row],[],
                     [(i,i+1,i+8,i+7) for i in range(steps*7) if i%7<6])
    mesh.update()
    obj=bpy.data.objects.new(name,mesh)
    scene.collection.objects.link(obj)
    mesh.materials.append(materials[color])
    obj["part"]=joint
    obj["paint"]=color


panel("Number bib",white,-.095,.095,0.,1.,.003)
panel("Bib header",accent,-.095,.095,.85,1.,.005)
for digit,x in enumerate([-.044,.044]):
    for i,(l,r,b,t) in enumerate([(-2,2,6,7),(1,2,3,7),(1,2,0,4),(-2,2,0,1),
                                  (-2,-1,0,4),(-2,-1,3,7),(-2,2,3,4)]):
        joint=17+7*digit+i
        panel("Bib digit",navy,x+l*.014,x+r*.014,.08+b*.1,.08+t*.1,.009)
joint=3
rod("Neck",skin,(0,.221,1.322),(0,.314,1.446),.081,.072,10)
oval("Jaw",skin,(0,.366,1.444),.091,.108,.122,14)
oval("Nose",skin,(0,.467,1.399),.017,.026,.025,8)
oval("Lip",hair,(0,.452,1.374),.023,.008,.005,7)
oval("Hair",hair,(0,.326,1.491),.101,.113,.099,14)
for side in [-1,1]:
    oval("Ear",skin,(side*.093,.346,1.441),.017,.024,.036,7)
    rod("Retention strap",carbon,(side*.102,.295,1.486),(side*.067,.401,1.354),.005)
    rod("Glasses",navy,(side*.101,.331,1.461),(side*.091,.437,1.43),.007)
oval("Visor",lens,(0,.441,1.432),.105,.056,.046,14)
shape("Aero helmet",team,[(0,.338,1.475,.109,.147),(0,.327,1.512,.122,.177),
                          (0,.333,1.57,.108,.155),(0,.345,1.606,.069,.104),
                          (0,.346,1.62,.023,.052)],18)
for side in [-1,1]:
    for x in [.034,.076]:
        tube("Vents",carbon,[(side*x,.166+x*.45,1.503),(side*x,.204+x*.26,1.562),
                             (side*x,.271,1.612-x*.27),(side*x,.391,1.615-x*.33)],.011,5)
oval("Helmet adjuster",navy,(0,.199,1.473),.045,.025,.02)

def segment(name,code,a,b,levels):
    global joint
    joint=code
    u,v=basis(a,b)
    parts[code]=(a,b,u,v)
    for color,profile in levels:
        rings(name,color,[circle(a+(b-a)*t,u*w,v*r,10) for t,w,r in profile])


for i,side in enumerate([-1,1]):
    hip=V((side*.096,-.202,1.014))
    foot=bb+V((side*.127,0,.172*side+.051))
    knee=V((side*.134,.093,.667+.13*side))
    shoulder=V((side*.166,.127,1.316))
    elbow=V((side*.256,.212,1.062))
    hand=V((side*.202,.539,.887))
    code=4+i*6
    segment("Thigh",code,hip,knee,[
        (navy,[(-.17,.045,.059),(-.05,.087,.107),(.16,.095,.111),(.39,.091,.106),(.63,.08,.092)]),
        (team,[(.63,.081,.093),(.69,.078,.088)]),
        (skin,[(.69,.077,.087),(.83,.071,.074),(.99,.057,.058),(1.08,.039,.037)])])
    segment("Calf",code+1,knee,foot,[
        (skin,[(-.09,.032,.031),(.02,.057,.058),(.22,.058,.068),(.38,.057,.063),(.58,.041,.046)]),
        (white,[(.58,.043,.048),(.79,.033,.036),(1.,.036,.038)]),
        (team,[(.615,.043,.047),(.646,.042,.046)])])
    joint=code+2
    parts[joint]=(foot,)
    oval("Road shoe",white,foot+V((0,.057,-.009)),.055,.133,.05)
    oval("Sole",rubber,foot+V((0,.059,-.041)),.054,.135,.014)
    rod("Cleat",alloy,foot-Z*.054-X*.036*side,foot-Z*.054+X*.022*side,.012)
    for y in [.028,.071]:
        rod("Shoe closure",carbon,foot+V((-.046,y,.019)),foot+V((.046,y,.019)),.008)
    segment("Crank",code+3,bb+X*.08*side,foot-Z*.051,[(carbon,[(0,.017,.021),(1,.014,.017)])])
    segment("Sleeve",code+4,shoulder,elbow,[
        (team,[(-.22,.043,.04),(-.05,.076,.085),(.22,.082,.084),(.55,.063,.07)]),
        (navy,[(.55,.064,.071),(.66,.062,.066)]),
        (skin,[(.66,.061,.064),(1.07,.043,.044)])])
    segment("Forearm",code+5,elbow,hand,[
        (skin,[(-.09,.027,.028),(.1,.05,.052),(.3,.051,.056),(.85,.031,.033)]),
        (carbon,[(.85,.035,.038),(1.,.045,.044),(1.11,.031,.03)])])

joint=16
shape("Waist",navy,[(0,0,.756,.164,.104),(0,0,.84,.186,.121),(0,0,.94,.158,.108)],10)
shape("Supporter jersey",team,[(0,0,.895,.193,.14),(0,0,.926,.194,.14),(0,0,.98,.171,.128),
                               (0,.013,1.22,.195,.139),(0,.021,1.38,.235,.14),
                               (0,.022,1.45,.14,.088)],10)
rod("Neck",skin,(0,.02,1.41),(0,.04,1.55),.074)
oval("Head",skin,(0,.04,1.595),.096,.111,.14)
oval("Hair",hair,(0,.014,1.633),.104,.099,.12)
oval("Nose",skin,(0,.15,1.594),.019,.022,.029,6)
oval("Mouth",hair,(0,.14,1.559),.033,.012,.008,6)
oval("Collar",white,(0,.021,1.437),.116,.104,.024,10)
joint=33
oval("Cap",navy,(0,.028,1.692),.112,.13,.084)
oval("Visor",team,(0,.138,1.684),.101,.092,.012)
joint=34
oval("Ponytail",hair,(0,-.091,1.555),.073,.081,.163,8)
for side in [-1,1]:
    joint=16
    oval("Ear",skin,(side*.094,.032,1.593),.018,.027,.039,6)
    oval("Shades",carbon,(side*.046,.14,1.62),.049,.021,.027,7)
    knee=(side*.126,.048,.485)
    shape("Trouser",navy,[(side*.154,0,.081,.05,.058),(side*.154,0,.136,.054,.056),
                          (side*.14,.005,.34,.071,.074),(*knee,.074,.078),
                          (side*.093,.012,.706,.09,.102),(side*.083,0,.855,.092,.111)],8)
    oval("Trainer",white,(side*.155,.046,.06),.068,.127,.053,7)
    oval("Outsole",navy,(side*.155,.046,.019),.069,.128,.018,8)
    joint=31 if side<0 else 32
    elbow=V((side*.36,.115,1.54))
    wrist=V((side*.26,.209,1.827))
    rod("Sleeve",team,(side*.16,.01,1.344),elbow,.103,.071)
    oval("Shoulder",team,(side*.16,.01,1.344),.105,.105,.106,7)
    oval("Elbow",skin,elbow,.069,.069,.069,7)
    rod("Raised arm",skin,elbow,wrist,.069,.04)
    oval("Hand",skin,wrist+Z*.041,.043,.031,.053,7)
    for i in range(4):
        x=side*(i-1.5)*.019
        rod("Finger",skin,wrist+V((x,0,.066)),
            wrist+V((x*1.35,.012,[.128,.137,.129,.113][i])),.011,.008,5)
    oval("Thumb",skin,wrist+V((-side*.036,.013,.041)),.023,.022,.042,7)
    rod("Cuff",white,wrist-Z*.037,wrist,.052)

for obj in scene.objects:
    if obj["part"]==16 or obj["part"]>=31:
        obj.location.x=1.5
bpy.context.view_layer.update()
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(folder/"peloton.blend"),compress=True)

buffers=[(bytearray(),bytearray()) for _ in range(4)]
def emit(obj,mesh,target):
    code=obj["part"]
    vertices,indices=buffers[target]
    mesh.calc_loop_triangles()
    offset=len(vertices)//10
    for vert in mesh.vertices:
        p=vert.co.copy()
        if code in parts:
            p-=parts[code][0]
            if len(parts[code])>1:
                a,b,u,v=parts[code]
                p=V((p.dot(u),p.dot(v),p.dot(b-a)/(b-a).length_squared))
        normal=vert.normal
        sun=max(0.,normal.dot(V((-.61,-.3,.73))))
        light=max(.37,min(1.2,.72+.17*normal.z+.33*sun))
        vertices.extend(struct.pack("<hhhBBBB",*(round(x*10000) for x in p),code,obj["paint"],
                                    round(light*200),round(sun**8*36)))
    for tri in mesh.loop_triangles:
        indices.extend(struct.pack("<3H",*(offset+i for i in tri.vertices)))
proxies=[]
for obj in scene.objects:
    code=obj["part"]
    fan=code==16 or code>=31
    emit(obj,obj.data,int(fan))
    name=obj.name.split(".")[0]
    if fan and name not in {
        "Supporter jersey","Waist","Trouser","Head","Hair","Cap","Trainer",
        "Sleeve","Raised arm","Hand","Shoulder","Neck","Ponytail","Shades"
    }:
        continue
    if not fan and name in {"Valve","Rotor spider","Bottle cage","Shoe closure","Ear","Lip",
                             "Helmet adjuster","Saddle rail","Cleat","Bottle band","Bar plug",
                             "Derailleur","Disc brake","Cassette","Crank spider","Retention strap"}:
        continue
    if name not in {"Fitted jersey","Pocket trim","Number bib","Bib digit","Bib header"}:
        mod=obj.modifiers.new("Distance simplification","DECIMATE")
        mod.ratio=.18 if fan else .32 if name!="Spoke" else .45
    proxies.append((obj,2 if fan else 3))
deps=bpy.context.evaluated_depsgraph_get()
for obj,target in proxies:
    emit(obj,obj.evaluated_get(deps).data,target)

for name,(vertices,indices) in zip(["peloton","supporter","crowd","group"],buffers):
    output=folder/(name+".mesh")
    output.write_bytes(struct.pack("<I",len(vertices)//10)+vertices+indices)
    print(name,len(vertices)//10,"vertices,",len(indices)//6,"triangles")
