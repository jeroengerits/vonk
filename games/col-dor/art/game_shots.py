import os
import subprocess
import sys
from pathlib import Path
from PIL import Image, ImageDraw

root=Path(__file__).resolve().parents[1]/"portfolio"
mode=sys.argv[1]
assert mode in ("before","after","draft")
out=root/("game-"+mode)
out.mkdir(exist_ok=True)
shots=[("Provence",1,98),("Pines",2,650),("Rain",2,1030),("Riviera",3,1380)]
sheet=Image.new("RGB",(2048,len(shots)*608),"#152337")
draw=ImageDraw.Draw(sheet)
with (out/"stats.txt").open("w") as log:
    for row,(name,stage,distance) in enumerate(shots):
        ppm=out/(name+".ppm")
        result=subprocess.run(["target/release/col-dor","--preview",str(ppm),str(stage),str(distance)],
                              env=dict(os.environ,COL_DOR_FRAME_STATS="1"),check=True,capture_output=True,text=True)
        line=f"{name} {stage} {distance} {result.stdout.strip()} {result.stderr.strip()}"
        print(line)
        print(line,file=log)
        with Image.open(ppm) as im: im.save(ppm.with_suffix(".png"))
        ppm.unlink()
        if mode!="before":
            for col,version in enumerate(("before",mode)):
                x,y=1024*col,608*row
                draw.text((x+12,y+5),f"{version.upper()}   /   {name}   {distance} m",fill="#ffdd79",font_size=18)
                with Image.open(root/("game-"+version)/(name+".png")) as im: sheet.paste(im,(x,y+32))
if mode!="before":
    sheet.save(root/("game-compare-"+mode+".jpg"),quality=96)
    sheet.resize((920,1092)).save(root/("game-review-"+mode+".jpg"),quality=94)
