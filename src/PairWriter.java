package tr.pitlane.ugeditor;
import java.util.Arrays;
import java.io.IOException;
abstract class PairWriter {
 abstract byte[] readPart(int i)throws Exception;
 abstract void writePart(int i,byte[] data)throws Exception;
 abstract void backup(byte[][] pair)throws Exception;
 void verify(int i,byte[] expected)throws Exception{
 if(!Arrays.equals(readPart(i),expected))throw new IOException("Dosya içeriği farklı.");
 }
 void apply(byte[][] before,byte[][] after,boolean rescue)throws Exception{
 for(int i=0;i<2;i++)if(before[i]!=null){
 try{verify(i,before[i]);}catch(Exception e){throw new IOException("Kayıt değişmiş veya okunamıyor. Yeniden açın.");}}
 if(!rescue)backup(before);
 int last=-1;
 try{
 for(int i=0;i<2;i++)if(!Arrays.equals(before[i],after[i])){
 last=i;writePart(i,after[i]);verify(i,after[i]);}
 for(int i=0;i<2;i++)if(after[i]!=null)verify(i,after[i]);
 }catch(Exception e){
 boolean ok=true;
 for(int i=last;i>=0;i--){
 try{verify(i,before[i]);continue;}catch(Exception ignored){}
 try{writePart(i,before[i]);verify(i,before[i]);}catch(Exception failed){ok=false;}
 }
 throw new IOException(ok?"Yazılamadı. Önceki dosyalar korundu. Klasöre yazma iznini kontrol edin.":"Geri yükleme tamamlanamadı. Oyunu açmadan aynı klasörü seçip yedeği geri yükleyin.");
 }
 }
}
