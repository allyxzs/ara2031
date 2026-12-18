#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#a3e635"; TITLE = "ARA 2031"; NAME = "Sidewalk Delivery Robot Planner"; KIND = "sidewalk"
def font(size):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, size)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def draw_motif(d, x, y, s, t):
    c = hexrgb(ACCENT)
    if KIND == "signals":
        for i,col in enumerate([(239,68,68),(245,158,11),(34,197,94)]):
            d.rounded_rectangle([x,y,x+70*s,y+190*s],radius=20*s,outline=c,width=max(2,int(3*s)))
            d.ellipse([x+16*s,y+(18+i*58)*s,x+54*s,y+(56+i*58)*s],fill=col if i==2 else tuple(v//3 for v in col))
        for i in range(3):
            pts=[(x+(100+j*14)*s, y+(45+i*55+18*math.sin(j/3+t))*s) for j in range(22)]
            d.line(pts,fill=c,width=max(2,int(5*s)))
    elif KIND == "busloop":
        d.ellipse([x,y,x+380*s,y+200*s],outline=c,width=max(2,int(7*s)))
        for i in range(6):
            cx,cy=x+(190+185*math.cos(i*1.047+t*.2))*s,y+(100+95*math.sin(i*1.047+t*.2))*s
            d.ellipse([cx-13*s,cy-13*s,cx+13*s,cy+13*s],fill=(11,15,26),outline=c,width=max(2,int(5*s)))
        d.rounded_rectangle([x+150*s,y+72*s,x+230*s,y+122*s],radius=14*s,fill=c)
    elif KIND == "dispatch":
        for i in range(26):
            cx,cy=x+((i*61)%380)*s,y+((i*43)%200)*s; r=(4+i%4*3)*s
            d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=c)
        d.line([(x+20*s,y+180*s),(x+150*s,y+100*s),(x+250*s,y+140*s),(x+360*s,y+30*s)],fill=(255,255,255),width=max(2,int(4*s)))
        px,py=x+(20+340*((t%10)/10))*s,y+(180-150*((t%10)/10))*s
        d.ellipse([px-12*s,py-12*s,px+12*s,py+12*s],fill=(255,255,255))
    elif KIND == "sidewalk":
        for i in range(5):
            d.rounded_rectangle([x+i*76*s,y+(150-i*28)*s,x+(i*76+76)*s,y+(168-i*28)*s],radius=6*s,fill=tuple(int(v*(.35+.16*i)) for v in c))
        rx=x+(40+280*((t%10)/10))*s; ry=y+(70-30*((t%10)/10))*s
        d.rounded_rectangle([rx,ry,rx+64*s,ry+46*s],radius=16*s,outline=c,width=max(2,int(4*s)))
        d.ellipse([rx+14*s,ry+16*s,rx+28*s,ry+30*s],fill=c); d.ellipse([rx+38*s,ry+16*s,rx+52*s,ry+30*s],fill=c)
    else:
        d.line([(x+40*s,y+120*s),(x+200*s,y+20*s),(x+360*s,y+120*s),(x+360*s,y+200*s),(x+40*s,y+200*s),(x+40*s,y+120*s)],fill=c,width=max(2,int(6*s)),joint="curve")
        nodes=[(200,110),(110,140),(290,140),(200,52),(150,182),(252,182)]
        for nx,ny in nodes: d.line([(x+200*s,y+110*s),(x+nx*s,y+ny*s)],fill=c,width=max(1,int(3*s)))
        for i,(nx,ny) in enumerate(nodes):
            r=(11+3*math.sin(t+i))*s; d.ellipse([x+nx*s-r,y+ny*s-r,x+nx*s+r,y+ny*s+r],fill=(17,24,39),outline=c,width=max(2,int(4*s)))
def frame(w,h,t):
    img=Image.new("RGB",(w,h),(7,11,20)); d=ImageDraw.Draw(img,"RGBA"); c=hexrgb(ACCENT)
    d.ellipse([-w*.2,-h*.5,w*.55,h*.35],fill=c+(46,)); d.ellipse([w*.62,h*.55,w*1.25,h*1.3],fill=c+(34,))
    d.rounded_rectangle([28,24,250,64],radius=20,fill=(255,255,255,18),outline=(255,255,255,60))
    d.text((48,34),TITLE+"  ·  127.0.0.1",font=font(19),fill=(248,250,252))
    d.text((30,84),NAME,font=font(40 if w>900 else 27),fill=(248,250,252))
    draw_motif(d,60,146 if w>900 else 124,(w-120)/500,t)
    for i in range(4):
        bx=30+i*((w-60)//4); bw=(w-60)//4-14; by=h-150
        d.rounded_rectangle([bx,by,bx+bw,by+112],radius=20,fill=(255,255,255,16),outline=c+(150,))
        d.text((bx+16,by+16),str([86,64,42,97][i]+int(3*math.sin(t+i))),font=font(38),fill=c)
        d.rounded_rectangle([bx+16,by+78,bx+bw-16,by+90],radius=6,fill=(255,255,255,40))
        d.rounded_rectangle([bx+16,by+78,bx+16+(bw-32)*([.86,.64,.42,.97][i]),by+90],radius=6,fill=c)
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1200,760,1.2).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(720,450,i*.55) for i in range(14)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets/print.png assets/demo.gif")
if __name__=="__main__": main()
