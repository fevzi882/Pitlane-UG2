package tr.pitlane.ugeditor;
import java.util.*;
import java.io.IOException;
final class SaveFolders {
 interface Reader {Map<String,String> children(String id)throws Exception;}
 final Map<String,String> slots=new TreeMap<>();
 String bin,sfo;
 int levels,entries,other,gameSlots;
 boolean sawPsp,sawData,sawState;
 static SaveFolders scan(String root,boolean cars,Reader reader)throws Exception{
  SaveFolders out=new SaveFolders();
  Set<String> seen=new HashSet<>();
  for(int depth=0;depth<3&&seen.add(root);depth++){
   Map<String,String> items=reader.children(root);
   out.entries+=items.size();out.levels++;
   String psp=null,data=null;
   for(Map.Entry<String,String> e:items.entrySet()){
    String name=e.getKey().trim().toUpperCase(Locale.ROOT),id=e.getValue();
    if(name.equals("PSP"))psp=id;
    if(name.equals("SAVEDATA"))data=id;
    if(name.equals("PPSSPP_STATE"))out.sawState=true;
    if(name.equals("DATA.BIN"))out.bin=id;
    if(name.equals("PARAM.SFO"))out.sfo=id;
    if(name.matches("NFSU2VIEW(CAREER|PROFILE|MYCARS)[0-7]?")){
     out.gameSlots++;
     if(!cars||name.startsWith("NFSU2VIEWMYCARS")||name.startsWith("NFSU2VIEWCAREER"))out.slots.put(name,id);
     else out.other++;
    }
   }
   if(out.bin!=null||out.sfo!=null||out.gameSlots>0)break;
   if(data!=null&&!out.sawData){out.sawData=true;root=data;}
   else if(psp!=null&&!out.sawPsp&&!out.sawData){out.sawPsp=true;root=psp;}
   else break;
  }
  return out;
 }
 String autoTarget(boolean garage){
  return garage&&slots.size()==1?slots.values().iterator().next():null;
 }
 String report(){
  return "INFO SCAN L"+levels+" ITEMS "+entries+" PSP "+(sawPsp?1:0)+" SAVEDATA "+(sawData?1:0)+" SLOTS "+gameSlots+" MATCH "+slots.size()+" BIN "+(bin==null?0:1)+" SFO "+(sfo==null?0:1);
 }
}
