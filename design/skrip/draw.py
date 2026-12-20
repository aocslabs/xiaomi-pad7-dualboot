import sys,time,base64
from fc import FC
f=FC()
PUR='#4C019A'; K='#000000'; DK='#242424'; INK='#111111'; MUT='#555555'; LINE='#DDDDDD'; PANEL='#F3F3F3'; W='#FFFFFF'; EDGE='#9A9A9A'; TINT='#9A55F5'; TERM='#0C0C0C'
LANG='id'
def T(i,e): return i if LANG=='id' else e
LOGO=open('logo.path').read(); LW,LH=675,915; FONT='Nunito Sans'
GH='M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z'
def run(c,**p): return f.tool('run_command',command=c,params=p)
def rid(r):
    import json
    s=r.get('structuredContent')
    if s is None: s=json.loads(next(c['text'] for c in r['content'] if c['type']=='text'))
    while isinstance(s,dict) and 'id' not in s and 'result' in s: s=s['result']
    return s['id']
def LANGS(): return LANG
class Frame:
    """One screen; children are sent in small batches so the drawing is visible in the window."""
    def __init__(s,name,x,y,w,h,fill=W,radius=0):
        run('view.set',zoom=min(1120/w,640/h),cx=x+w/2,cy=y+h/2)
        s.id=rid(run('frame.create',name=name,x=x,y=y,width=w,height=h,select=False,props={'fill':fill,'clip':True,'cornerRadius':radius})); s.q=[]
    def add(s,c,**p):
        p.update(parent=s.id,select=False); s.q.append({'command':c,'params':p})
        if len(s.q)>=5: s.flush()
    def flush(s):
        if s.q: f.tool('batch',commands=s.q); s.q=[]; time.sleep(.12)
    def rect(s,x,y,w,h,fill,r=0,name='Kotak',**k): s.add('shape.rectangle',x=x,y=y,width=w,height=h,name=name,props={'fill':fill,'cornerRadius':r,**k})
    def oval(s,x,y,w,h,fill,name='Lingkaran',**k): s.add('shape.ellipse',x=x,y=y,width=w,height=h,name=name,props={'fill':fill,**k})
    def path(s,d,x,y,w,h,fill,name='Bentuk',**k): s.add('vector.create',path=d,x=x,y=y,width=w,height=h,name=name,props={'fill':fill,**k})
    def line(s,d,x,y,color,weight,name='Garis'): s.add('vector.create',path=d,x=x,y=y,name=name,props={'fill':None,'stroke':color,'strokeWeight':weight,'strokeCap':'round','strokeJoin':'round'})
    def text(s,t,x,y,size=16,color=INK,style='Regular',w=None,align='left',lh=None,font=FONT,ls=0,name=None):
        pr={'fontFamily':font,'fontStyle':style,'fontSize':size,'fill':color,'textAlign':align,'lineHeight':lh or round(size*1.4),'letterSpacing':ls}
        p=dict(text=t,x=x,y=y,props=pr); 
        if w: p['width']=w
        if name: p['name']=name
        s.add('text.create',**p)
    def logo(s,x,y,h,color=PUR): s.path(LOGO,x,y,h*LW/LH,h,color,name='Logo Aocsyslabs')
    def chip(s,x,y,z):
        """The purple logo on its white app-icon square, for use on black."""
        s.rect(x,y,z,z,W,round(z*.22),name='Ikon'); h=z*.74; s.logo(x+(z-h*LW/LH)/2,y+(z-h)/2,h)
    def lockup(s,x,y,z,color):
        s.chip(x,y,z); tx=x+z*1.26
        s.text('Project',tx,y+z*.10,z*.26,color); s.text('Aocsyslabs',tx,y+z*.38,z*.40,color,'Bold',ls=-.2)
    def lang(s,x,y,w,h,size,labels,on_black=True):
        """Two-way language switch; the current language is the filled half."""
        s.rect(x,y,w,h,DK if on_black else PANEL,h/2,name='Pilihan bahasa'); k=0 if LANGS()=='id' else 1
        s.rect(x+4+k*(w/2-4),y+4,w/2-4,h-8,W if on_black else K,h/2-4,name='Bahasa terpilih')
        for i,t in enumerate(labels):
            c=(K if on_black else W) if i==k else (W if on_black else INK)
            s.text(t,x+i*w/2,y+h/2-size*.7,size,c,'Bold' if i==k else 'Regular',w=w/2,align='center')
    def github(s,x,y,h,color,label='github.com/aocslabs',size=None):
        s.path(GH,x,y,h,h,color,name='Logo GitHub'); s.text(label,x+h*1.5,y+h/2-(size or h*.8)*.7,size or h*.8,color,'SemiBold')
    def check(s,x,y,z,color,weight=2.5): s.line(f'M0 {z*.5}L{z*.36} {z*.85}L{z} {z*.1}',x,y,color,weight,'Centang')
    def droid(s,cx,y,w,color,eye):
        r=w/2; s.path(f'M0 {r}A{r} {r} 0 0 1 {w} {r}Z',cx-r,y+w*.22,w,r,color,name='Android')
        s.line(f'M0 0L{w*.13} {w*.22}',cx-w*.33,y+w*.06,color,w*.07,'Antena'); s.line(f'M{w*.13} 0L0 {w*.22}',cx+w*.20,y+w*.06,color,w*.07,'Antena')
        for dx in (-.21,.21): s.oval(cx+w*dx-w*.045,y+w*.45,w*.09,w*.09,eye,name='Mata')
    def power(s,cx,y,z,color,weight): s.line(f'M{z*.28} {z*.18}A{z*.42} {z*.42} 0 1 0 {z*.72} {z*.18}M{z*.5} 0L{z*.5} {z*.46}',cx-z/2,y,color,weight,'Ikon daya')
    def done(s): s.flush(); return s.id
def setlang(l):
    global LANG; LANG=l
def page(name,first=False):
    if first: run('page.rename',name=name)
    else: run('page.add',name=name)
def shot(ids,path,scale=1):
    r=f.tool('screenshot',ids=ids if isinstance(ids,list) else [ids],maxSize=1600)
    open(path,'wb').write(base64.b64decode(next(c['data'] for c in r['content'] if c['type']=='image')))
