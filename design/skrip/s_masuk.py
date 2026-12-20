from draw import *
from pages import goto
import json,os
goto('Wallpaper')
if os.path.exists('masuk.ids'): run('edit.delete',ids=json.load(open('masuk.ids')))
BG='#18121E'; BLOB='#2E164E'; DEEP='#7410D2'; NEON='#AE3DFB'; MARK='#C264F4'; SOFT='#E9D5FF'
ARCH='M11.39.605C10.376 3.092 9.764 4.72 8.635 7.132c.693.734 1.543 1.589 2.923 2.554-1.484-.61-2.496-1.224-3.252-1.86C6.86 10.842 4.596 15.138 0 23.395c3.612-2.085 6.412-3.37 9.021-3.862a6.61 6.61 0 01-.171-1.547l.003-.115c.058-2.315 1.261-4.095 2.687-3.973 1.426.12 2.534 2.096 2.478 4.409a6.52 6.52 0 01-.146 1.243c2.58.505 5.352 1.787 8.914 3.844-.702-1.293-1.33-2.459-1.929-3.57-.943-.73-1.926-1.682-3.933-2.713 1.38.359 2.367.772 3.137 1.234-6.09-11.334-6.582-12.84-8.67-17.74z'
FEDORA='M12.001 0C5.376 0 .008 5.369.004 11.992H.002v9.287h.002A2.726 2.726 0 0 0 2.73 24h9.275c6.626-.004 11.993-5.372 11.993-11.997C23.998 5.375 18.628 0 12 0zm2.431 4.94c2.015 0 3.917 1.543 3.917 3.671 0 .197.001.395-.03.619a1.002 1.002 0 0 1-1.137.893 1.002 1.002 0 0 1-.842-1.175 2.61 2.61 0 0 0 .013-.337c0-1.207-.987-1.672-1.92-1.672-.934 0-1.775.784-1.777 1.672.016 1.027 0 2.046 0 3.07l1.732-.012c1.352-.028 1.368 2.009.016 1.998l-1.748.013c-.004.826.006.677.002 1.093 0 0 .015 1.01-.016 1.776-.209 2.25-2.124 4.046-4.424 4.046-2.438 0-4.448-1.993-4.448-4.437.073-2.515 2.078-4.492 4.603-4.469l1.409-.01v1.996l-1.409.013h-.007c-1.388.04-2.577.984-2.6 2.47a2.438 2.438 0 0 0 2.452 2.439c1.356 0 2.441-.987 2.441-2.437l-.001-7.557c0-.14.005-.252.02-.407.23-1.848 1.883-3.256 3.754-3.256z'
def ribbon(F,d,color,w,name): F.add('vector.create',path=d,x=0,y=0,name=name,props={'fill':None,'stroke':color,'strokeWeight':w,'strokeCap':'round','strokeJoin':'round'})
def scallop(cx,cy,R=199,a=12,lobes=8,n=96):
    import math
    P=[(cx+(R+a*math.cos(lobes*t))*math.cos(t),cy+(R+a*math.cos(lobes*t))*math.sin(t)) for t in (2*math.pi*k/n for k in range(n))]
    d=f'M{P[0][0]:.1f} {P[0][1]:.1f}'                       # Catmull-Rom through the points, as cubic curves
    for k in range(n):
        p0,p1,p2,p3=P[k-1],P[k],P[(k+1)%n],P[(k+2)%n]
        d+='C'+' '.join(f'{v:.1f}' for v in (p1[0]+(p2[0]-p0[0])/6,p1[1]+(p2[1]-p0[1])/6,p2[0]-(p3[0]-p1[0])/6,p2[1]-(p3[1]-p1[1])/6,*p2))
    return d+'Z'
def scene(name,x,flip=False):
    """Blobs sit where the clock (bottom left) and the gauges (top right) are, so widgets stay readable."""
    F=Frame(name,x,0,1600,1068,BG)
    for cx,cy,n in ((1458,146,'Bentuk kanan'),(142,922,'Bentuk kiri')): F.add('vector.create',path=scallop(cx,cy),x=0,y=0,name=n,props={'fill':BLOB})
    return F
def lines(F):
    ribbon(F,'M-20 112C92 122 196 196 318 194C448 190 450 70 424 -24',DEEP,18,'Pita ungu tua'); ribbon(F,'M-20 198C64 224 150 236 218 206C300 168 286 70 262 -20',NEON,26,'Pita terang')
    ribbon(F,'M1172 1090C1140 968 1176 874 1268 878C1384 884 1452 950 1620 954',DEEP,18,'Pita ungu tua'); ribbon(F,'M1336 1090C1306 984 1322 872 1418 850C1494 832 1556 862 1620 868',NEON,26,'Pita terang')
ids=[]
def logo_at(F,kind,cx,cy,h,color=MARK):
    if kind=='arch': F.path(ARCH,cx-h*21.69/22.79/2,cy-h/2,h*21.69/22.79,h,color,name='Logo Arch')
    elif kind=='fedora': F.path(FEDORA,cx-h/2,cy-h/2,h,h,color,name='Logo Fedora')
    else: F.logo(cx-h*LW/LH/2,cy-h/2,h,color)
# Login and lock screen: the clock of the system sits in the top third, the password field in the middle blurs all of this
F=scene('Latar login dan kunci',4*1720); lines(F)
logo_at(F,'aoc',800,560,200)
F.text('Aocsyslabs',500,684,58,'#FFFFFF','ExtraBold',600,'center'); F.text('LINUX',500,764,23,MARK,'Bold',600,'center',ls=15)
ids.append(F.done()); json.dump(ids,open('masuk.ids','w')); shot(ids[0],'out-masuk.png')
# Account picture: the mark on a violet disc
A=Frame('Foto akun',4*1720,1200,512,512,DEEP); A.logo(256-300*LW/LH/2,106,300,'#FFFFFF'); ids.append(A.done()); json.dump(ids,open('masuk.ids','w')); shot(ids[1],'out-akun.png')
