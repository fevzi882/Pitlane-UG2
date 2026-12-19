package tr.pitlane.ugeditor;
import android.graphics.*;
import android.graphics.drawable.Drawable;
import android.view.*;
import android.widget.LinearLayout;
import android.util.LruCache;
import android.os.SystemClock;
import android.provider.Settings;

final class Glass extends Drawable implements View.OnTouchListener {
 static native float parallax(int first,int total,int top,int height);
 static native int[] reflection(int size);
 static final Bitmap gleam=Bitmap.createBitmap(reflection(192),192,192,Bitmap.Config.ARGB_8888);
 static native int[] texture(int w,int h,float r,int color,boolean selected);
 static native boolean step(float[] frame,float dt,boolean down,float x,float y,float tab);
 static native int gesture(float[] input,int event,float x,float y,float slop,int count,int current);
 static final LruCache<String,Bitmap> cache=new LruCache<String,Bitmap>(3072){protected int sizeOf(String k,Bitmap v){return 1+v.getByteCount()/1024;}};
 final View host;final int color,radius,count,current;final float density;final boolean selected,animate;
 final float[] f=new float[18],input=new float[8];final Paint paint=new Paint(3),light=new Paint(1);
 final RectF rect=new RectF();final Path clip=new Path();final Matrix matrix=new Matrix();
 Bitmap image;long last;float x=.5f,y=.5f,target;boolean down;
 Glass(View view,int tint,int r,boolean active,int n,int index,float from){
  host=view;color=tint;radius=r;count=n;current=index;selected=active;density=view.getResources().getDisplayMetrics().density;
  animate=Settings.Global.getFloat(view.getContext().getContentResolver(),Settings.Global.ANIMATOR_DURATION_SCALE,1f)>0;
  f[17]=n;f[2]=f[4]=.5f;target=(index+.5f)/n;f[6]=from<0?target:from;input[2]=target;
  light.setFilterBitmap(true);
  view.setBackground(this);view.setOnTouchListener(this);
 }
 protected void onBoundsChange(Rect bounds){
  float width=bounds.width()/(float)count-(count>1?6*density:0),height=bounds.height()-(count>1?6*density:0);
  if(width<1||height<1){image=null;return;}
  float scale=Math.min(1.6f/density,Math.min(1024f/width,512f/height));
  int w=Math.max(1,Math.round(width*scale)),h=Math.max(1,Math.round(height*scale));
  String key=w+"/"+h+"/"+radius+"/"+color+"/"+selected;image=cache.get(key);
  if(image==null){image=Bitmap.createBitmap(texture(w,h,radius*density*scale,color,selected),w,h,Bitmap.Config.ARGB_8888);cache.put(key,image);}
  rect.set(-width/2,-height/2,width/2,height/2);clip.reset();clip.addRoundRect(rect,radius*density,radius*density,Path.Direction.CW);
 }
 public void draw(Canvas c){
  if(image==null)return;long now=SystemClock.uptimeMillis();float dt=last==0?.016f:(now-last)*.001f;last=now;
  boolean moving=step(f,animate?dt:1,down,x,y,target);Rect b=getBounds();
  c.save();c.translate(b.left+b.width()*f[14]+density*f[10],b.exactCenterY()+density*f[11]);c.scale(f[8],f[9]);
  if(android.os.Build.VERSION.SDK_INT>=33&&host.getContext() instanceof Main){Optics optics=((Main)host.getContext()).optics;if(optics!=null)optics.draw(c,this);}
  c.drawBitmap(image,null,rect,paint);
  if(f[12]+f[15]>.002f){
   c.clipPath(clip);float r=Math.min(rect.width(),rect.height()*1.9f)*f[13];matrix.setScale(r/96f,r/96f);
   matrix.postTranslate((f[2]-f[14])*b.width()-r,(f[4]-.5f)*rect.height()-r);
   light.setAlpha(Math.round(255*(f[12]+f[15])));c.drawBitmap(gleam,matrix,light);
  }
  c.restore();if(moving)host.postInvalidateOnAnimation();
 }
 public boolean onTouch(View v,MotionEvent e){
  int action=e.getActionMasked();float px=e.getX()+v.getLeft()*(count>1?1:0),py=e.getY()+v.getTop()*(count>1?1:0);
  if(SystemClock.uptimeMillis()-last>48)last=0; if(action==0){input[4]=host.getWidth();input[5]=host.getHeight();}
  int pick=gesture(input,action,px,py,ViewConfiguration.get(v.getContext()).getScaledTouchSlop(),count,current);
  if(action==1&&down)f[16]=1;down=input[3]>0;x=input[0];y=input[1];target=input[2];host.invalidate();
  if(count>1&&pick>=0)((LinearLayout)host).getChildAt(pick).performClick();
  return count>1;
 }
 public void setAlpha(int a){paint.setAlpha(a);}
 public void setColorFilter(ColorFilter filter){paint.setColorFilter(filter);}
 public int getOpacity(){return PixelFormat.TRANSLUCENT;}
}
