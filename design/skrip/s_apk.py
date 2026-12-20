from kit import *
from pages import goto
import json,os,math
WW,HH=1280,854; RX,RW=520,712; R=1232
STEPN=lambda: T(['Siapkan','Periksa','Cadangkan','Atur ruang','Pasang'],['Prepare','Check','Back up','Storage','Install'])
def place(i): return (i%4)*1400,(i//4)*980+(0 if draw.LANG=='id' else 3200)
def app(name,i,step,title,sub):
    F=Frame(f'{i+1:02d} {name}'+T(' ID',' EN'),*place(i),WW,HH,W,24)
    F.rect(0,0,WW,84,K,name='Bilah atas'); F.lockup(40,14,56,W); F.lang(968,20,264,44,16,('Indonesia','English'))
    F.text(T(f'Langkah {step+1} dari 5: ',f'Step {step+1} of 5: ')+STEPN()[step],40,124,16,MUT,'SemiBold',w=420)
    for k in range(5): F.rect(40+k*84,154,76,6,K if k<=step else LINE,3,name='Langkah')
    F.text(title,40,186,34,INK,'Bold',ls=-.3,w=430,lh=42); n=math.ceil(len(title)*16.4/430); F.text(sub,40,200+42*n,18,MUT,w=420,lh=28)
    F.github(40,780,22,INK,size=16); return F
def env(name,i):
    """Runs from slot B after the restart, outside Android: black like the boot menu, one white card."""
    F=Frame(f'{i+1:02d} {name}'+T(' ID',' EN'),*place(i),WW,HH,K,24); F.lockup(40,32,60,W); F.github(1232-196,50,22,W,size=17); F.rect(200,132,880,640,W,24,name='Kartu'); return F
def btn(F,l,right=R,kind='primary',w=None,y=762): return button(F,l,right,y,60,kind,w,18)
BACK=lambda: T('Kembali','Back'); NEXT=lambda: T('Lanjut','Continue')
def screens():
    n=iter(range(99)); out=[]; add=lambda F: out.append(F.done())
    F=app('Siapkan',next(n),0,T('Pasang Linux tanpa PC','Install Linux without a PC'),T('Semua dikerjakan di tablet ini, tanpa internet. Android tetap ada, dan menu pilihan muncul setiap dinyalakan.','Everything happens on this tablet, without internet. Android stays, and a menu appears each time you turn it on.'))
    for k,(a,b) in enumerate(T((('Root dengan Magisk','Wajib. Tanpa root, aplikasi ini tidak bisa bekerja'),('Bootloader terbuka','Sudah pasti kalau tablet Anda sudah root'),('Flashdisk USB-C 64 GB','Tempat cadangan dan berkas Linux'),('Berkas Linux','Salin dari GitHub ke flashdisk lebih dulu'),('Baterai minimal 70%','Lebih tinggi karena port USB dipakai flashdisk'),('USB debugging','Tidak wajib, tetapi membantu kalau perlu pulih lewat PC')),
      (('Root with Magisk','Required. This app cannot work without root'),('Unlocked bootloader','Already done if your tablet is rooted'),('64 GB USB-C flash drive','Holds your backup and the Linux files'),('Linux files','Copy them from GitHub to the flash drive first'),('At least 70% battery','Higher because the flash drive uses the USB port'),('USB debugging','Optional, but useful if you ever recover with a PC')))):
        y=118+k*80; F.rect(RX,y,RW,72,PANEL,12,name='Syarat '+a); F.text(a,RX+22,y+12,18,INK,'Bold'); F.text(b,RX+22,y+38,16,MUT,w=RW-44)
    warn(F,RX,606,RW,T('Semua data Android akan terhapus.','All Android data will be erased.'),T('Aplikasi ini mencadangkan foto dan berkas Anda ke flashdisk lebih dulu.','This app backs up your photos and files to the flash drive first.'))
    btn(F,T('Mulai','Start'),w=170); add(F)
    F=app('Peringatan',next(n),0,T('Baca sebelum melanjutkan','Read this before you continue'),T('Pemasangan mengubah bagian dalam tablet. Siapkan juga PC yang bisa dipinjam kalau perlu pulih.','The installation changes the inside of your tablet. Have a PC you can borrow, just in case.'))
    for k,(a,b) in enumerate(RISKS()): y=122+k*98; mark(F,RX,y+3,30,'bad'); F.text(a,RX+48,y,19,INK,'Bold',w=RW-48); F.text(b,RX+48,y+30,17,MUT,w=RW-48,lh=25)
    checkbox(F,RX,632,RW,T('Saya sudah membaca dan menerima risikonya','I have read and accept the risks'),h=64,size=18); btn(F,BACK(),btn(F,NEXT(),w=170),'plain',w=160); add(F)
    F=app('Izin root',next(n),1,T('Izinkan akses root','Allow root access'),T('Aplikasi ini belum punya izin. Setelah diizinkan, kembali ke sini dan halaman berlanjut sendiri.','This app does not have permission yet. Allow it, come back here, and the page continues by itself.'))
    steps(F,RX,122,RW,T(('Buka Magisk.','Pilih tab Superuser, lalu Grant Superuser.','Pilih Project Aocsyslabs, lalu izinkan.'),('Open Magisk.','Choose the Superuser tab, then Grant Superuser.','Choose Project Aocsyslabs, then allow it.')),pitch=80,h=72,size=18)
    F.rect(RX,386,RW,146,PANEL,12,name='Kotak info'); F.text(T('Tablet belum root?','Tablet not rooted?'),RX+24,406,19,INK,'Bold'); F.text(T('Root pertama kali tidak bisa dilakukan dari aplikasi ini, karena Android mengunci bagian boot. Pakai installer versi PC.','This app cannot root a tablet for the first time, because Android locks the boot area. Use the PC installer.'),RX+24,438,17,MUT,w=RW-48,lh=26)
    mark(F,RX,566,32,'run'); F.text(T('Menunggu izin dari Magisk','Waiting for Magisk'),RX+48,570,18,INK,'SemiBold'); btn(F,T('Unduh versi PC','Get the PC version'),btn(F,T('Buka Magisk','Open Magisk')),'plain'); add(F)
    F=app('Periksa',next(n),1,T('1 hal perlu dibereskan','1 thing needs fixing'),T('Belum ada yang diubah di tablet. Halaman ini memeriksa ulang sendiri.','Nothing on the tablet has changed. This page checks again by itself.'))
    for k,(a,b,s) in enumerate(T((('Akses root','Diizinkan','ok'),('Bootloader','Terbuka','ok'),('Model','Xiaomi Pad 7 (uke)','ok'),('Versi sistem','HyperOS 3.0.304.0','ok'),('Slot A dan B','Versinya sama','ok'),('Flashdisk','Belum terpasang','bad'),('Berkas Linux','Menunggu flashdisk','wait'),('Baterai','92%','ok')),
      (('Root access','Allowed','ok'),('Bootloader','Unlocked','ok'),('Model','Xiaomi Pad 7 (uke)','ok'),('System version','HyperOS 3.0.304.0','ok'),('Slots A and B','Same version','ok'),('Flash drive','Not connected','bad'),('Linux files','Waiting for the flash drive','wait'),('Battery','92%','ok')))): row(F,RX,118+k*76,RW,68,a,b,s,size=18)
    btn(F,BACK(),btn(F,NEXT(),kind='off',w=170),'plain',w=160); add(F)
    F=app('Safe Install',next(n),2,'Safe Install',T('Cadangan disimpan di flashdisk dan dipakai untuk mengembalikan tablet kalau pemasangan gagal.','Your backup goes to the flash drive and is used to put the tablet back if the installation fails.'))
    for k,(a,b,s) in enumerate(T((('Data sistem tablet','Wajib. Partisi, boot, dan kalibrasi','2,8 GB'),('Foto, video, dan berkas','Dikembalikan ke folder yang sama','14,2 GB'),('Daftar aplikasi','Dipasang ulang, tetapi Anda perlu masuk lagi','12 MB')),(('Tablet system data','Required. Partitions, boot and calibration','2.8 GB'),('Photos, videos and files','Put back in the same folders','14.2 GB'),('List of apps','Reinstalled, but you need to sign in again','12 MB')))):
        y=118+k*92; F.rect(RX,y,RW,84,PANEL,12,name='Cadangan '+a); F.rect(RX+22,y+28,28,28,K,7,name='Kotak centang'); F.check(RX+29.5,y+36,13,W); F.text(a,RX+70,y+16,19,INK,'Bold'); F.text(b,RX+70,y+45,16,MUT); F.text(s,R-160,y+29,18,INK,'SemiBold',w=138,align='right')
    F.text(T('Flashdisk: SanDisk 64 GB','Flash drive: SanDisk 64 GB'),RX,414,18,INK,'SemiBold'); F.text(T('Terpakai 23 dari 59 GB','23 of 59 GB used'),R-300,415,16,MUT,w=300,align='right'); bar(F,RX,450,RW,.39,16)
    F.text(T('Isi flashdisk yang sudah ada tidak dihapus.','Files already on the flash drive are kept.'),RX,482,16,MUT,w=RW)
    warn(F,RX,536,RW,T('Tidak semua hal bisa dikembalikan.','Not everything can be restored.'),T('Login, chat, dan data di dalam aplikasi tidak ikut tercadangkan.','Sign-ins, chats and data inside apps are not part of the backup.')); btn(F,BACK(),btn(F,T('Cadangkan','Back up'),w=180),'plain',w=160); add(F)
    F=app('Atur ruang',next(n),3,T('Bagi ruang penyimpanan','Split the storage'),T('Geser pembatas dengan jari. Pembagian ini tidak bisa diubah nanti tanpa menghapus data lagi.','Drag the divider with your finger. You cannot change this later without erasing your data again.'))
    a=round(RW*58/106); F.text('Android',RX,150,19,INK,'SemiBold'); F.text('58 GB',RX,178,42,INK,'Bold'); F.text('Linux',R-240,150,19,INK,'SemiBold',w=240,align='right'); F.text('48 GB',R-240,178,42,INK,'Bold',w=240,align='right')
    F.rect(RX,262,a,120,LINE,[18,0,0,18],name='Ruang Android'); F.rect(RX+a,262,RW-a,120,K,[0,18,18,0],name='Ruang Linux'); F.droid(RX+a/2,288,76,INK,LINE); F.chip(RX+a+(RW-a)/2-34,288,68)
    F.rect(RX+a-20,246,40,152,W,20,name='Pembatas',stroke=INK,strokeWeight=2.5); F.line('M0 0L0 44M10 0L10 44',RX+a-5,300,INK,2.5,'Pegangan')
    for k,(t,on) in enumerate(zip(T(('Seimbang','Utamakan Android','Utamakan Linux'),('Balanced','More for Android','More for Linux')),(True,False,False))):
        x=RX+k*242; F.rect(x,444,228,64,W if on else PANEL,12,name='Pilihan '+t,stroke=K if on else LINE,strokeWeight=2.5 if on else 1); F.text(t,x,463,18,INK,'Bold' if on else 'Regular',w=228,align='center')
    btn(F,BACK(),btn(F,NEXT(),w=170),'plain',w=160); add(F)
    S1=T('Belum ada yang berubah','Nothing has changed yet'); S2=T('Dikembalikan otomatis kalau gagal','Undone automatically if it fails'); SAFE=T('Aman dibatalkan','Safe to stop'); CHG=T('Mengubah tablet','Changes the tablet')
    F=app('Menyiapkan berkas',next(n),4,T('Menyiapkan pemasangan','Getting things ready'),T('Anda masih bisa memakai tablet atau membatalkan. Jangan lepas flashdisk.','You can still use the tablet or cancel. Keep the flash drive connected.'))
    F.text('48%',RX,112,56,INK,'Bold',ls=-1); F.text(T('Sekitar 9 menit lagi','About 9 minutes left'),R-300,142,18,MUT,w=300,align='right'); bar(F,RX,200,RW,.48,16)
    phases(F,RX,252,RW,((SAFE,S1,[(T('Memeriksa berkas Linux','Check the Linux files'),'ok',''),(T('Mencadangkan tablet ke flashdisk','Back up the tablet to the flash drive'),'run',T('8,1 dari 17 GB','8.1 of 17 GB')),(T('Memeriksa cadangan','Check the backup'),'wait','')]),
      (CHG,S2,[(T('Mulai ulang ke mode pemasangan','Restart into install mode'),'wait',''),(T('Membagi ruang dan memasang Linux','Split the storage and install Linux'),'wait',''),(T('Memasang menu boot dan memeriksa hasil','Install the boot menu and check the result'),'wait','')])),pitch=48,size=18); btn(F,T('Batalkan','Cancel'),kind='plain',w=170); add(F)
    F=app('Konfirmasi mulai ulang',next(n),4,T('Semua sudah siap','Everything is ready'),T('Cadangan dan berkas sudah diperiksa.','Your backup and files have been checked.')); F.rect(0,84,WW,HH-84,K,name='Tirai',opacity=.6); x,y=320,170; F.rect(x,y,640,470,W,20,name='Dialog')
    F.text(T('Hapus data Android dan mulai?','Erase Android data and start?'),x+40,y+36,30,INK,'Bold',ls=-.2,w=560); F.text(T('Tablet mulai ulang dan memasang Linux di luar Android, sekitar 10 menit. Setelah ini pemasangan tidak bisa dibatalkan.','The tablet restarts and installs Linux outside Android, in about 10 minutes. You cannot cancel after this point.'),x+40,y+92,18,MUT,w=560,lh=28)
    checkbox(F,x+40,y+202,560,T('Flashdisk tetap terpasang sampai selesai','The flash drive stays connected until the end'),h=64,size=18); checkbox(F,x+40,y+278,560,T('Saya mengerti data Android akan terhapus','I understand Android data will be erased'),h=64,size=18)
    button(F,T('Batal','Cancel'),button(F,T('Hapus dan pasang','Erase and install'),x+600,y+374,60,'primary',220,18),y+374,60,'plain',130,18); add(F)
    def big(F,title,sub,pct,left): F.text(title,248,168,34,INK,'Bold',ls=-.3,w=780); F.text(sub,248,220,18,MUT,w=784); F.text(pct,248,266,56,INK,'Bold',ls=-1); F.text(left,732,296,18,MUT,w=300,align='right'); bar(F,248,354,784,int(pct[:-1])/100,16)
    F=env('Memasang',next(n)); big(F,T('Memasang Linux','Installing Linux'),T('Jangan lepas flashdisk dan jangan tekan tombol tablet.','Keep the flash drive connected and do not press any buttons.'),'62%',T('Sekitar 4 menit lagi','About 4 minutes left'))
    def lst(F,items,y=404,p=56):
        for k,(t,s,v) in enumerate(items): mark(F,248,y+k*p,32,s); F.text(t,298,y+3+k*p,19,MUT if s=='wait' else INK,'Bold' if s=='run' else 'Regular'); F.text(v,752,y+4+k*p,17,MUT,w=280,align='right') if v else None
    lst(F,T((('Membagi ruang penyimpanan','ok',''),('Menyalin Linux ke tablet','run','3,3 dari 5,3 GB'),('Memasang menu boot','wait',''),('Memeriksa hasil','wait','')),(('Split the storage','ok',''),('Copy Linux to the tablet','run','3.3 of 5.3 GB'),('Install the boot menu','wait',''),('Check the result','wait',''))))
    F.text(T('Kalau ada yang gagal, tablet dikembalikan otomatis dari cadangan.','If anything fails, the tablet is put back automatically from your backup.'),248,706,17,MUT,w=784); add(F)
    F=env('Mengembalikan',next(n)); big(F,T('Mengembalikan tablet','Putting your tablet back'),T('Pemasangan gagal. Safe Install memulihkan cadangan dari flashdisk.','The installation failed. Safe Install is restoring your backup from the flash drive.'),'45%',T('Sekitar 6 menit lagi','About 6 minutes left'))
    lst(F,T((('Tata letak penyimpanan','ok',''),('Boot dan sistem Android','ok',''),('Foto, video, dan berkas','run','6,4 dari 14,2 GB'),('Memeriksa hasil','wait','')),(('Storage layout','ok',''),('Android boot and system','ok',''),('Photos, videos and files','run','6.4 of 14.2 GB'),('Check the result','wait',''))))
    F.rect(248,648,784,72,PANEL,12,name='Alasan singkat'); F.text(T('Alasan','Reason'),270,672,18,INK,'Bold'); F.text(T('Penyimpanan tablet melaporkan kesalahan tulis','The tablet storage reported a write error'),360,672,18,INK); add(F)
    F=env('Sudah dikembalikan',next(n)); F.text(T('Tablet sudah dikembalikan','Your tablet is back'),248,168,34,INK,'Bold',ls=-.3); F.text(T('Android siap dipakai lagi. Foto dan berkas Anda sudah dipulihkan.','Android is ready to use again. Your photos and files are restored.'),248,220,18,MUT,w=784)
    F.rect(248,268,784,140,W,14,name='Alasan gagal',stroke=K,strokeWeight=2); F.text(T('Kenapa gagal','Why it failed'),272,286,16,MUT,'SemiBold'); F.text(T('Kode S-01','Code S-01'),832,286,16,MUT,w=176,align='right'); F.text(T('Penyimpanan menolak tulisan','The storage refused a write'),272,314,23,INK,'Bold'); F.text(T('Isi yang dibaca ulang tidak sama dengan yang ditulis, di 3,3 dari 5,3 GB.','The data read back did not match what was written, at 3.3 of 5.3 GB.'),272,356,17,INK,w=736)
    F.text(T('Yang bisa Anda lakukan','What you can do'),248,436,20,INK,'Bold'); steps(F,248,474,784,T(('Coba sekali lagi. Kesalahan seperti ini kadang hanya sesaat.','Kalau terulang, kirim laporan di flashdisk ke GitHub.'),('Try once more. Errors like this are sometimes temporary.','If it happens again, send the report on the flash drive to GitHub.')),pitch=72,h=64,size=18)
    button(F,T('Coba lagi','Try again'),button(F,T('Buka Android','Open Android'),1032,680,60,'primary',200,18),680,60,'plain',160,18); add(F)
    F=env('Selesai',next(n)); F.logo(640-130*LW/LH/2,184,130); F.text(T('Linux sudah terpasang','Linux is installed'),248,344,38,INK,'Bold',ls=-.3,w=784,align='center'); F.text(T('Pilih Linux di menu, lalu buat akun Anda. Flashdisk boleh dilepas.','Choose Linux in the menu, then create your account. You can remove the flash drive.'),248,402,19,MUT,w=784,align='center')
    F.rect(312,462,656,92,PANEL,12,name='Info cadangan'); F.text(T('Simpan flashdisk Anda','Keep your flash drive'),336,478,18,INK,'Bold'); F.text(T('Cadangannya diperlukan kalau nanti Anda ingin menghapus Linux.','You need its backup if you want to remove Linux later.'),336,508,17,MUT); button(F,T('Buka menu boot','Open the boot menu'),640+130,620,64,'primary',260,19); add(F)
    return out
goto('Installer APK')
if os.path.exists('apk.ids'): run('edit.delete',ids=json.load(open('apk.ids')))
ids=[]
for l in ('id','en'): draw.setlang(l); ids+=screens(); json.dump(ids,open('apk.ids','w'))
for i,k in enumerate(ids,1): shot(k,f'out-apk{i:02d}.png')
print(len(ids))
