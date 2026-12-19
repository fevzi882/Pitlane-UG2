package tr.pitlane.ugeditor;
import android.graphics.*;
import android.graphics.drawable.BitmapDrawable;
import android.view.*;

final class Optics {
 static native String program(int profile);
 static native int[] backdrop(int sky,int floor,int low,int light);
 static native void sample(float[] data,float millis);
 final View root;final int sky,floor,low,light,profile;final int[] pos=new int[2],origin=new int[2];
 final float[] stats=new float[4];long previous;final Paint paint=new Paint(3);final Bitmap image;
 Optics(View view,int s,int f,int l,int tint,int mode){
  profile=mode;root=view;sky=s;floor=f;low=l;light=tint;
  image=Bitmap.createBitmap(backdrop(s,f,l,tint),240,480,Bitmap.Config.ARGB_8888);
  RuntimeShader shader=new RuntimeShader(program(mode));BitmapShader input=new BitmapShader(image,Shader.TileMode.CLAMP,Shader.TileMode.CLAMP);
  input.setFilterMode(BitmapShader.FILTER_MODE_LINEAR);shader.setInputShader("scene",input);paint.setShader(shader);
 }
 static Optics install(View root,Optics old,int s,int f,int l,int tint,int mode){
  try{
   if(old!=null&&old.sky==s&&old.floor==f&&old.low==l&&old.light==tint&&old.profile==mode)return old;
   Optics next=new Optics(root,s,f,l,tint,mode);BitmapDrawable bg=new BitmapDrawable(root.getResources(),next.image);
   bg.setGravity(Gravity.FILL);bg.setFilterBitmap(true);root.setBackground(bg);return next;
  }catch(RuntimeException unsupported){return null;}
 }
 static void refresh(View v){
  if(v.getBackground() instanceof Glass)v.invalidate();
  else if(v instanceof ViewGroup){ViewGroup group=(ViewGroup)v;for(int i=0;i<group.getChildCount();i++)refresh(group.getChildAt(i));}
 }
 void draw(Canvas canvas,Glass g){
  if(stats[0]>=2||!canvas.isHardwareAccelerated()||root.getWidth()==0||root.getHeight()==0||root.getRootView()!=g.host.getRootView())return;
  long now=g.host.getDrawingTime();if(now!=previous){sample(stats,(float)(now-previous));previous=now;}
  if(stats[0]>=1&&!g.down&&g.f[12]<.01f)return;
  try{
   RuntimeShader shader=(RuntimeShader)paint.getShader();RectF r=g.rect;float[] f=g.f;Rect b=g.getBounds();
   g.host.getLocationInWindow(pos);root.getLocationInWindow(origin);
   float cx=pos[0]-origin[0]+b.left+b.width()*f[14]+g.density*f[10],cy=pos[1]-origin[1]+b.exactCenterY()+g.density*f[11];
   float radius=Math.min(g.radius*g.density,Math.min(r.right,r.bottom)),bevel=Math.min(19*g.density,radius*.85f);
   shader.setFloatUniform("lens",r.right,r.bottom,radius,bevel);
   shader.setFloatUniform("viewport",cx,cy,240f/root.getWidth(),480f/root.getHeight());
   shader.setFloatUniform("contact",(f[2]-f[14])*b.width(),(f[4]-.5f)*r.height(),f[12]*3,bevel);
   shader.setFloatUniform("stretch",f[8],f[9]);canvas.drawRoundRect(r,radius,radius,paint);
  }catch(RuntimeException unsupported){stats[0]=2;}
 }
}
