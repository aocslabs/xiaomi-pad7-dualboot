from draw import *
from pages import goto
import json,os
goto('Logo dan fastfetch')
if os.path.exists('logo.ids'): run('edit.delete',ids=json.load(open('logo.ids')))
MONO='Liberation Mono'; ids=[]
def blocks(F,x,y,cw,ch,color):
    q=" ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"; d=[]
    for r,l in enumerate(open('logo-blok.txt',encoding='utf-8').read().split('\n')):
        for half in (0,1):
            bits=[(q.index(c)>>(half*2+k))&1 for c in l for k in (0,1)]+[0]; st=None
            for i,b in enumerate(bits):
                if b and st is None: st=i
                if not b and st is not None: d.append(f'M{st*cw/2} {(r+half/2)*ch}H{i*cw/2}V{(r+half/2+.5)*ch}H{st*cw/2}Z'); st=None
    F.add('vector.create',path=''.join(d),x=x,y=y,name='Logo blok',props={'fill':color})
F=Frame('Fastfetch',0,0,1600,1068,TERM); m=dict(font=MONO,lh=28)
def prompt(y,c): F.text('pengguna@aocsyslabs',64,y,21,W,'Bold',**m); F.text(':~$ '+c,64+19*12.6,y,21,W,**m)
prompt(56,'fastfetch'); blocks(F,76,132,12.6,28,TINT); x=64+12.6*36+60
F.text('pengguna@aocsyslabs',x,132,21,TINT,'Bold',**m); F.rect(x,172,12.6*19,1,'#6A6A6A',name='Garis')
for k,(a,b) in enumerate((('OS','Project Aocsyslabs aarch64'),('Host','Xiaomi Pad 7'),('Kernel','Linux 7.3.9-8-unstable'),('WM','Hyprland 0.57.2 (Wayland)'),('Shell','Serpantinum 2.7.4'),('Display','3200x2136 @ 144 Hz'),('CPU','Snapdragon 7+ Gen 3 (8) @ 2.80 GHz'),('GPU','Adreno 732'),('Memory','1.85 GiB / 7.21 GiB (26%)'),('Disk (/)','9.80 GiB / 47.0 GiB (21%) - ext4'),('Battery','98% [AC Connected]'),('Base','Fedora Linux'))):
    y=190+k*40; F.text(a,x,y,21,W,'Bold',**m); F.text(b,x+150,y,21,'#CFCFCF',**m)
F.text('GitHub',x,684,21,W,'Bold',**m); F.text('github.com/aocslabs',x+150,684,21,W,'Bold',**m)
for k,c in enumerate(('#000000','#3A3A3A','#6A6A6A','#9A9A9A','#CFCFCF','#FFFFFF',TINT,PUR)): F.rect(x+k*44,744,44,28,c,name='Warna')
prompt(860,''); F.rect(64+23*12.6,862,12,26,W,name='Kursor'); ids.append(F.done())
F=Frame('Logo',1720,0,1600,1068,W); F.logo(150,130,420); h=64
F.text('Project',560,232,44,INK); F.text('Aocsyslabs',560,284,92,INK,'Bold',ls=-1.5,lh=110); F.github(564,420,32,INK,size=26)
F.rect(0,660,1600,408,K,name='Dasar hitam'); F.lockup(96,740,120,W); F.github(96,920,30,W,size=24)
for s,xx in ((160,640),(96,840),(64,976),(40,1080),(24,1160)): F.chip(xx,740+(160-s)/2,s)
F.text(open('logo-ascii.txt').read().rstrip('\n'),1200,96,17,PUR,'Bold',font=MONO,lh=20.5,name='ASCII murni')
for k,(c,t) in enumerate(((PUR,'#4C019A'),('#000000','#000000'),('#FFFFFF','#FFFFFF'))): F.rect(1260+k*92,740,72,72,c,12,name='Warna '+t,stroke='#6A6A6A',strokeWeight=1.5); F.text(t,1250+k*92,824,15,W,w=92,align='center')
ids.append(F.done()); json.dump(ids,open('logo.ids','w'))
for i,n in enumerate(ids,1): shot(n,f'out-logo{i}.png')
