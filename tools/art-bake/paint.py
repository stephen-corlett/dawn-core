"""Repaints a scanned surface with firm brushwork: every map is smoothed by the same strokes, so painted edges
and sculpted edges stay together. paint.py <src> <name> <out> r g b contrast [stroke] [size]"""
import sys, glob
import numpy as np
from PIL import Image
src,name,out=sys.argv[1:4]; rgb=np.array([float(v) for v in sys.argv[4:7]]); con=float(sys.argv[7])
stroke=int(sys.argv[8]) if len(sys.argv)>8 else 5; size=int(sys.argv[9]) if len(sys.argv)>9 else 1024
def load(k):
    f=glob.glob(f'{src}/{name}_{k}.*'); im=Image.open(f[0])
    a=np.asarray(im).astype(np.float32); a/= 65535 if a.max()>255 else 255
    if a.ndim==2: a=a[...,None]
    im=[Image.fromarray(a[...,i]).resize((1536,1536),Image.LANCZOS) for i in range(min(3,a.shape[2]))]
    return np.stack([np.asarray(i) for i in im],-1)
c,n,a,h=load('c'),load('n')[...,:3],load('a')[...,:3],load('h')[...,:1]
M=np.concatenate([c,n*2-1,a,h],-1)
def box(x,r):
    k=2*r+1
    for ax in (0,1):
        p=np.concatenate([np.take(x,range(-r-1,0),ax),x,np.take(x,range(0,r),ax)],ax).cumsum(ax,dtype=np.float64)
        x=((np.take(p,range(k,p.shape[ax]),ax)-np.take(p,range(0,p.shape[ax]-k),ax))/k).astype(np.float32)
    return x
def strokes(M,r):
    # Kuwahara with soft weights: each point takes the calmest of eight overlapping neighborhoods.
    g=np.concatenate([M[...,:3].mean(-1,keepdims=True)*1.0,M[...,9:10]*.8],-1)
    m,q,v=box(M,r//2+1),box(g,r//2+1),box(g*g,r//2+1)
    var=np.maximum((v-q*q).sum(-1),1e-7)
    num=0;den=0
    for k in range(8):
        d=(round(np.cos(k*np.pi/4)*r),round(np.sin(k*np.pi/4)*r))
        w=(1/np.roll(var,d,(0,1))**4)[...,None]; w=w/1e24
        num=num+np.roll(m,d,(0,1))*w; den=den+w
    return (num/den).astype(np.float32)
P=strokes(strokes(M,stroke),max(3,stroke-2))
P=P*.88+M*.12
P=P+(P-box(P,2))*.7
c,n,a,h=P[...,:3],P[...,3:6],P[...,6:9],P[...,9:10]
lin=np.clip(c,0,1)
# Even out big stains, because a large feature shows as a repeat, then set the color and contrast.
L=lin.mean(-1,keepdims=True); big=box(box(L,160),160); lin=lin*(L.mean()/np.maximum(big,.02))**.7
mean=lin.reshape(-1,3).mean(0); lum=lin.mean(-1,keepdims=True); hue=lin-lum*(mean/mean.mean())
v=(lum-lum.mean())/lum.std()
v=np.tanh(v*.8)/.8
hh=(h-h.mean())/h.std()
col=rgb*np.exp(con*(v*.75+np.clip(hh,-2,2)*.35))+hue*.9
n[...,:2]*=1.25; n/=np.linalg.norm(n,axis=-1,keepdims=True)
ao=np.clip(a[...,0]*np.clip(1+hh[...,0]*.12,.5,1.1),0,1); orm=np.stack([ao,np.clip(a[...,1],.35,1),np.zeros_like(ao)],-1)
def save(x,k): Image.fromarray((np.clip(x,0,1)*255+.5).astype(np.uint8)).resize((size,size),Image.LANCZOS).save(f'{out}_{k}.png')
save(col,'Color');save(n*.5+.5,'Normal');save(orm,'ORM');save(np.repeat((h-h.min())/(np.ptp(h)),3,-1),'Height')
