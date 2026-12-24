package tr.pitlane.ugeditor;
import java.util.Arrays;
import java.nio.*;
import java.security.*;
import java.io.*;
import java.util.zip.*;
import javax.crypto.Cipher;
import javax.crypto.spec.*;

final class Save {
 final byte[] raw,plain,sfo; final boolean encrypted;
 int params=-1,file=-1;String folder="";
 static int u(byte b){return b&255;}
 static byte[] aes(int index,boolean encrypt,byte[] buf)throws Exception{
 String hex=index==5?"0225d7ba63ecb94a9d237601b3f6ac17":index==256?"a9c52e6218e19a9e9b7c1a21c703050f":index==3?"9802c4e6ec9e9e2ffc634ce42fbb4668":index==4?"99244cd258f51bcbb0619ca73830075f":"affe8eb13dd17ed80a61241c959256b6";
 byte[] key=new byte[16];for(int i=0;i<16;i++)key[i]=(byte)Integer.parseInt(hex.substring(i*2,i*2+2),16);
 Cipher c=Cipher.getInstance("AES/CBC/NoPadding");c.init(encrypt?1:2,new SecretKeySpec(key,"AES"),new IvParameterSpec(new byte[16]));return c.doFinal(buf);
 }
 static byte[] mac(byte[] src)throws Exception{return cmac(src,3);}
 static byte[] cmac(byte[] src,int index)throws Exception{
 byte[] a=Arrays.copyOf(src,(src.length+15)&~15),l=aes(index,true,new byte[16]);
 int carry=l[0]<0?135:0;
 for(int i=15;i>=0;i--){a[a.length-16+i]^=(byte)((l[i]<<1)^carry);carry=u(l[i])>>7;}
 byte[] out=aes(index,true,a);return Arrays.copyOfRange(out,out.length-16,out.length);
 }
 static byte[] transform(byte[] src,byte[] seed)throws Exception{
 byte[] counter=new byte[(src.length+15)&~15],dest=src.clone();
 for(int i=0;i<counter.length;i+=16){System.arraycopy(seed,0,counter,i,12);int k=i/16+1;for(int j=0;j<4;j++)counter[i+12+j]=(byte)(k>>>(8*j));}
 byte[] mask=aes(83,false,counter);for(int i=0;i<dest.length;i++)dest[i]^=mask[i];return dest;
 }
 static byte[] decrypt(byte[] raw)throws Exception{return transform(Arrays.copyOfRange(raw,16,raw.length),aes(4,false,Arrays.copyOf(raw,16)));}
 static byte[] encrypt(byte[] src)throws Exception{
 byte[] seed=new byte[16];new SecureRandom().nextBytes(seed);Arrays.fill(seed,12,16,(byte)0);
 byte[] out=Arrays.copyOf(aes(4,true,seed),16+src.length);System.arraycopy(transform(src,seed),0,out,16,src.length);return out;
 }
 static String str(byte[] a,int start,int limit)throws Exception{
 if(start<0||start>=limit||limit>a.length)throw new IOException();int i=start;while(i<limit&&a[i]!=0)i++;
 return new String(a,start,i-start,"US-ASCII");
 }
 static boolean known(byte[] d)throws Exception{return d.length>=4&&str(d,0,4).matches("N2(SV|MC|PF)");}
 static void require(boolean ok,String message)throws IOException{if(!ok)throw new IOException(message);}
 Save(byte[] d,byte[] meta)throws Exception{
 raw=d;sfo=meta;encrypted=!known(d);
 require(d.length>=20&&d.length<=32768,"DATA.BIN boyutu geçersiz.");
 if(encrypted)require(meta!=null,"Aynı klasördeki PARAM.SFO gerekli.");
 if(meta!=null){
 ByteBuffer z=ByteBuffer.wrap(meta).order(ByteOrder.LITTLE_ENDIAN);
 require(meta.length>=20&&z.getInt()==0x46535000,"PARAM.SFO başlığı geçersiz.");
 int key=z.getInt(8),data=z.getInt(12),count=z.getInt(16);
 require(count>0&&count<=128&&key>=20+16*count&&data>key&&data<meta.length,"SFO dizini geçersiz.");
 for(int i=0;i<count;i++){
 int r=20+i*16;String name=str(meta,key+(z.getShort(r)&65535),data);
 int len=z.getInt(r+4),off=data+z.getInt(r+12);
 require(off>=data&&len>=0&&len<=meta.length-off,"SFO alanı geçersiz.");
 if(name.equals("SAVEDATA_PARAMS")&&len>=128)params=off;
 if(name.equals("SAVEDATA_DIRECTORY"))folder=str(meta,off,off+len);
 if(name.equals("SAVEDATA_FILE_LIST"))for(int j=off;j+32<=off+len;j+=32)if(str(meta,j,j+13).equals("DATA.BIN"))file=j+13;
 }
 require(folder.matches("NFSU2VIEW(CAREER|PROFILE|MYCARS)[0-7]?"),"OpenUG2 kayıt klasörü bulunamadı.");
 require(params>=0&&meta[params]==(encrypted?1:0),"Şifreleme modu farklı veya dosyalar eşleşmiyor.");
 if(encrypted)require(file>=0&&MessageDigest.isEqual(mac(d),Arrays.copyOfRange(meta,file,file+16)),"DATA.BIN ile PARAM.SFO eşleşmiyor. Aynı yedekten seçin.");
 }
 plain=encrypted?decrypt(d):d.clone();
 require(known(plain),"OpenUG2 Mode 1 kaydı tanınmadı.");
 if(meta!=null)require(folder.contains(plain[2]=='S'?"CAREER":plain[2]=='M'?"MYCARS":"PROFILE"),"Profil ve kayıt türü farklı.");
 }
 boolean validResize(byte[] a){
  if(plain.length<24||a.length<24||a.length>3384||!magicMC(plain)||!magicMC(a))return false;
  ByteBuffer old=ByteBuffer.wrap(plain).order(ByteOrder.LITTLE_ENDIAN);
  ByteBuffer now=ByteBuffer.wrap(a).order(ByteOrder.LITTLE_ENDIAN);
  int count=now.getInt(8),before=old.getInt(8);
  if(before<0||before>20||count<1||count>20||plain.length!=24+168*before||a.length!=24+168*count)return false;
  for(ByteBuffer z:new ByteBuffer[]{old,now})if(z.getInt(4)!=1||z.getInt(12)!=118||z.getInt(16)!=34)return false;
  int h=0x811c9dc5;for(int i=24;i<a.length;i++)h=(h^(a[i]&255))*16777619;
  if(h!=now.getInt(20))return false;
  java.util.Set<String> used=new java.util.HashSet<>();
  int cursor=0; boolean appending=false;
  for(int j=0;j<count;j++){
   int p=24+j*168;
   // Surviving MYCARS records retain their order. New vehicles follow them.
   boolean retained=false;
   while(!appending&&cursor<before){
    int q=24+168*cursor++;
    boolean same=true;
    for(int k=0;k<16;k++)if(a[p+k]!=plain[q+k]){same=false;break;}
    if(same){retained=true;break;}
   }
   if(!retained)appending=true;
   int len=0;while(len<16&&a[p+len]!=0)len++;
   if(len==0||len==16||(a[p+16]&255)>=150||a[p+29]!=5||a[p+148]!=1)return false;
   String code=new String(a,p,len,java.nio.charset.StandardCharsets.US_ASCII);
   if(!retained&&(!code.matches("[A-Z0-9_-]+")||used.contains(code)))return false;
   used.add(code);
  }
  return true;
 }
 static boolean magicMC(byte[] a){return a[0]=='N'&&a[1]=='2'&&a[2]=='M'&&a[3]=='C';}
 byte[][] build(byte[] edited,boolean backup)throws Exception{
 require((edited.length==plain.length||validResize(edited))&&str(edited,0,4).equals(str(plain,0,4)),"Kayıt değişmiş. Tekrar açın.");
 if(backup)return new byte[][]{raw,sfo};
 if(!encrypted)return new byte[][]{edited,sfo};
 byte[] out=encrypt(edited),m=sfo.clone();
 System.arraycopy(mac(out),0,m,file,16);
 Arrays.fill(m,params,params+128,(byte)0);boolean legacy=true;
 for(int i=params+32;i<params+48;i++)legacy&=sfo[i]==1;
 if(legacy)Arrays.fill(m,params+32,params+48,(byte)1);
 else System.arraycopy(aes(5,true,aes(256,true,cmac(m,5))),0,m,params+32,16);
 m[params]=1;
 System.arraycopy(mac(m),0,m,params+16,16);
 require(Arrays.equals(new Save(out,m).plain,edited),"Yeniden açma testi başarısız.");
 return new byte[][]{out,m};
 }
 byte[] export(byte[] edited,boolean backup)throws Exception{
 byte[][] pair=build(edited,backup);if(sfo==null)return pair[0];
 ByteArrayOutputStream bytes=new ByteArrayOutputStream();
 try(ZipOutputStream zip=new ZipOutputStream(bytes)){
 for(int i=0;i<2;i++){zip.putNextEntry(new ZipEntry(folder+"/"+(i==0?"DATA.BIN":"PARAM.SFO")));zip.write(pair[i]);zip.closeEntry();}
 }return bytes.toByteArray();
 }
}
