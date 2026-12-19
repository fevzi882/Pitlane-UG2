package tr.pitlane.ugeditor;
import java.io.*;
import java.nio.channels.FileChannel;
import java.util.*;
final class VisualSource extends RaceSource {
 VisualSource(FileChannel c){super(c);}
 static String modelKey(String m){
  String k=m.trim().toUpperCase(Locale.ROOT);
  if(k.equals("206")||k.equals("PEUGEOT206")||k.equals("PEUGEOT")||k.equals("PEUGOT206"))return "PEUGOT";
  if(k.equals("106")||k.equals("PEUGEOT106"))return "PEUGOT106";
  return k;
 }
 Map<String,byte[]> catalog(String model)throws IOException{
  model=modelKey(model);
  if(!model.matches("[A-Za-z0-9_-]{1,15}"))throw new IOException();
  Map<String,byte[]> result=new LinkedHashMap<>();
  for(int i=16;i<32;i++){
   byte[] h=at(i*SECTOR,SECTOR);
   if(!"CD001".equals(new String(h,1,5,"US-ASCII"))||(h[0]&255)==255)break;
   if(h[0]!=1)continue;
   if(((h[128]&255)!=0||(h[129]&255)!=8))throw new IOException();
   Entry root=new Entry(h,156),game=find(root,"PSP_GAME",true);
   for(Entry dir:new Entry[]{find(game,"SYSDIR",true),find(game,"USRDIR",true),root}){
    Entry g=find(dir,"garage.n2gr",false);
    if(g==null)continue;
    if(g.size<12||g.size>2097152)throw new IOException();
    byte[] garage=at(g.offset,(int)g.size);
    if(!magic(garage,"N2GR"))throw new IOException();
    result.put("garage",garage);
    Entry cars=find(dir,"cars.n2cl",false);
    if(cars!=null&&cars.size>=92&&cars.size<=3212)result.put("cars",at(cars.offset,(int)cars.size));
    for(String[] spec:new String[][]{{"rim","rims.n2rm","N2RM"},{"vinyl","vinyls-"+model+".n2vc","N2VC"},{"audio","trunk.n2tc","N2TC"}}){
     Entry e=find(dir,spec[1],false);if(e==null||e.size<16)continue;
     byte[] head=at(e.offset,16);if(!magic(head,spec[2]))continue;
     long n=number(head,8),m=number(head,12);
     long bytes=spec[0].equals("rim")?16+100*n+44*m:spec[0].equals("vinyl")?12+60*n:16+48*n+1748*m;
     if(bytes>=12&&bytes<=e.size&&bytes<=262144){
      byte[] raw=at(e.offset,(int)bytes);result.put(spec[0],raw);
     }
    }
    for(String[] spec:new String[][]{{"names","partnames.n2pn","N2PN"},{"styles","rimstyles.n2rs","N2RS"}}){
     try{
      Entry e=find(dir,spec[1],false);
      if(e!=null&&e.size>=12&&e.size<=589840){
       byte[] bytes=at(e.offset,(int)e.size);
       if(magic(bytes,spec[2]))result.put(spec[0],bytes);
      }
     }catch(IOException ignored){}
    }
    return result;
   }
   break;
  }
  throw new IOException("garage.n2gr");
 }
}
