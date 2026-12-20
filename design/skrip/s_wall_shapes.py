def ribbon(F,d,color,w,name): F.add('vector.create',path=d,x=0,y=0,name=name,props={'fill':None,'stroke':color,'strokeWeight':w,'strokeCap':'round','strokeJoin':'round'})
def scallop(cx,cy,R=199,a=12,lobes=8,n=96):
    import math
    P=[(cx+(R+a*math.cos(lobes*t))*math.cos(t),cy+(R+a*math.cos(lobes*t))*math.sin(t)) for t in (2*math.pi*k/n for k in range(n))]
    d=f'M{P[0][0]:.1f} {P[0][1]:.1f}'                       # Catmull-Rom through the points, as cubic curves
    for k in range(n):
        p0,p1,p2,p3=P[k-1],P[k],P[(k+1)%n],P[(k+2)%n]
        d+='C'+' '.join(f'{v:.1f}' for v in (p1[0]+(p2[0]-p0[0])/6,p1[1]+(p2[1]-p0[1])/6,p2[0]-(p3[0]-p1[0])/6,p2[1]-(p3[1]-p1[1])/6,*p2))
    return d+'Z'
