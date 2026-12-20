def blocks(F,x,y,cw,ch,color):
    q=" ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"; d=[]
    for r,l in enumerate(open('logo-blok.txt',encoding='utf-8').read().split('\n')):
        for half in (0,1):
            bits=[(q.index(c)>>(half*2+k))&1 for c in l for k in (0,1)]+[0]; st=None
            for i,b in enumerate(bits):
                if b and st is None: st=i
                if not b and st is not None: d.append(f'M{st*cw/2} {(r+half/2)*ch}H{i*cw/2}V{(r+half/2+.5)*ch}H{st*cw/2}Z'); st=None
    F.add('vector.create',path=''.join(d),x=x,y=y,name='Logo blok',props={'fill':color})
