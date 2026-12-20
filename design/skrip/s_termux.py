from kit import *
from pages import goto
from s_logo_blocks import blocks
import json,os
WW,HH=1280,854; MONO='Liberation Mono'; CW_,CH=12.0,26; G='#CFCFCF'; D='#9A9A9A'
class Tui:
    def __init__(s,name,i,step=None):
        s.F=Frame(f'{i+1:02d} {name}'+T(' ID',' EN'),(i%4)*1400,(i//4)*980+(0 if draw.LANG=='id' else 2200),WW,HH,K,24)
        if step is not None:
            s.put(0,0,'Project Aocsyslabs',W,True); s.put(21,0,T(f'Langkah {step[0]} dari 5: {step[1]}',f'Step {step[0]} of 5: {step[1]}'),G)
            s.lang(0); s.rule(1.5); s.rule(27.2); s.put(0,28.5,T('Ketuk tombolnya, atau pakai panah dan Enter','Tap a button, or use the arrow keys and Enter'),D); s.put(81,28.5,'github.com/aocslabs',W)
    def put(s,c,r,t,color=G,bold=False): s.F.text(t,40+c*CW_,40+r*CH,20,color,'Bold' if bold else 'Regular',font=MONO,lh=CH)
    def rule(s,r): s.F.rect(40,40+r*CH+CH/2,1200,1.5,'#6A6A6A',name='Garis')
    def btn(s,c,r,t,on=True):
        w=(len(t)+4)*CW_; s.F.rect(40+c*CW_,40+r*CH-11,w,48,W if on else K,4,name='Tombol '+t,**({} if on else {'stroke':D,'strokeWeight':1.5})); s.put(c+2,r,t,K if on else W,True); return c+len(t)+6
    def lang(s,r):
        for c,t,l in ((80,'Indonesia','id'),(92,'English','en')):
            on=draw.LANG==l; w=(len(t)+1)*CW_
            if on: s.F.rect(40+c*CW_-6,40+r*CH-3,w,32,W,4,name='Bahasa terpilih')
            s.put(c,r,t,K if on else D,on)
    def st(s,r,state,title,value=''):
        m={'ok':'[OK]','bad':'[!!]','run':'[..]','wait':'[  ]'}[state]
        if state=='bad': s.F.rect(34,40+r*CH-5,1212,36,DK,4,name='Baris masalah')
        s.put(0,r,m,W if state!='wait' else D,state in('ok','bad','run')); s.put(6,r,title,W if state in('bad','run') else (D if state=='wait' else G),state in('bad','run')); s.put(40,r,value,W if state=='bad' else G)
    def bar(s,r,v): s.F.rect(40,40+r*CH,1200,26,DK,3,name='Jalur'); s.F.rect(40,40+r*CH,1200*v,26,W,3,name='Kemajuan')
    def done(s): return s.F.done()
def screens():
    n=iter(range(99)); out=[]
    t=Tui('Mulai',next(n)); t.put(0,0,'~ $ ',G); t.put(4,0,'bash aocsyslabs.sh',W,True); blocks(t.F,40,118,12,26,TINT)
    t.put(44,4,'Project Aocsyslabs',W,True); t.put(44,5.3,T('Pasang Linux dari Termux, tanpa PC dan internet.','Install Linux from Termux, no PC or internet.')); t.put(44,8,T('Yang harus sudah ada','What you need'),W,True)
    for k,l in enumerate(T(('Root dengan Magisk (wajib)','Bootloader terbuka','Flashdisk 64 GB berisi berkas Linux','Baterai minimal 70%','USB debugging, untuk pulih lewat PC'),('Root with Magisk (required)','Unlocked bootloader','64 GB flash drive with the Linux files','At least 70% battery','USB debugging, to recover with a PC'))): t.put(44,9.5+k*1.3,'- '+l)
    t.put(44,17,T('PERINGATAN','WARNING'),W,True); t.put(44,18.3,T('Semua data Android akan terhapus.','All Android data will be erased.')); t.put(44,19.6,T('Foto dan berkas dicadangkan lebih dulu.','Photos and files are backed up first.'))
    c=t.btn(44,23,T('Mulai','Start')); t.btn(c,23,T('Keluar','Quit'),False); t.lang(0); t.put(0,28.5,T('Ketuk tombolnya, atau pakai panah dan Enter','Tap a button, or use the arrow keys and Enter'),D); t.put(81,28.5,'github.com/aocslabs',W); out.append(t.done())
    t=Tui('Peringatan',next(n),(1,T('Siapkan','Prepare'))); t.put(0,3.2,T('BACA SEBELUM MELANJUTKAN','READ THIS BEFORE YOU CONTINUE'),W,True)
    for k,(a,b) in enumerate(RISKS()): t.put(0,5.2+k*3,f'{k+1}. '+a,W,True); t.put(3,6.4+k*3,b)
    t.F.rect(40,40+21*CH-3,28,28,W,3,name='Kotak centang'); t.F.check(47,40+21*CH+5,14,K,3); t.put(4,21,T('Saya sudah membaca dan menerima risikonya','I have read and accept the risks'),W,True); c=t.btn(0,24.5,T('Lanjut','Continue')); t.btn(c,24.5,T('Kembali','Back'),False); out.append(t.done())
    t=Tui('Periksa',next(n),(2,T('Periksa','Check'))); t.put(0,3.2,T('2 hal perlu dibereskan','2 things need fixing'),W,True); t.put(0,4.5,T('Belum ada yang diubah di tablet.','Nothing on the tablet has changed.'))
    for k,(a,b,s) in enumerate(T((('Akses root','Belum diizinkan','bad'),('Bootloader','Terbuka','ok'),('Model','Xiaomi Pad 7 (uke)','ok'),('Versi sistem','HyperOS 3.0.304.0','ok'),('Slot A dan B','Versinya sama','ok'),('Flashdisk','Belum terpasang','bad'),('Berkas Linux','Menunggu flashdisk','wait'),('Baterai','92%','ok')),(('Root access','Not allowed yet','bad'),('Bootloader','Unlocked','ok'),('Model','Xiaomi Pad 7 (uke)','ok'),('System version','HyperOS 3.0.304.0','ok'),('Slots A and B','Same version','ok'),('Flash drive','Not connected','bad'),('Linux files','Waiting for the flash drive','wait'),('Battery','92%','ok')))): t.st(6.7+k*1.5,s,a,b)
    t.put(0,19.6,T('Cara mengizinkan root','How to allow root'),W,True); t.put(0,20.9,T('Buka Magisk, pilih Superuser, lalu Grant Superuser, lalu izinkan Termux.','Open Magisk, choose Superuser, then Grant Superuser, then allow Termux.'))
    c=t.btn(0,24.5,T('Periksa lagi','Check again')); c=t.btn(c,24.5,T('Buka Magisk','Open Magisk'),False); t.btn(c,24.5,T('Keluar','Quit'),False); out.append(t.done())
    t=Tui('Safe Install',next(n),(3,T('Cadangkan','Back up'))); t.put(0,3.2,'SAFE INSTALL',W,True); t.put(0,4.5,T('Cadangan ini mengembalikan tablet kalau pemasangan gagal.','This backup puts the tablet back if the installation fails.'))
    for k,(a,b,z) in enumerate(T((('Data sistem tablet','Wajib','2,8 GB'),('Foto, video, dan berkas','Kembali ke folder yang sama','14,2 GB'),('Daftar aplikasi','Perlu masuk lagi','12 MB')),(('Tablet system data','Required','2.8 GB'),('Photos, videos, files','Put back in the same folders','14.2 GB'),('List of apps','You sign in again','12 MB')))):
        y=7+k*1.7; t.F.rect(40,40+y*CH-1,26,26,W,3,name='Kotak centang'); t.F.check(46.5,40+y*CH+6.5,13,K,3); t.put(4,y,a,W,True); t.put(40,y,b); t.put(86,y,z,W)
    t.put(0,13.4,T('Simpan di: SanDisk 64 GB, terpakai 23 dari 59 GB','Save to: SanDisk 64 GB, 23 of 59 GB used')); t.bar(14.9,.39); t.put(0,17.6,T('PERINGATAN','WARNING'),W,True); t.put(0,18.9,T('Login, chat, dan data di dalam aplikasi tidak ikut tercadangkan.','Sign-ins, chats and data inside apps are not part of the backup.'))
    c=t.btn(0,24.5,T('Cadangkan','Back up')); t.btn(c,24.5,T('Kembali','Back'),False); out.append(t.done())
    t=Tui('Menyiapkan',next(n),(5,T('Pasang','Install'))); t.put(0,3.2,T('Menyiapkan pemasangan','Getting things ready'),W,True); t.put(97,3.2,'48%',W,True); t.bar(4.7,.48)
    t.put(0,7,T('AMAN DIBATALKAN','SAFE TO STOP'),W,True); t.put(40,7,T('Belum ada yang berubah','Nothing has changed yet'))
    for k,x in enumerate(T((('ok','Memeriksa berkas Linux',''),('run','Mencadangkan tablet','8,1 dari 17 GB'),('wait','Memeriksa cadangan','')),(('ok','Check the Linux files',''),('run','Back up the tablet','8.1 of 17 GB'),('wait','Check the backup','')))): t.st(8.6+k*1.5,*x)
    t.put(0,14.4,T('MENGUBAH TABLET','CHANGES THE TABLET'),W,True); t.put(40,14.4,T('Dikembalikan otomatis kalau gagal','Undone automatically if it fails'))
    for k,x in enumerate(T((('wait','Mulai ulang ke mode pemasangan'),('wait','Membagi ruang dan memasang'),('wait','Menu boot dan pemeriksaan')),(('wait','Restart into install mode'),('wait','Split storage and install'),('wait','Boot menu and final check')))): t.st(16+k*1.5,*x)
    t.put(0,21.6,T('Setelah mulai ulang, layarnya sama dengan versi APK.','After the restart, the screens are the same as in the APK version.'),D); t.btn(0,24.5,T('Batalkan','Cancel'),False); out.append(t.done())
    t=Tui('Gagal sebelum diubah',next(n),(5,T('Pasang','Install'))); t.put(0,3.2,T('Pemasangan berhenti. Tablet Anda tidak berubah.','The installation stopped. Your tablet has not changed.'),W,True)
    t.F.rect(40,40+5.2*CH,1200,150,K,4,name='Alasan gagal',stroke=W,strokeWeight=2); t.put(2,5.8,T('KENAPA GAGAL','WHY IT FAILED'),D); t.put(86,5.8,T('Kode D-01','Code D-01'),D); t.put(2,7.3,T('Berkas Linux rusak','The Linux files are damaged'),W,True); t.put(2,8.8,T('Bagian 2 dari 2 tidak cocok dengan daftar checksum.','Part 2 of 2 does not match the checksum list.'))
    t.put(0,12.6,T('YANG BISA ANDA LAKUKAN','WHAT YOU CAN DO'),W,True)
    for k,l in enumerate(T(('Salin ulang bagian itu dari GitHub ke flashdisk.','Pastikan flashdisk tidak penuh, lalu pilih Coba lagi.','Kalau terulang, kirim laporan ke GitHub.'),('Copy that part from GitHub to the flash drive again.','Make sure the flash drive is not full, then choose Try again.','If it happens again, send the report to GitHub.'))): t.put(0,14.2+k*1.5,f'{k+1}. {l}')
    t.put(0,20,T('Belum ada yang dicadangkan atau diubah.','Nothing has been backed up or changed yet.')); c=t.btn(0,24.5,T('Coba lagi','Try again')); c=t.btn(c,24.5,T('Simpan laporan','Save report'),False); t.btn(c,24.5,T('Keluar','Quit'),False); out.append(t.done())
    return out
if __name__=='__main__':
    goto('Installer Termux')
    if os.path.exists('tmx.ids'): run('edit.delete',ids=json.load(open('tmx.ids')))
    ids=[]
    for l in ('id','en'): draw.setlang(l); ids+=screens(); json.dump(ids,open('tmx.ids','w'))
    for i,k in enumerate(ids,1): shot(k,f'out-tmx{i:02d}.png')
    print(len(ids))
