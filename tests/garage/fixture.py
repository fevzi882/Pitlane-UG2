from struct import pack
import json,base64
m=b'PEUGOT'
g=pack('<4sII16s15B2x',b'N2GR',8,1,m,*([2]*14),127)+b''.join(pack('24s',{0:b'KIT01',1:b'KIT03',14:b'KIT03',15:b'KIT01',16:b'KIT01',17:b'KIT03',22:b'KITW01'}.get(i,f'Body{i}'.encode())) for i in range(28))+pack('<I24s24s24s',1,b'Logo',b'',b'Brand')
r=pack('<4sIII16s2B82x',b'N2RM',3,1,2,m,0,24)+b''.join(pack('<24s4B4I',name,1,2,17,size,210,40,250,40) for name,size in [(b'Wrong',32),(b'Sport',24)])
v=pack('<4sII24s24s12x',b'N2VC',1,1,b'Flames',b'Fire')
a=pack('<4sIII',b'N2TC',1,2,1)+b''.join(pack('<8x32s8x',i) for i in [b'Empty',b'Speaker'])+pack('<16s3B1729x',m,1,2,3)
def shop(key):
 h=0xffffffff
 for x in key:h=(33*h+x)&0xffffffff
 return h
names=pack('<4sIII',b'N2PN',1,2,13)+b''.join(pack('<II',k,v) for k,v in sorted([(shop(b'PEUGOT_KIT01_FRONT_BUMPER'),0),(shop(b'PEUGOT_KITW01_BODY'),7)]))+b'SNYPER\0VAPOR\0'
styles=pack('<4sII2B2x20s',b'N2RS',1,1,1,2,b'GRAVIS I')
disk=bytearray(36*2048)
def put(i,b):disk[i:i+len(b)]=b
def entry(name,i,length=2048,d=2):
 return pack('<BxI4xI11xB6xB',33+len(name),i,length,d,len(name))+name
put(16*2048,b'\x01CD001');put(16*2048+128,b'\0\x08');put(16*2048+156,entry(b'\x00',18));put(18*2048,entry(b'PSP_GAME',19));put(19*2048,entry(b'SYSDIR',20))
o=20*2048
for i,(name,data) in enumerate([(b'garage.n2gr',g),(b'rims.n2rm',r),(b'vinyls-PEUGOT.n2vc',v),(b'trunk.n2tc',a),(b'partnames.n2pn',names),(b'rimstyles.n2rs',styles)],21):
 e=entry(name+b';1',i,len(data),0);put(o,e);o+=len(e);put(i*2048,data)
open('fixture.iso','wb').write(disk)
