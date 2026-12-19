package tr.pitlane.ugeditor;
import java.nio.file.*;
import java.nio.*;
class Optics{
 static {System.loadLibrary("pitlane");}
 static native int[] backdrop(int a,int b,int c,int d);
 static native String program(int m);
 static native void sample(float[] s,float ms);
 public static void main(String[] args)throws Exception{
  float[] state=new float[4];
  for(int i=0;i<120;i++)sample(state,16);
  assert state[0]==0;
  for(int mode=1;mode<=2;mode++){for(int i=0;i<12;i++)sample(state,34);assert state[0]==mode;}
  for(int m=0;m<3;m++)Files.write(Paths.get("out/lens"+m),program(m).getBytes("UTF-8"));
  int[] image=backdrop(0xff651423,0xff210c10,0xff3d0d19,0xffff3d42);
  assert image.length==240*480;
  ByteBuffer buf=ByteBuffer.allocate(image.length*4).order(ByteOrder.LITTLE_ENDIAN);
  buf.asIntBuffer().put(image);Files.write(Paths.get("out/backdrop"),buf.array());
  System.out.println("Optics JNI PASS");
 }
}
