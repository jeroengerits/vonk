from pathlib import Path
from PIL import Image, ImageDraw
import sys

root = Path(__file__).resolve().parents[1]/"portfolio"
names = "Sprint Chase Supporter Grove Village Balcony Verge Furniture Finish Course Summits".split()
names += "Cheer SupporterBack Rail FlagsBack Banner FinishBack VergeBack GroveBack".split()
names += ["Crossing","Ridgeline"]
for mode in sys.argv[1:]:
    comparison = mode == "compare"
    cols = 2 if comparison else 3
    w = 960 if comparison else 320
    h = w*5//8
    items = [(s,n) for n in names for s in (["before","after"] if comparison else [mode])]
    sheet = Image.new("RGB",(w*cols,(h+26)*((len(items)+cols-1)//cols)), "#112131")
    draw = ImageDraw.Draw(sheet)
    for i,(s,n) in enumerate(items):
        x,y = (i%cols)*w,(i//cols)*(h+26)
        path = root/s/(n+".png")
        if path.exists():
            with Image.open(path) as image:
                sheet.paste(image.resize((w,h),Image.Resampling.LANCZOS),(x,y+26))
            draw.text((x+10,y+5),s.upper()+"   /   "+n,fill="#ffe29a",font_size=15)
    sheet.save(root/(mode+".jpg"),quality=94)
