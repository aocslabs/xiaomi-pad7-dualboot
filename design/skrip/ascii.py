import cv2,numpy as np,sys
from PIL import Image,ImageDraw,ImageFont
cols,rows=int(sys.argv[1]),int(sys.argv[2]); CW,CH=24,48; sub=(6,12)
i=cv2.imread('logo-asli.png',-1); g=((i[...,3]/255.)*(1-np.clip((i[...,:3].mean(2)-77)/178,0,1)))[188:1103,277:952].astype(np.float32)
T=cv2.resize(g,(cols*sub[0],rows*sub[1]),interpolation=cv2.INTER_AREA)
F=ImageFont.truetype(r'C:\Windows\Fonts\consolab.ttf',42); chars=" .'`,:;-_~=+/\\|()<>7LJVYTbdpqPoO08%#@M"
G={}
for c in chars:
    m=Image.new('L',(CW,CH),0); ImageDraw.Draw(m).text((CW/2,36),c,fill=255,font=F,anchor='ms'); G[c]=cv2.resize(cv2.GaussianBlur(np.array(m,np.float32)/255,(0,0),3),sub,interpolation=cv2.INTER_AREA)
k=1/G['#'].mean(); G={c:np.clip(v*k,0,1.25) for c,v in G.items()}; out=[]
for r in range(rows):
    l=''
    for c in range(cols):
        t=T[r*sub[1]:(r+1)*sub[1],c*sub[0]:(c+1)*sub[0]]
        l+= '#' if t.mean()>.93 else ' ' if t.mean()<.04 else min(G,key=lambda x:((cv2.GaussianBlur(t,(0,0),.8)-G[x])**2).sum())
    out.append(l.rstrip())
open('logo-ascii.txt','w',newline='\n').write('\n'.join(out)+'\n'); print('\n'.join(out))
# quadrant-block version: 2x2 dots per cell, same size
q=" ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"; B=cv2.resize(g,(cols*2,rows*2),interpolation=cv2.INTER_AREA)>.5
blk='\n'.join(''.join(q[B[2*r,2*c]+2*B[2*r,2*c+1]+4*B[2*r+1,2*c]+8*B[2*r+1,2*c+1]] for c in range(cols)).rstrip() for r in range(rows)); open('logo-blok.txt','w',encoding='utf-8',newline='\n').write(blk+'\n'); print(blk)
