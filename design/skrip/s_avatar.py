# GitHub avatar: the ASCII logo, violet on near-black. Characters sit on a grid, so it stays the terminal logo.
from PIL import Image, ImageDraw, ImageFont
L=[l.rstrip('\n') for l in open('logo-ascii.txt',encoding='utf-8')]
while not L[-1].strip(): L.pop()
S=1024; cols=max(map(len,L)); rows=len(L); ch=S*.86/rows; cw=ch*.5
f=ImageFont.truetype(r'C:\Windows\Fonts\consolab.ttf',round(ch*.98)); im=Image.new('RGB',(S,S),'#18121E'); d=ImageDraw.Draw(im)
x0,y0=(S-cols*cw)/2,(S-rows*ch)/2; a,b=(0xE9,0xD5,0xFF),(0xAE,0x3D,0xFB)
for r,l in enumerate(L):
    t=min(1,r/rows*1.25); c=tuple(round(a[i]+(b[i]-a[i])*t) for i in range(3))
    for k,g in enumerate(l):
        if g!=' ': d.text((x0+(k+.5)*cw,y0+(r+.5)*ch),g,font=f,fill=c,anchor='mm',stroke_width=1)
im.save('avatar-aocsyslabs.png')
T=Image.new('RGB',(1500,1024),'#fff'); T.paste(im,(0,0)); T.paste(im.resize((260,260),3),(1060,60)); T.paste(im.resize((80,80),3),(1060,380)); T.paste(im.resize((40,40),3),(1060,500)); T.save('../work/potret/lembar.png')
