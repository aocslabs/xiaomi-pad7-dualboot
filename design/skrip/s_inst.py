from kit import *
from pages import goto
import json,os
WW,HH=1120,720; X=344; CW=720; COLS=5
def shell(name,i,step,allok=False):
    r=0 if draw.LANG=='id' else 1
    F=Frame(f'{i+1:02d} {name}'+T(' ID',' EN'),(i%COLS)*1240,(i//COLS)*860+r*2800,WW,HH,W,12)
    F.rect(0,0,WW,36,PANEL,name='Bilah judul'); F.logo(14,8,20); F.text(T('Pemasang Project Aocsyslabs','Project Aocsyslabs Installer'),38,9,13,INK)
    F.line('M0 0L10 0',996,18,INK,1.2,'Perkecil'); F.rect(1041,13,10,10,None,1,'Perbesar',stroke=INK,strokeWeight=1.2); F.line('M0 0L10 10M10 0L0 10',1088,13,INK,1.2,'Tutup')
    F.rect(0,36,288,HH-36,K,name='Bilah langkah'); F.lockup(32,68,64,W)
    for k,n in enumerate(T(['Siapkan','Periksa tablet','Cadangkan','Atur ruang','Pasang','Selesai'],['Prepare','Check tablet','Back up','Set storage','Install','Done'])):
        y=172+k*54; cur=k==step and not allok; dn=k<step or allok
        if cur: F.rect(20,y,248,46,DK,10,name='Langkah aktif')
        if dn: F.oval(32,y+9,28,28,W); F.check(40,y+18,12,K)
        else: F.oval(32,y+9,28,28,W if cur else None,**({} if cur else {'stroke':W,'strokeWeight':1.5})); F.text(str(k+1),32,y+13,15,K if cur else W,'Bold',w=28,align='center')
        F.text(n,74,y+12,16,W,'Bold' if cur else 'Regular')
    F.lang(32,592,224,44,15,('Indonesia','English')); F.github(32,664,20,W,size=14); return F
def head(F,t,sub,y=84): F.text(t,X,y,32,INK,'Bold',ls=-.3,w=CW); F.text(sub,X,y+52,17,MUT,w=CW,lh=26)
def btn(F,label,right,kind='primary',w=None,y=632): return button(F,label,right,y,kind=kind,w=w)
NEXT=lambda: T('Lanjut','Continue'); BACK=lambda: T('Kembali','Back'); R=X+CW
def space(i,name):
    F=shell(name,i,3); head(F,T('Bagi ruang penyimpanan','Split the storage'),T('Geser pembatas untuk menentukan ruang Android dan Linux.','Drag the divider to set how much space Android and Linux get.'))
    a=round(CW*58/106); F.text('Android',X,212,17,INK,'SemiBold'); F.text('58 GB',X,236,34,INK,'Bold'); F.text('Linux',R-200,212,17,INK,'SemiBold',w=200,align='right'); F.text('48 GB',R-200,236,34,INK,'Bold',w=200,align='right')
    F.rect(X,300,a,72,LINE,[14,0,0,14],name='Ruang Android'); F.rect(X+a,300,CW-a,72,K,[0,14,14,0],name='Ruang Linux'); F.droid(X+a/2,312,52,INK,LINE); F.chip(X+a+(CW-a)/2-24,312,48)
    F.rect(X+a-14,288,28,96,W,14,name='Pembatas',stroke=INK,strokeWeight=2); F.line('M0 0L0 28M7 0L7 28',X+a-3.5,322,INK,2,'Pegangan')
    for k,(t,on) in enumerate(zip(T(('Seimbang','Utamakan Android','Utamakan Linux'),('Balanced','More for Android','More for Linux')),(True,False,False))):
        x=X+k*244; F.rect(x,412,232,48,W if on else PANEL,10,name='Pilihan '+t,stroke=K if on else LINE,strokeWeight=2.5 if on else 1); F.text(t,x,425,16,INK,'Bold' if on else 'Regular',w=232,align='center')
    F.text(T('Pembagian ini tidak bisa diubah nanti tanpa menghapus data lagi.','You cannot change this split later without erasing your data again.'),X,484,16,MUT,w=CW)
    btn(F,BACK(),btn(F,T('Pasang','Install'),R,w=140),'plain',w=130); return F
def screens():
    n=iter(range(99)); out=[]; add=lambda F: out.append(F.done())
    F=shell('Siapkan',next(n),0); head(F,T('Pasang Linux di Xiaomi Pad 7','Install Linux on Xiaomi Pad 7'),T('Tidak perlu internet. Android tetap ada, dan menu pilihan muncul setiap dinyalakan.','No internet needed. Android stays, and a menu appears each time you turn it on.'))
    F.text(T('Tablet harus sudah','Your tablet must have'),X,196,18,INK,'Bold')
    for k,(a,b) in enumerate(T((('Bootloader terbuka','Status di pengaturan pengembang: tidak terkunci'),('Root dengan Magisk','Versi 31.1 atau lebih baru'),('USB debugging menyala','Ada di opsi pengembang'),('Baterai minimal 50%','Biarkan kabel tetap terpasang'),('Android versi cocok','HyperOS 3.0.304.0')),
      (('Unlocked bootloader','Shown as unlocked in developer settings'),('Root with Magisk','Version 31.1 or newer'),('USB debugging on','Found in developer options'),('At least 50% battery','Keep the cable connected'),('Matching Android version','HyperOS 3.0.304.0')))):
        y=230+k*46; F.text(a,X,y+11,16,INK,'SemiBold'); F.text(b,X+260,y+11,16,MUT); F.rect(X,y+45,CW,1,LINE,name='Garis')
    F.text(T('PC Anda perlu ruang kosong 30 GB dan kabel USB yang bisa mengirim data.','Your PC needs 30 GB of free space and a USB cable that carries data.'),X,476,16,INK,w=CW)
    warn(F,X,516,CW,T('Semua data Android akan terhapus.','All Android data will be erased.'),T('Installer bisa mencadangkan foto dan berkas Anda lebih dulu.','The installer can back up your photos and files first.'))
    btn(F,T('Cara root dan USB debugging','How to root and enable debugging'),btn(F,T('Mulai','Start'),R,w=140),'plain'); add(F)
    F=shell('Peringatan',next(n),0); head(F,T('Baca sebelum melanjutkan','Read this before you continue'),T('Pemasangan mengubah bagian dalam tablet. Ini yang bisa terjadi.','The installation changes the inside of your tablet. This is what can happen.'))
    for k,(a,b) in enumerate(RISKS()): y=186+k*66; mark(F,X,y+3,26,'bad'); F.text(a,X+42,y,17,INK,'Bold',w=CW-42); F.text(b,X+42,y+26,16,MUT,w=CW-42)
    checkbox(F,X,540,CW,T('Saya sudah membaca dan menerima risikonya','I have read and accept the risks'))
    btn(F,BACK(),btn(F,NEXT(),R,w=140),'plain',w=130); add(F)
    C=T(('Kabel USB','USB debugging','Akses root','Bootloader','Versi sistem','Slot A dan B','Baterai'),('USB cable','USB debugging','Root access','Bootloader','System version','Slots A and B','Battery'))
    def checks(F,bad):
        V=T(('Terhubung','Menyala','Diizinkan','Terbuka','HyperOS 3.0.304.0','Versinya sama','98%'),('Connected','On','Allowed','Unlocked','HyperOS 3.0.304.0','Same version','98%'))
        for k in range(7):
            b=bad.get(k); row(F,X,186+k*60,CW,52,C[k],b[0] if b else V[k],'bad' if b else 'ok',b[1] if b else None)
    F=shell('Periksa, ada masalah',next(n),1); head(F,T('2 hal perlu dibereskan','2 things need fixing'),T('Belum ada yang diubah di tablet. Halaman ini memeriksa ulang sendiri.','Nothing on the tablet has changed. This page checks again by itself.'))
    checks(F,{2:T(('Belum diizinkan','Cara mengizinkan'),('Not allowed yet','How to allow')),6:T(('32%, minimal 50%',None),('32%, needs 50%',None))}); btn(F,BACK(),btn(F,NEXT(),R,'off',w=140),'plain',w=130); add(F)
    F=shell('Panduan USB debugging',next(n),1); head(F,T('Nyalakan USB debugging','Turn on USB debugging'),T('Ikuti langkah ini di tablet. PC akan mengenali tablet secara otomatis.','Follow these steps on the tablet. The PC will detect it automatically.'))
    steps(F,X,186,CW,T(('Buka Pengaturan, lalu Tentang tablet.','Ketuk Versi OS 7 kali sampai muncul pesan mode pengembang.','Buka Pengaturan tambahan, lalu Opsi pengembang.','Nyalakan USB debugging.','Sambungkan kabel, lalu pilih Izinkan di tablet.'),('Open Settings, then About tablet.','Tap OS version 7 times until the developer message appears.','Open Additional settings, then Developer options.','Turn on USB debugging.','Connect the cable, then choose Allow on the tablet.')))
    mark(F,X,510,28,'run'); F.text(T('Menunggu tablet','Waiting for the tablet'),X+42,513,17,INK,'SemiBold'); btn(F,BACK(),R,'plain',w=130); add(F)
    F=shell('Panduan akses root',next(n),1); head(F,T('Izinkan akses root','Allow root access'),T('Installer memerlukannya untuk mencadangkan dan membagi penyimpanan.','The installer needs it to back up and split the storage.'))
    steps(F,X,186,CW,T(('Buka aplikasi Magisk di tablet.','Pilih tab Superuser, lalu Grant Superuser.','Pilih Shell, lalu izinkan.'),('Open the Magisk app on the tablet.','Choose the Superuser tab, then Grant Superuser.','Choose Shell, then allow it.')))
    F.rect(X,390,CW,112,PANEL,12,name='Kotak info'); F.text(T('Belum punya Magisk?','No Magisk yet?'),X+24,408,17,INK,'Bold'); F.text(T('Pilih berkas init_boot dari ROM resmi versi yang sama, lalu installer melakukan root untuk Anda. Bootloader harus sudah terbuka.','Choose the init_boot file from the official ROM of the same version, and the installer roots the tablet for you. The bootloader must be unlocked.'),X+24,436,16,MUT,w=CW-48,lh=24)
    btn(F,BACK(),btn(F,T('Root lewat installer','Root with the installer'),R),'plain',w=130); add(F)
    F=shell('Periksa, lolos',next(n),1); head(F,T('Tablet Anda siap','Your tablet is ready'),T('Semua pemeriksaan lolos. Biarkan kabel tetap terpasang.','All checks passed. Keep the cable connected.')); checks(F,{}); btn(F,BACK(),btn(F,NEXT(),R,w=140),'plain',w=130); add(F)
    F=shell('Safe Install, cadangkan',next(n),2); head(F,'Safe Install',T('Cadangan ini dipakai untuk mengembalikan tablet kalau pemasangan gagal.','This backup is used to put the tablet back if the installation fails.'))
    for k,(a,b,s,on) in enumerate(T((('Data sistem tablet','Wajib. Partisi, boot, dan kalibrasi','2,8 GB',True),('Foto, video, dan berkas','Dikembalikan ke folder yang sama','14,2 GB',True),('Daftar aplikasi','Dipasang ulang, tetapi Anda perlu masuk lagi','12 MB',True)),
      (('Tablet system data','Required. Partitions, boot and calibration','2.8 GB',True),('Photos, videos and files','Put back in the same folders','14.2 GB',True),('List of apps','Reinstalled, but you need to sign in again','12 MB',True)))):
        y=186+k*76; F.rect(X,y,CW,68,PANEL,10,name='Cadangan '+a); F.rect(X+18,y+22,24,24,K,6,name='Kotak centang'); F.check(X+24.5,y+29,11,W); F.text(a,X+58,y+12,17,INK,'Bold'); F.text(b,X+58,y+36,15,MUT); F.text(s,R-140,y+23,16,INK,'SemiBold',w=122,align='right')
    F.text(T('Simpan di','Save to'),X,428,16,INK,'SemiBold'); F.rect(X,454,CW-132,48,W,10,name='Lokasi',stroke=EDGE,strokeWeight=1.5); F.text('D:\\Aocsyslabs\\2026-12-21',X+18,467,16,INK); F.text(T('212 GB kosong','212 GB free'),X+CW-340,467,15,MUT,w=190,align='right'); button(F,T('Ganti','Change'),R,454,kind='plain',w=120)
    warn(F,X,522,CW,T('Tidak semua hal bisa dikembalikan.','Not everything can be restored.'),T('Login, chat, dan data di dalam aplikasi tidak ikut tercadangkan.','Sign-ins, chats and data inside apps are not part of the backup.'))
    btn(F,BACK(),btn(F,T('Cadangkan','Back up'),R,w=150),'plain',w=130); add(F)
    add(space(next(n),'Atur ruang'))
    F=space(next(n),'Konfirmasi hapus data'); F.rect(0,36,WW,HH-36,K,name='Tirai',opacity=.6); x,y=290,176; F.rect(x,y,540,384,W,16,name='Dialog')
    F.text(T('Hapus data Android dan mulai?','Erase Android data and start?'),x+32,y+28,26,INK,'Bold',ls=-.2); F.text(T('Cadangan sudah diperiksa dan lengkap. Setelah ini tablet mulai diubah dan tidak boleh dilepas sampai selesai.','Your backup is checked and complete. From here the tablet is changed and must stay connected until it is done.'),x+32,y+74,17,MUT,w=476,lh=26)
    checkbox(F,x+32,y+172,476,T('Cadangan saya sudah benar','My backup is correct')); checkbox(F,x+32,y+232,476,T('Saya mengerti data Android akan terhapus','I understand Android data will be erased'))
    btn(F,T('Batal','Cancel'),btn(F,T('Hapus dan pasang','Erase and install'),x+508,w=190,y=y+308),'plain',w=110,y=y+308); add(F)
    SAFE=T('Aman dibatalkan','Safe to stop'); CHG=T('Mengubah tablet','Changes the tablet'); S1=T('Belum ada yang berubah','Nothing has changed yet'); S2=T('Dikembalikan otomatis kalau gagal','Undone automatically if it fails')
    A=T(('Memeriksa berkas Linux','Mencadangkan tablet'),('Check the Linux files','Back up the tablet')); Bb=T(('Membagi ruang penyimpanan','Mengirim Linux ke tablet','Memasang menu boot','Memeriksa hasil'),('Split the storage','Send Linux to the tablet','Install the boot menu','Check the result'))
    F=shell('Memasang',next(n),4); head(F,T('Memasang Linux','Installing Linux'),T('Jangan cabut kabel dan jangan tekan tombol di tablet.','Do not unplug the cable or press any buttons on the tablet.'))
    F.text('62%',X,166,48,INK,'Bold',ls=-1); F.text(T('Sekitar 3 menit lagi','About 3 minutes left'),R-300,190,17,MUT,w=300,align='right'); bar(F,X,238,CW,.62)
    phases(F,X,276,CW,((SAFE,S1,[(A[0],'ok',''),(A[1],'ok','17 GB')]),(CHG,S2,[(Bb[0],'ok',''),(Bb[1],'run',T('3,3 dari 5,3 GB','3.3 of 5.3 GB')),(Bb[2],'wait',''),(Bb[3],'wait','')]))); btn(F,T('Lihat catatan','View log'),R,'plain',w=150); add(F)
    F=shell('Mengembalikan tablet',next(n),4); head(F,T('Mengembalikan tablet','Putting your tablet back'),T('Pemasangan gagal, jadi Safe Install memulihkan cadangan. Biarkan kabel terpasang.','The installation failed, so Safe Install is restoring your backup. Keep the cable connected.'))
    F.text('45%',X,186,48,INK,'Bold',ls=-1); F.text(T('Sekitar 6 menit lagi','About 6 minutes left'),R-300,210,17,MUT,w=300,align='right'); bar(F,X,258,CW,.45)
    for k,(t,s,v) in enumerate(zip(T(('Tata letak penyimpanan','Boot dan sistem Android','Foto, video, dan berkas','Daftar aplikasi','Memeriksa hasil'),('Storage layout','Android boot and system','Photos, videos and files','List of apps','Check the result')),('ok','ok','run','wait','wait'),('','',T('6,4 dari 14,2 GB','6.4 of 14.2 GB'),'',''))):
        y=300+k*42; mark(F,X,y+4,26,s); F.text(t,X+42,y+5,17,MUT if s=='wait' else INK,'Bold' if s=='run' else 'Regular'); F.text(v,R-280,y+6,15,MUT,w=280,align='right') if v else None
    F.rect(X,530,CW,64,PANEL,10,name='Alasan singkat'); F.text(T('Alasan','Reason'),X+20,551,16,INK,'Bold'); F.text(T('Kabel USB terputus saat mengirim Linux','The USB cable came loose while sending Linux'),X+110,551,16,INK); add(F)
    def failed(F,title,sub,reason,detail,code,todo):
        head(F,title,sub); F.rect(X,186,CW,122,W,12,name='Alasan gagal',stroke=K,strokeWeight=2); F.text(T('Kenapa gagal','Why it failed'),X+24,204,15,MUT,'SemiBold'); F.text(reason,X+24,228,20,INK,'Bold',w=CW-48); F.text(detail,X+24,262,16,INK,w=CW-48,lh=24); F.text(code,R-200,204,15,MUT,w=176,align='right')
        F.text(T('Yang bisa Anda lakukan','What you can do'),X,340,18,INK,'Bold'); steps(F,X,376,CW,todo)
    F=shell('Sudah dikembalikan',next(n),4); failed(F,T('Tablet sudah dikembalikan','Your tablet is back'),T('Android menyala lagi. Foto dan berkas Anda sudah dipulihkan.','Android is running again. Your photos and files are restored.'),T('Kabel USB terputus','The USB cable came loose'),T('Sambungan hilang selama 30 detik saat mengirim Linux, di 3,3 dari 5,3 GB.','The connection was lost for 30 seconds while sending Linux, at 3.3 of 5.3 GB.'),T('Kode K-01','Code K-01'),
      T(('Pakai kabel lain atau port USB di belakang PC.','Jangan gerakkan tablet selama pemasangan.','Masuk lagi ke akun dan aplikasi Anda di Android.'),('Use another cable or a USB port on the back of the PC.','Keep the tablet still during the installation.','Sign in to your accounts and apps on Android again.')))
    btn(F,T('Simpan laporan','Save report'),btn(F,T('Coba lagi','Try again'),R,w=140),'plain',w=170); add(F)
    F=shell('Gagal dikembalikan',next(n),4); failed(F,T('Tablet belum bisa dikembalikan','Your tablet is not back yet'),T('Cadangan Anda aman di PC. Jangan hapus foldernya.','Your backup is safe on the PC. Do not delete its folder.'),T('Tablet tidak merespons','The tablet is not responding'),T('Installer tidak menemukan tablet di mode FASTBOOT selama 2 menit.','The installer could not find the tablet in FASTBOOT mode for 2 minutes.'),T('Kode P-02','Code P-02'),
      T(('Cabut kabel, lalu tahan Volume Bawah dan Power selama 15 detik.','Lepas tombol saat tulisan FASTBOOT muncul.','Sambungkan kabel lagi, lalu pilih Lanjutkan pemulihan.'),('Unplug the cable, then hold Volume Down and Power for 15 seconds.','Let go when the word FASTBOOT appears.','Connect the cable again, then choose Resume recovery.')))
    btn(F,T('Minta bantuan di GitHub','Get help on GitHub'),btn(F,T('Lanjutkan pemulihan','Resume recovery'),R),'plain'); add(F)
    F=shell('Selesai',next(n),5,True); head(F,T('Linux sudah terpasang','Linux is installed'),T('Pilih Linux di menu tablet, lalu buat akun Anda.','Choose Linux in the tablet menu, then create your account.'))
    tx,ty,tw=X+150,196,420; th=tw*1068/1600; F.rect(tx-13,ty-13,tw+26,th+26,'#3A3A3A',22,name='Bingkai tablet'); F.rect(tx,ty,tw,th,K,11,name='Layar tablet')
    F.rect(tx+94,ty+78,110,104,W,9); F.logo(tx+149-40*LW/LH/2,ty+92,40); F.text('Linux',tx+94,ty+140,14,K,'Bold',w=110,align='center'); F.rect(tx+216,ty+78,110,104,DK,9); F.droid(tx+271,ty+92,46,W,DK); F.text('Android',tx+216,ty+140,14,W,'Bold',w=110,align='center'); F.rect(tx+94,ty+193,232,28,DK,7); F.chip(tx+18,ty+16,26)
    F.rect(X,512,CW,72,PANEL,10,name='Info cadangan'); F.text(T('Simpan cadangan Anda','Keep your backup'),X+20,524,16,INK,'Bold'); F.text(T('Folder di PC masih diperlukan kalau nanti Anda ingin menghapus Linux.','You still need the folder on your PC if you want to remove Linux later.'),X+20,548,16,MUT)
    btn(F,T('Buka folder cadangan','Open backup folder'),btn(F,T('Selesai','Done'),R,w=140),'plain'); add(F)
    return out
if __name__=='__main__':
    goto('Pemasang')
    if os.path.exists('inst.ids'): run('edit.delete',ids=json.load(open('inst.ids')))
    ids=[]; json.dump(ids,open('inst.ids','w'))
    for l in ('id','en'): draw.setlang(l); ids+=screens(); json.dump(ids,open('inst.ids','w'))
    for i,k in enumerate(ids,1): shot(k,f'out-inst{i:02d}.png')
    print(len(ids))
