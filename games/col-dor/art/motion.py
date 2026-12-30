import os
import subprocess
import sys
from pathlib import Path
from PIL import Image, ImageDraw

version=sys.argv[1]
root=Path(__file__).resolve().parents[1]/"portfolio"/"motion"
folder=root/version
folder.mkdir(parents=True,exist_ok=True)
shots=[("Provence",72),("Pines",625),("Riviera",1330)]
for stage,(name,start) in enumerate(shots,1):
    log=folder/(name+".txt")
    if not log.exists():
        result=subprocess.run(["target/release/col-dor","--preview",str(folder/name),str(stage),str(start),"300"],
                              env=dict(os.environ,COL_DOR_FRAME_STATS="1"),check=True,capture_output=True,text=True)
        for ppm in folder.glob(name+"-*.ppm"):
            with Image.open(ppm) as im: im.save(ppm.with_suffix(".png"))
            ppm.unlink()
        log.write_text(result.stdout+result.stderr)
    frames=[dict(item.split("=") for item in line.split()[1:]) for line in log.read_text().splitlines() if line.startswith("frame ")]
    assert len(frames)==300
    times=sorted(int(r["draw_total_us"]) for r in frames[10:])
    print(name,len(times),"median/p95/max us",times[144],times[275],times[-1],"over 20ms",sum(t>20000 for t in times),"mean triangles",sum(int(r["triangles"]) for r in frames)//300)
    if version=="before": continue
    for label,steps in [("route",[0,75,150,225,299]),("transition",[123,124,125,126,127])]:
        sheet=Image.new("RGB",(5*384,2*244),"#192337")
        pen=ImageDraw.Draw(sheet)
        for y,key in enumerate(["before",version]):
            for x,i in enumerate(steps):
                with Image.open(root/key/f"{name}-{i:04}.png") as im:
                    if label=="transition": im=im.crop((0,60,384,276))
                    sheet.paste(im.resize((384,216)),(x*384,y*244+28))
                pen.text((x*384+8,y*244+4),f"{name}   {key}   {i}",font_size=15)
        sheet.save(folder/f"{name}-{label}.jpg",quality=95)
if version!="before":
    crops=Image.new("RGB",(900,810))
    for row,((name,_),start) in enumerate(zip(shots,[124,123,125])):
        for k,key in enumerate(["before",version]):
            for x,i in enumerate(range(start,start+3)):
                with Image.open(root/key/f"{name}-{i:04}.png") as im:
                    crops.paste(im.crop((330,75,630,210)),(x*300,135*(2*row+k)))
    crops.save(root/"switches.png" if version=="final" else folder/"switches.png")
