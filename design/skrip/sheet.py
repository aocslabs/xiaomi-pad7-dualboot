import sys
from PIL import Image
out,cols,bg,*fs=sys.argv[1:]; cols=int(cols); ims=[Image.open(f).convert('RGB') for f in fs]; w,h=ims[0].size; g=24; rows=-(-len(ims)//cols)
s=Image.new('RGB',(cols*w+(cols+1)*g,rows*h+(rows+1)*g),bg)
for i,m in enumerate(ims): s.paste(m,(g+i%cols*(w+g),g+i//cols*(h+g)))
s.save(out); print(s.size)
