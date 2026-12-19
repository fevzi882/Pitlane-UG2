package tr.pitlane.ugeditor;
import java.util.*;
import java.text.SimpleDateFormat;
final class Journal {
 static final int LIMIT=300;
 static String timestamp(String format){return new SimpleDateFormat(format,Locale.US).format(new Date());}
 static String append(String old,String code) {
  if(code==null||!code.matches("[A-Z0-9_ .:-]{1,90}"))return old;
  String row=timestamp("yyyy-MM-dd HH:mm:ss Z")+"  "+code+"\n";
  String all=old+row;int count=0;
  for(int i=all.length()-1;i>=0;i--)if(all.charAt(i)=='\n'&&++count>LIMIT)return all.substring(i+1);
  return all;
 }
 static String report(String body,int android,String lang){
  return "Pitlane UG2 1.1 | Android API "+android+" | UI "+lang+"\n"+timestamp("yyyy-MM-dd HH:mm:ss Z")+"\n\n"+body;
 }
}
