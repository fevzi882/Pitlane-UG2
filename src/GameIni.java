package tr.pitlane.ugeditor;
import java.io.*;
import java.util.*;
import java.nio.*;
import java.nio.charset.*;
final class GameIni {
 static final String FILE="NFSU20001_ppsspp.ini";
 static final String[] SETTINGS={"InternalResolution = 1","MultiSampleLevel = 0","TexScalingLevel = 1","TextureShader = Off","AnisotropyLevel = 0","SoftwareRenderer = False","HardwareTransformDebug = True","DisplayRefreshRate = 60","AutoFrameSkip = False","FrameSkip = 0"};
 static String key(String line){return line.substring(0,line.indexOf('=')).trim().toLowerCase(Locale.ROOT);}
 static byte[] apply(byte[] src)throws Exception{
 String s=StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(src)).toString();
 if(s.indexOf(0)>=0)throw new IOException();
 String bom=s.startsWith("\ufeff")?"\ufeff":"",nl=s.contains("\r\n")?"\r\n":"\n";
 StringBuilder out=new StringBuilder(bom);
 boolean graphics=false,found=false,cpu=false,done=false;
 Set<String> keys=new HashSet<>();for(String row:SETTINGS)keys.add(key(row));
 for(String line:s.substring(bom.length()).split("\r?\n")){
 String x=line.trim();
 if(x.startsWith("[")){
 cpu=x.equalsIgnoreCase("[CPU]");
 if(cpu){
 if(done)throw new IOException();done=true;
 graphics=false;out.append(line).append(nl).append("CPUSpeed = 0").append(nl);continue;
 }
 graphics=x.equalsIgnoreCase("[Graphics]");
 if(graphics){
 if(found)throw new IOException();found=true;
 out.append(line).append(nl);for(String row:SETTINGS)out.append(row).append(nl);continue;
 }}
 if(cpu&&line.contains("=")&&key(line).equals("cpuspeed"))continue;
 if(graphics&&line.contains("=")&&keys.contains(key(line)))continue;
 if(!s.isEmpty())out.append(line).append(nl);
 }
 if(!found){out.append("[Graphics]").append(nl);for(String row:SETTINGS)out.append(row).append(nl);}
 if(!done)out.append("[CPU]").append(nl).append("CPUSpeed = 0").append(nl);
 return out.toString().getBytes("UTF-8");
 }
}
