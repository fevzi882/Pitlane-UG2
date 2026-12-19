package tr.pitlane.ugeditor;
class Glass {
 static {System.loadLibrary("pitlane");}
 static native float parallax(int first,int total,int top,int height);
 static native int[] reflection(int size);
 static native int[] texture(int w,int h,float r,int color,boolean selected);
 static native boolean step(float[] frame,float dt,boolean down,float x,float y,float tab);
 static native int gesture(float[] input,int event,float x,float y,float slop,int count,int current);
 public static void main(String[] args){
  int[] pixels=texture(400,80,40,0xff455176,false);
  assert pixels.length==32000 && pixels[0]==0 && (pixels[40*400+200]>>>24)>100;
  assert (pixels[200]>>>24)>(pixels[40*400+200]>>>24);
  assert reflection(192)[0]==0;
  assert parallax(0,20,0,50)<parallax(10,20,0,50);
  float[] input={0,0,0,0,400,60,0,0};
  for(int n=2;n<=4;n++){
   for(int i=0;i<n;i++)for(int j=0;j<n;j++){
    int a=(int)(400*(i+.5)/n),b=(int)(400*(j+.5)/n);
    assert gesture(input,0,a,30,8,n,i)==-1;
    assert gesture(input,2,b,30,8,n,i)==-1;
    assert gesture(input,1,b,30,8,n,i)==(i==j?-1:j);
   }
  }
  for(int cancel:new int[]{2,3,5}){
   gesture(input,0,50,30,8,4,0);
   gesture(input,cancel,50,55,8,4,0);
   assert gesture(input,1,250,30,8,4,0)==-1;
  }
  for(int hz:new int[]{30,60,90,120,144}){
   float[] f=new float[18];f[6]=.125f;f[17]=4;
   for(int i=0;i<hz;i++){
    step(f,1f/hz,true,.8f,.6f,.875f);
    assert f[14]>=.125f && f[14]<=.875f;
   }
   assert f[0]==1&&f[6]==.875f;
   boolean moving=true;float min=0;
   for(int i=0;i<hz;i++){moving=step(f,1f/hz,false,.8f,.6f,.875f);min=Math.min(min,f[0]);}
   assert !moving&&min<0&&f[0]==0&&f[8]==1&&f[9]==1;
   f[16]=1;step(f,1f/hz,false,.8f,.6f,.875f);assert f[0]>0;
   assert !step(f,1f,false,.8f,.6f,.125f)&&f[6]==.125f;
  }
  System.out.println("Glass JNI PASS");
 }
}
