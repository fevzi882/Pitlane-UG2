package tr.pitlane.ugeditor;
import java.io.*;
import java.nio.*;
import java.nio.channels.FileChannel;
import java.util.Arrays;

/** Bounded ISO 9660 lookup for the loose career asset in OpenUG2 PSP discs. */
final class RaceSource {
 static final int SECTOR=2048, LIMIT=65536;
 static class Problem extends IOException { final String code; Problem(String c){super(c);code=c;} }
 final FileChannel channel;
 boolean iso;
 RaceSource(FileChannel c){channel=c;}
 static long number(byte[] a,int i){return ByteBuffer.wrap(a).order(ByteOrder.LITTLE_ENDIAN).getInt(i)&0xffffffffL;}
 static boolean magic(byte[] a,String s){
  if(a.length<s.length())return false;
  for(int i=0;i<s.length();i++)if(a[i]!=(byte)s.charAt(i))return false;
  return true;
 }
 byte[] at(long pos,int len)throws IOException{
  ByteBuffer buf=ByteBuffer.allocate(len);
  while(buf.hasRemaining()){
   int n=channel.read(buf,pos+buf.position());
   if(n<=0)throw new Problem("TRUNCATED");
  }
  return buf.array();
 }
 static final class Entry {
  long offset,size;boolean dir;
  Entry(byte[] a,int i){
   offset=(number(a,i+2)+(a[i+1]&255))*SECTOR;
   size=number(a,i+10);dir=(a[i+25]&2)!=0;
  }
 }
 Entry find(Entry parent,String name,boolean dir)throws IOException{
  if(parent==null)return null;
  if(!parent.dir||parent.size>8388608)throw new Problem("DIRECTORY");
  for(long offset=0;offset<parent.size;offset+=SECTOR){
   byte[] sector=at(parent.offset+offset,(int)Math.min(SECTOR,parent.size-offset));
   for(int p=0;p<sector.length;){
    int len=sector[p]&255;
    if(len==0)break;
    if(len<34||p+len>sector.length)throw new Problem("DIRECTORY");
    int n=sector[p+32]&255;
    if(n>len-33)throw new Problem("DIRECTORY");
    String label=new String(sector,p+33,n,"US-ASCII");
    int version=label.indexOf(';');
    if(version>=0)label=label.substring(0,version);
    if(name.equalsIgnoreCase(label)){
     Entry e=new Entry(sector,p);if(e.dir==dir)return e;
    }
    p+=len;
   }
  }
  return null;
 }
 byte[] read()throws IOException{
  ByteBuffer buf=ByteBuffer.allocate(LIMIT);buf.limit(4);
  while(buf.hasRemaining())if(channel.read(buf)<=0)throw new Problem("TRUNCATED");
  if(magic(buf.array(),"N2CA")){
   buf.limit(LIMIT);while(buf.hasRemaining()&&channel.read(buf)>0){}
   return Arrays.copyOf(buf.array(),buf.position());
  }
  if(magic(buf.array(),"CISO")||magic(buf.array(),"ZISO"))throw new Problem("COMPRESSED");
  iso=true;
  for(int i=16;i<32;i++){
   byte[] vol=at(i*SECTOR,SECTOR);
   if(!"CD001".equals(new String(vol,1,5,"US-ASCII"))||(vol[0]&255)==255)break;
   if(vol[0]!=1)continue;
   if((vol[128]&255)!=0||(vol[129]&255)!=8||(vol[156]&255)<34)throw new Problem("DIRECTORY");
   Entry root=new Entry(vol,156);
   Entry game=find(root,"PSP_GAME",true);
   Entry file=find(find(game,"SYSDIR",true),"career.n2cr",false);
   if(file==null)file=find(find(game,"USRDIR",true),"career.n2cr",false);
   if(file==null)file=find(root,"career.n2cr",false);
   if(file==null)throw new Problem("MISSING");
   byte[] data=at(file.offset,(int)Math.min(LIMIT,file.size));
   if(!magic(data,"N2CA"))throw new Problem("BAD_TABLE");
   return data;
  }
  throw new Problem("NOT_ISO");
 }
}
