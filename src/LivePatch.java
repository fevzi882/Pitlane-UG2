package tr.pitlane.ugeditor;
import java.util.*;
import java.io.*;
import java.security.MessageDigest;
import java.util.zip.*;
import java.nio.*;
final class LivePatch {
 static void verify(byte[] data,String sha)throws Exception{
 byte[] digest=MessageDigest.getInstance("SHA-256").digest(data);
 if(!String.format(Locale.ROOT,"%064x",new java.math.BigInteger(1,digest)).equals(sha))throw new IOException("HASH");
 }
 static byte[] unpack(byte[] data)throws Exception{
 if(data.length>=4&&data[0]=='P'&&data[1]=='K'){
 try(ZipInputStream zip=new ZipInputStream(new ByteArrayInputStream(data))){
 ZipEntry entry=zip.getNextEntry();
 if(entry==null||!"Pitlane-Live.patch".equals(entry.getName()))throw new IOException();
 ByteArrayOutputStream buf=new ByteArrayOutputStream();byte[] block=new byte[4096];int count;
 while((count=zip.read(block))!=-1){if(buf.size()+count>16384)throw new IOException();buf.write(block,0,count);}
 data=buf.toByteArray();
 }}
 verify(data,"82f41f9b234b73c0373ebedf6900bd695bd3d877965264fa63729680c12a8de3");
 return data;
 }
 static byte[] apply(byte[] original,byte[] delta)throws Exception{
 original=new String(original,"UTF-8").replaceFirst("^\ufeff","").replace("\r\n","\n").getBytes("UTF-8");
 verify(original,"6428b30825a2009698fe82cc8c3e44dcf472470e73107299d254ff70767eb229");
 String[] src=new String(original,"UTF-8").split("\n",-1);
 StringBuilder out=new StringBuilder();int i=0;
 for(String line:new String(unpack(delta),"UTF-8").split("\n")){
 if(line.startsWith("--- ")||line.startsWith("+++ "))continue;
 if(line.startsWith("@@ ")){
 int pos=Integer.parseInt(line.substring(4,line.indexOf(',')))-1;
 while(i<pos)out.append(src[i++]).append('\n');
 }else{
 String value=line.substring(1);
 if(line.charAt(0)!='+'&&!src[i++].equals(value))throw new IOException();
 if(line.charAt(0)!='-')out.append(value).append('\n');
 }}
 for(;i<src.length;i++){out.append(src[i]);if(i<src.length-1)out.append((char)10);}
 byte[] result=out.toString().getBytes("UTF-8");
 verify(result,"1954dbe33396fbb17787937c55e234a7171e89cf03331de915d21775ab300a61");
 return result;
 }
 static byte[] defaults(){
 ByteBuffer b=ByteBuffer.allocate(59).order(ByteOrder.LITTLE_ENDIAN);
 for(int i=0;i<7;i++)b.putFloat(i==1?.7f:1f);
 b.put(new byte[]{78,50,79,80,26,0,5,5,0,0,0,1,0,0,1,0,0,3,0,0,0,0,0,10,0,0,0,0,5,0,0});
 return b.array();
 }
}
