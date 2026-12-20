import draw; from draw import *
import json,os
T=lambda i,e: i if draw.LANG=='id' else e
def boot(name,x,y,sel=0,msg='',bar=None,mode='menu'):
    F=Frame(name+(' ID' if draw.LANG=='id' else ' EN'),x,y,1600,1068,K); F.lockup(72,60,84,W)
    F.lang(1256,74,272,56,20,('Indonesia','English')); F.github(1600-72-233,982,26,W,size=21)
    if mode!='menu':
        F.droid(800,360,168,W,K); F.text(T('Membuka Android','Opening Android'),400,560,48,W,'Bold',w=800,align='center')
        F.text(T('Tablet mulai ulang sekali. Ini biasanya selesai dalam satu menit.','The tablet restarts once. This usually takes less than a minute.'),400,634,24,W,w=800,align='center'); return F.done()
    F.text(T('Pilih sistem','Choose a system'),420,214,40,W,'Bold')
    for i,(n,sub) in enumerate((('Linux','Project Aocsyslabs'),('Android','HyperOS'))):
        tx=420+i*400; on=sel==i; bg,fg=(W,K) if on else (DK,W)
        F.rect(tx,296,360,348,bg,28,name='Ubin '+n)
        if i==0: (F.logo(tx+180-134*LW/LH/2,344,134) if on else F.chip(tx+180-68,344,136))
        else: F.droid(tx+180,350,150,fg,bg)
        F.text(n,tx,504,36,fg,'Bold',w=360,align='center'); F.text(sub,tx,558,21,fg,w=360,align='center')
    F.rect(420,668,760,88,DK,24,name='Ubin Matikan'); t=T('Matikan tablet','Turn off tablet'); F.power(708,694,34,W,4); F.text(t,742,694,25,W,'SemiBold')
    F.text(msg,300,800,26,W,'SemiBold',w=1000,align='center')
    if bar is not None: F.rect(680,852,240,6,DK,3,name='Hitung mundur'); F.rect(680,852,240*bar,6,W,3,name='Sisa waktu')
    xx=72
    for t,w in zip(T(('Volume untuk pindah','Power untuk membuka','Atau sentuh pilihannya'),('Volume to move','Power to open','Or tap a choice')),T((258,274,0),(212,192,0))): F.text(t,xx,980,21,W); xx+=w
    return F.done()
if os.path.exists('boot.ids'): run('edit.delete',ids=json.load(open('boot.ids')))
pages=json.loads(next(c['text'] for c in run('page.list')['content'] if c['type']=='text'))
def goto(name):
    ps=pages.get('pages') or pages.get('result',{}).get('pages') if isinstance(pages,dict) else pages
    run('page.select',id=next(p['id'] for p in ps if p['name']==name))
if __name__=='__main__':
    goto('Menu boot'); ids=[]
    for r,l in enumerate(('id','en')):
        draw.setlang(l); y=r*1260
        ids+=[boot('1 Menu, Linux terpilih',0,y,0,T('Masuk ke Linux dalam 10 detik','Opening Linux in 10 seconds'),1.0),
              boot('2 Menu, Android terpilih',1720,y,1,T('Tekan power untuk membuka Android','Press power to open Android')),
              boot('3 Membuka Android',3440,y,mode='go'),
              boot('4 Gagal pindah',5160,y,0,T('Android belum bisa dibuka. Linux tetap aman.\nPilih Android untuk mencoba lagi.','Android could not be opened. Linux is still safe.\nChoose Android to try again.'))]
        json.dump(ids,open('boot.ids','w'))
    for i,n in enumerate(ids,1): shot(n,f'out-boot{i}.png')
