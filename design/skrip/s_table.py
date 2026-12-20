from kit import *
from pages import goto
import json,os
goto('Pilihan dan alasan gagal')
if os.path.exists('tab.ids'): run('edit.delete',ids=json.load(open('tab.ids')))
def table(F,x,y,cols,head,rows,h,size=17):
    xx=x
    for t,w in zip(head,cols): F.text(t,xx,y,size,INK,'Bold',w=w-20); xx+=w
    y+=36; F.rect(x,y,sum(cols),2,INK,name='Garis')
    for r in rows:
        xx=x
        for k,(t,w) in enumerate(zip(r,cols)): F.text(t,xx,y+h/2-12,size,INK if k<2 else MUT,'Bold' if k==0 else ('SemiBold' if k==1 else 'Regular'),w=w-24,lh=24); xx+=w
        y+=h; F.rect(x,y,sum(cols),1,LINE,name='Garis')
ids=[]
for r,l in enumerate(('id','en')):
    draw.setlang(l); sfx=T(' ID',' EN')
    F=Frame('Pilih installer'+sfx,0,r*1400,1600,900,W); F.logo(72,56,72); F.text(T('Pilih cara memasang','Choose how to install'),146,60,44,INK,'Bold',ls=-.5); F.text(T('Ketiganya memasang sistem yang sama dan memakai Safe Install.','All three install the same system and use Safe Install.'),72,148,20,MUT)
    rows=T((('Butuh PC','Ya, Windows','Tidak','Tidak'),('Internet','Tidak perlu','Tidak perlu','Tidak perlu'),('Root','Bisa dibantu installer','Harus sudah root','Harus sudah root'),('USB debugging','Wajib','Disarankan','Disarankan'),('Cadangan disimpan di','Folder di PC','Flashdisk 64 GB','Flashdisk 64 GB'),('Cara memakai','Klik dengan mouse atau touchpad','Sentuh layar tablet','Teks, tombolnya bisa diketuk'),('Pemulihan kalau gagal total','Paling kuat, lewat fastboot','Perlu pinjam PC','Perlu pinjam PC'),('Cocok untuk','Kebanyakan orang','Tablet sudah root, tanpa PC','Yang terbiasa dengan terminal')),
      (('Needs a PC','Yes, Windows','No','No'),('Internet','Not needed','Not needed','Not needed'),('Root','The installer can help','Must be rooted already','Must be rooted already'),('USB debugging','Required','Recommended','Recommended'),('Backup is stored on','A folder on the PC','64 GB flash drive','64 GB flash drive'),('How you use it','Click with a mouse or touchpad','Touch the tablet screen','Text, with buttons you can tap'),('Recovery if all else fails','Strongest, through fastboot','You need to borrow a PC','You need to borrow a PC'),('Best for','Most people','Rooted tablet, no PC','People used to a terminal')))
    F.rect(392,212,368,581,PANEL,14,name='Disarankan'); table(F,72,236,(344,380,380,380),('', 'PC','APK','Termux'),rows,65,19); F.text(T('Disarankan','Recommended'),470,237,16,MUT,'SemiBold'); F.github(72,842,24,INK,size=18); ids.append(F.done())
    F=Frame('Alasan gagal'+sfx,1720,r*1400,1600,1180,W); F.logo(72,56,72); F.text(T('Kalau pemasangan gagal','If the installation fails'),146,60,44,INK,'Bold',ls=-.5); F.text(T('Setiap kegagalan punya kode, alasan, dan langkah berikutnya. Laporan lengkapnya bisa disimpan.','Every failure has a code, a reason and a next step. You can save the full report.'),72,148,20,MUT)
    N=T('Tidak berubah','Unchanged'); B=T('Dikembalikan otomatis','Put back automatically')
    rows=T((('R-01','Akses root ditolak',N,'Izinkan di Magisk, tab Superuser'),('R-02','USB debugging mati (PC)',N,'Nyalakan di Opsi pengembang'),('B-01','Baterai terlalu rendah',N,'Isi daya, lalu lanjutkan'),('V-01','Versi Android tidak cocok',N,'Pasang versi yang didukung lebih dulu'),('D-01','Berkas Linux rusak atau kurang',N,'Salin ulang berkas dari GitHub'),('C-01','Cadangan tidak lengkap',N,'Kosongkan ruang di PC atau flashdisk'),
        ('P-01','Pembagian ruang tidak cocok saat dibaca ulang',B,'Coba lagi, kirim laporan kalau terulang'),('S-01','Penyimpanan menolak tulisan',B,'Coba lagi, kirim laporan kalau terulang'),('K-01','Kabel atau flashdisk terlepas',B,'Sambungkan lagi. Pemulihan berlanjut sendiri'),('L-01','Linux tidak menyala','Android dinyalakan kembali','Kirim laporan ke GitHub'),('P-02','Tablet tidak merespons','Perlu pemulihan lewat PC','Ikuti panduan FASTBOOT. Cadangan tetap aman')),
      (('R-01','Root access was denied',N,'Allow it in Magisk, Superuser tab'),('R-02','USB debugging is off (PC)',N,'Turn it on in Developer options'),('B-01','Battery is too low',N,'Charge the tablet, then continue'),('V-01','Android version does not match',N,'Install a supported version first'),('D-01','Linux files are damaged or missing',N,'Copy the files from GitHub again'),('C-01','Backup is incomplete',N,'Free up space on the PC or flash drive'),
        ('P-01','Storage split did not match when read back',B,'Try again, send the report if it repeats'),('S-01','Storage refused a write',B,'Try again, send the report if it repeats'),('K-01','Cable or flash drive came loose',B,'Reconnect it. Recovery continues by itself'),('L-01','Linux does not start','Android is started again','Send the report to GitHub'),('P-02','Tablet does not respond','Needs recovery with a PC','Follow the FASTBOOT guide. Your backup is safe')))
    table(F,72,212,(110,470,330,546),T(('Kode','Alasan','Keadaan tablet','Yang perlu Anda lakukan'),('Code','Reason','State of the tablet','What to do')),rows,72,18); F.github(72,1112,24,INK,size=18); ids.append(F.done())
json.dump(ids,open('tab.ids','w'))
for i,k in enumerate(ids,1): shot(k,f'out-tab{i}.png')
