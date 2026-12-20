"""Shared pieces for the PC and tablet installers."""
import draw; from draw import *
T=lambda i,e: i if draw.LANG=='id' else e
def mark(F,x,y,z,state):
    """ok | bad | wait | run"""
    if state=='ok': F.oval(x,y,z,z,K); F.check(x+z*.29,y+z*.32,z*.42,W)
    elif state=='bad': F.oval(x,y,z,z,W,stroke=K,strokeWeight=2); F.text('!',x,y+z*.5-z*.47,z*.67,K,'Bold',w=z,align='center')
    elif state=='run': F.oval(x+2,y+2,z-4,z-4,None,stroke=LINE,strokeWeight=4); r=(z-4)/2; F.line(f'M0 0A{r} {r} 0 0 1 {r} {r}',x+2+r,y+2,K,4,'Berputar')
    else: F.oval(x+.75,y+.75,z-1.5,z-1.5,None,stroke=EDGE,strokeWeight=1.5)
def button(F,label,right,y,h=48,kind='primary',w=None,size=16):
    w=w or round(len(label)*size*.56+h); x=right-w
    F.rect(x,y,w,h,K if kind=='primary' else W if kind=='plain' else LINE,10,name='Tombol '+label,**({'stroke':EDGE,'strokeWeight':1.5} if kind=='plain' else {}))
    F.text(label,x,y+h/2-size*.7,size,{'primary':W,'plain':INK,'off':'#6A6A6A'}[kind],'SemiBold',w=w,align='center'); return x-12
def warn(F,x,y,w,title,body,h=84,size=16):
    F.rect(x,y,w,h,W,12,name='Peringatan',stroke=K,strokeWeight=2); F.oval(x+20,y+20,24,24,K); F.text('!',x+20,y+21,16,W,'Bold',w=24,align='center')
    F.text(title,x+60,y+16,size,INK,'Bold',w=w-84); F.text(body,x+60,y+16+size*1.55,size,INK,w=w-84)
def row(F,x,y,w,h,title,value,state,action=None,size=16):
    bad=state=='bad'; F.rect(x,y,w,h,W if bad else PANEL,10,name='Baris '+title,**({'stroke':K,'strokeWeight':2} if bad else {}))
    mark(F,x+16,y+h/2-12,24,state); F.text(title,x+56,y+h/2-size*.7,size,INK,'Bold' if bad else 'SemiBold')
    right=x+w-18
    if action: right=button(F,action,x+w-8,y+(h-(h-12))/2,h-12,'plain',size=15)-4
    F.text(value,x+w*.34,y+h/2-size*.7,size,INK,w=right-x-w*.34,align='right')
def checkbox(F,x,y,w,label,on=True,h=52,size=16):
    F.rect(x,y,w,h,PANEL,10,name='Baris centang'); F.rect(x+16,y+h/2-12,24,24,K if on else W,6,name='Kotak centang',**({} if on else {'stroke':EDGE,'strokeWeight':2}))
    if on: F.check(x+22.5,y+h/2-5,11,W)
    F.text(label,x+54,y+h/2-size*.7,size,INK,'SemiBold',w=w-70)
def bar(F,x,y,w,v,h=14,track=LINE,fill=K): F.rect(x,y,w,h,track,h/2,name='Jalur'); F.rect(x,y,max(h,w*v),h,fill,h/2,name='Kemajuan')
def phases(F,x,y,w,groups,pitch=38,size=16):
    """The signature list: what is safe to stop, and what is undone automatically if it fails."""
    for title,sub,items in groups:
        F.text(title,x,y,size+1,INK,'Bold'); F.text(sub,x,y+2,size-1,MUT,w=w,align='right'); F.rect(x,y+30,w,1.5,INK,name='Garis'); y+=40
        for t,s,v in items:
            mark(F,x,y+4,24,s); F.text(t,x+38,y+5,size,MUT if s=='wait' else INK,'Bold' if s=='run' else 'Regular')
            if v: F.text(v,x+w-280,y+5,size-1,MUT,w=280,align='right')
            y+=pitch
        y+=14
    return y
def steps(F,x,y,w,items,pitch=60,h=52,size=16):
    for k,t in enumerate(items):
        yy=y+k*pitch; F.rect(x,yy,w,h,PANEL,10,name=f'Langkah {k+1}'); F.oval(x+14,yy+h/2-14,28,28,K); F.text(str(k+1),x+14,yy+h/2-10.5,15,W,'Bold',w=28,align='center'); F.text(t,x+58,yy+h/2-size*.7,size,INK,w=w-74)
RISKS=lambda: T((('Semua data Android terhapus','Ruang tablet dibagi ulang, jadi Android mulai dari awal.'),
 ('Tablet bisa tidak menyala','Terjadi kalau proses terputus. Safe Install memperkecil risiko ini.'),
 ('Aplikasi bank bisa menolak berjalan','Root dan bootloader terbuka terdeteksi oleh sebagian aplikasi.'),
 ('Garansi bisa hilang','Bergantung pada aturan toko dan negara Anda.'),
 ('Jangan kunci bootloader dan jangan pasang pembaruan Android','Keduanya bisa membuat tablet atau Linux tidak menyala.')),
 (('All Android data is erased','The storage is split again, so Android starts from scratch.'),
 ('The tablet may stop starting','This can happen if the process is cut off. Safe Install lowers the risk.'),
 ('Banking apps may refuse to run','Some apps detect root and an unlocked bootloader.'),
 ('You may lose your warranty','It depends on the rules of your shop and country.'),
 ('Do not relock the bootloader or install Android updates','Either one can stop the tablet or Linux from starting.')))
