import cv2,numpy as np,potrace,sys
im=cv2.imread('logo-asli.png',cv2.IMREAD_UNCHANGED); a=im.astype(float)
alpha=a[...,3:]/255 if im.shape[2]==4 else 1; rgb=a[...,:3]*alpha+255*(1-alpha); g=rgb.mean(2)
lo,hi=g[300,670],255; cov=np.clip((hi-g)/(hi-lo),0,1)
S=float(sys.argv[1]) if len(sys.argv)>1 else 1.0; big=cv2.resize(cov,None,fx=S,fy=S,interpolation=cv2.INTER_CUBIC); big=cv2.GaussianBlur(big,(0,0),float(sys.argv[2]) if len(sys.argv)>2 else 1.6)
plist=potrace.Bitmap(big<=.5).trace(turdsize=200,alphamax=1.1,opttolerance=float(sys.argv[3]) if len(sys.argv)>3 else 1.2)
pts=lambda p:(p.x/S,p.y/S)
ys,xs=np.where(cov>.5); x0,y0,x1,y1=xs.min(),ys.min(),xs.max()+1,ys.max()+1; print('kotak',x0,y0,x1,y1)
f=lambda p:'%.1f %.1f'%(pts(p)[0]-x0,pts(p)[1]-y0); d=[]; n=0
for c in plist:
    d.append('M'+f(c.start_point))
    for s in c.segments:
        n+=1; d.append('L'+f(s.c)+'L'+f(s.end_point) if s.is_corner else 'C'+f(s.c1)+' '+f(s.c2)+' '+f(s.end_point))
    d.append('Z')
d=''.join(d); open('logo.path','w').write(d); W,H=x1-x0,y1-y0
open('logo.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}"><path fill="#4C019A" fill-rule="evenodd" d="{d}"/></svg>'); print(W,H,'segmen',n,'kontur',len(plist),len(d))
