package tr.pitlane.ugeditor;
import android.app.*;
import android.os.*;
import android.content.*;
import android.net.Uri;
import android.graphics.*;
import android.graphics.drawable.*;
import android.view.*;
import android.widget.*;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import android.database.Cursor;
import org.json.*;
import java.io.*;
import java.nio.*;
import java.util.*;
import java.util.concurrent.*;
import static java.nio.charset.StandardCharsets.UTF_8;

public final class Main extends Activity {
 static {System.loadLibrary("pitlane");}
 native String send(String command,String value);
 final ExecutorService worker=Executors.newSingleThreadExecutor();
 boolean busy;
 String pending="";
 LinearLayout root,header,tabs,bottom;
 ListView list;
 JSONArray rows=new JSONArray();
 Optics optics;
 int accent,fill,ink,card,baseButton;boolean glass;
 int dp(int x){return Math.round(getResources().getDisplayMetrics().density*x);}
 void appearance(JSONObject look){
  glass=look.optBoolean("glass");accent=look.optInt("label");fill=look.optInt("fill");ink=look.optInt("ink");
  card=look.optInt("card");baseButton=look.optInt("button");
  int sky=look.optInt("sky"),floor=look.optInt("floor"),low=look.optInt("low");
  GradientDrawable background=new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,new int[]{sky,floor,floor,low});
  list.setOnScrollListener(null);
  if(Build.VERSION.SDK_INT>=33&&look.optBoolean("optics"))optics=Optics.install(root,optics,sky,floor,low,look.optInt("glow"),look.optInt("material"));else optics=null;
  if(optics!=null){
   list.setOnScrollListener(new AbsListView.OnScrollListener(){public void onScrollStateChanged(AbsListView v,int state){} public void onScroll(AbsListView v,int start,int visible,int total){
    if(optics!=null&&optics.stats[0]<1)Optics.refresh(v);
   }});
  }else if(glass){
   int light=look.optInt("glow")&0xffffff;
   GradientDrawable halo=new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,new int[]{light|0x30000000,light});
   halo.setGradientType(GradientDrawable.RADIAL_GRADIENT);halo.setGradientCenter(.92f,.37f);halo.setGradientRadius(dp(280));
   list.setOnScrollListener(new AbsListView.OnScrollListener(){public void onScrollStateChanged(AbsListView l,int state){} public void onScroll(AbsListView l,int start,int visible,int total){
    View first=list.getChildAt(0);if(first!=null)halo.setGradientCenter(.92f,Glass.parallax(list.getFirstVisiblePosition(),list.getCount(),first.getTop(),first.getHeight()));
   }});
   root.setBackground(new LayerDrawable(new Drawable[]{background,halo}));
  }else root.setBackground(background);
  getWindow().setStatusBarColor(sky);getWindow().setNavigationBarColor(low);
 }
 LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
 void add(LinearLayout l,View v){
  LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(0,-2,1);p.setMargins(dp(3),dp(3),dp(3),dp(3));l.addView(v,p);
 }
 TextView label(String s,int size,int color){
  TextView t=new TextView(this);t.setText(s);t.setTextColor(color);t.setTextSize(size);t.setGravity(Gravity.CENTER_VERTICAL);
  t.setPadding(dp(12),dp(9),dp(12),dp(9));return t;
 }
 void shape(View v,int color,int radius){
  GradientDrawable g=new GradientDrawable();g.setCornerRadius(dp(radius));
  if(glass){new Glass(v,color,radius,color==fill,1,0,-1);return;}
  g.setColor(color);
  v.setBackground(new RippleDrawable(android.content.res.ColorStateList.valueOf(0x30ffffff),g,null));
 }
 TextView button(String text,String cmd,boolean selected){
  TextView t=label(text,14,selected?ink:Color.WHITE);t.setGravity(Gravity.CENTER);t.setMinHeight(dp(50));
  t.setPadding(dp(5),dp(9),dp(5),dp(9));shape(t,selected?fill:baseButton,25);
  t.setOnClickListener(v->run(cmd,""));return t;
 }
 void bar(LinearLayout l,JSONArray data){
  float from=l.getBackground() instanceof Glass?((Glass)l.getBackground()).f[6]:-1;
  l.setBackground(null);l.setOnTouchListener(null);l.removeAllViews();
  int active=-1;
  // Action buttons must still click when highlighted. Only tabs slide.
  if(glass&&l==tabs)for(int j=0;j<data.length();j++)if(data.optJSONArray(j).optBoolean(2))active=j;
  for(int i=0;i<data.length();i++){
   JSONArray d=data.optJSONArray(i);TextView t=button(d.optString(0),d.optString(1),d.optBoolean(2));
   if(!d.optBoolean(3,true)){t.setEnabled(false);t.setAlpha(.46f);}
   if(active>=0){t.setBackground(null);t.setTextColor(Color.WHITE);t.setSelected(i==active);}
   add(l,t);
  }
  if(active>=0){
   int shade=Color.rgb(Color.red(fill)*2/5+22,Color.green(fill)*2/5+22,Color.blue(fill)*2/5+22);
   Glass slider=new Glass(l,shade,25,true,data.length(),active,from);
   for(int i=0;i<l.getChildCount();i++)l.getChildAt(i).setOnTouchListener(slider);
  }
 }
 @Override public void onCreate(Bundle b){
  super.onCreate(b);
  root=row();root.setOrientation(LinearLayout.VERTICAL);root.setPadding(dp(10),dp(6),dp(10),dp(10));
  header=row();tabs=row();bottom=row();list=new ListView(this);
  list.setDivider(null);list.setDividerHeight(dp(7));list.setPadding(dp(3),dp(8),dp(3),dp(16));
  root.addView(header,-1,-2);root.addView(tabs,-1,-2);root.addView(list,new LinearLayout.LayoutParams(-1,0,1));root.addView(bottom,-1,-2);
  list.setAdapter(adapter);setContentView(root);run("start",getFilesDir().getAbsolutePath());
 }
 @Override public void onBackPressed(){run("back","");}
 @Override protected void onDestroy(){worker.shutdown();super.onDestroy();}
 void toast(String s){if(!s.isEmpty())Toast.makeText(this,s,Toast.LENGTH_LONG).show();}
 void run(String cmd,String arg){
  if(busy)return;busy=true;
  worker.execute(()->{
   String result=send(cmd,arg);
   runOnUiThread(()->{busy=false;if(isDestroyed())return;try{render(new JSONObject(result));}catch(Exception e){toast(e.toString());}});
  });
 }
 void render(JSONObject data)throws Exception{
  toast(data.optString("info"));if(!data.has("rows"))return;
  int first=list.getFirstVisiblePosition(),top=list.getChildCount()==0?0:list.getChildAt(0).getTop()-list.getPaddingTop();
  appearance(data.getJSONObject("look"));
  header.removeAllViews();add(header,label("///  "+data.getString("title"),20,Color.WHITE));
  if(!data.getBoolean("home"))header.addView(button("  ‹  ","back",false),dp(58),dp(48));
  else {
   TextView lang=button(data.getString("langButton"),"languages",false);
   lang.setSingleLine();lang.setEllipsize(android.text.TextUtils.TruncateAt.END);add(header,lang);
  }
  bar(tabs,data.getJSONArray("tabs"));bar(bottom,data.getJSONArray("bottom"));
  rows=data.getJSONArray("rows");adapter.notifyDataSetChanged();
  if(data.getBoolean("top"))list.setSelection(0);else list.setSelectionFromTop(Math.min(first,Math.max(0,rows.length()-1)),top);
  JSONArray effect=data.optJSONArray("intent");if(effect==null)return;
  String action=effect.optString(0),value=effect.optString(1);
  if(action.equals("languages")){languages(effect);return;}
  if(action.equals("exit")){finish();return;}
  if(action.equals("confirm")){new AlertDialog.Builder(this).setMessage(effect.optString(2)).setNegativeButton(android.R.string.cancel,null).setPositiveButton(android.R.string.ok,(d,i)->run(value,"")).show();return;}
  pending=value;
  Intent it=new Intent(action.equals("tree")?Intent.ACTION_OPEN_DOCUMENT_TREE:action.equals("create")?Intent.ACTION_CREATE_DOCUMENT:Intent.ACTION_OPEN_DOCUMENT);
  if(!action.equals("tree"))it.addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
  if(action.equals("create"))it.putExtra(Intent.EXTRA_TITLE,effect.optString(2));
  startActivityForResult(it,17);
 }
 @Override protected void onActivityResult(int id,int result,Intent it){
  if(id==17&&result==RESULT_OK&&it!=null&&it.getData()!=null)run("result:"+pending,it.getData().toString());
 }
 void languages(JSONArray menu){
  JSONArray options=menu.optJSONArray(4);
  String selected=menu.optString(3);
  Dialog dialog=new Dialog(this);
  dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
  LinearLayout body=row();body.setOrientation(LinearLayout.VERTICAL);
  body.setPadding(dp(14),dp(10),dp(14),dp(8));body.setBackgroundColor(card);
  LinearLayout top=row();add(top,label(menu.optString(1),20,accent));
  TextView close=button("×","",false);close.setContentDescription(getString(android.R.string.cancel));close.setOnClickListener(v->dialog.dismiss());
  top.addView(close,dp(50),dp(50));body.addView(top,-1,-2);
  EditText query=new EditText(this);query.setHint(menu.optString(2));query.setSingleLine();query.setMinHeight(dp(52));
  query.setTextColor(Color.WHITE);query.setHintTextColor(0xffdfd2d7);body.addView(query,-1,-2);
  ListView results=new ListView(this);body.addView(results,new LinearLayout.LayoutParams(-1,0,1));
  TextView empty=label(menu.optString(5),16,Color.WHITE);body.addView(empty,-1,-2);results.setEmptyView(empty);
  ArrayList<JSONArray> matches=new ArrayList<>();
  String[] keys=new String[options.length()];
  for(int i=0;i<keys.length;i++){matches.add(options.optJSONArray(i));keys[i]=LanguageFilter.fold(options.optJSONArray(i).optString(2));}
  BaseAdapter languages=new BaseAdapter(){
   public int getCount(){return matches.size();}
   public Object getItem(int i){return matches.get(i);}
   public long getItemId(int i){return i;}
   public View getView(int i,View old,ViewGroup parent){
    JSONArray item=matches.get(i);boolean active=selected.equals(item.optString(0));
    TextView t=old==null?label("",16,Color.WHITE):(TextView)old;
    t.setText((active?"✓  ":"")+item.optString(1));t.setMinHeight(dp(56));t.setTextColor(active?accent:Color.WHITE);
    return t;
   }
  };
  results.setAdapter(languages);
  results.setOnItemClickListener((parent,view,i,id)->{String code=matches.get(i).optString(0);dialog.dismiss();run("language",code);});
  query.addTextChangedListener(new android.text.TextWatcher(){
   public void beforeTextChanged(CharSequence s,int a,int b,int c){}
   public void afterTextChanged(android.text.Editable e){}
   public void onTextChanged(CharSequence text,int a,int b,int c){
    String filter=LanguageFilter.fold(text.toString());matches.clear();
    for(int i=0;i<keys.length;i++)if(keys[i].contains(filter))matches.add(options.optJSONArray(i));
    languages.notifyDataSetChanged();results.setSelection(0);
   }
  });
  dialog.setContentView(body);
  Window window=dialog.getWindow();window.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
  window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
  dialog.show();window.setLayout(-1,-1);
 }
 final BaseAdapter adapter=new BaseAdapter(){
  public int getCount(){return rows.length();}
  public Object getItem(int i){return rows.optJSONArray(i);}
  public long getItemId(int i){return i;}
  public View getView(int i,View recycled,ViewGroup parent){
   JSONArray a=rows.optJSONArray(i);String kind=a.optString(0),title=a.optString(1),cmd=a.optString(2),value=a.optString(3);
   if(kind.equals("swatches")){
    LinearLayout line=row();JSONArray choices=a.optJSONArray(4);
    for(int j=0;j<choices.length();j++){
     JSONArray choice=choices.optJSONArray(j);boolean active=choice.optBoolean(4);
     TextView swatch=label(active?"✓":"",19,choice.optInt(3));swatch.setGravity(Gravity.CENTER);
     swatch.setMinHeight(dp(48));swatch.setPadding(0,0,0,0);swatch.setSelected(active);swatch.setContentDescription(title+" · "+choice.optString(1));
     GradientDrawable chip=new GradientDrawable();chip.setColor(choice.optInt(2));chip.setCornerRadius(dp(18));chip.setStroke(dp(active?2:1),active?Color.WHITE:0x55ffffff);
     swatch.setBackground(chip);swatch.setOnClickListener(v->run(cmd,choice.optString(0)));add(line,swatch);
    }
    return line;
   }
   if(kind.equals("row")){LinearLayout l=row();bar(l,a.optJSONArray(1));return l;}
   if(kind.equals("hero")){LinearLayout l=row();l.setOrientation(LinearLayout.VERTICAL);l.addView(label(title,57,Color.WHITE),-1,-2);l.addView(label(value,17,accent),-1,-2);return l;}
   if(kind.equals("h"))return label(title,21,Color.WHITE);
   if(kind.equals("t"))return label(title,14,0xffe9e0e4);
   if(kind.equals("fold")){
    TextView header=button(title,cmd,a.optBoolean(3));
    header.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);
    header.setPaddingRelative(dp(18),dp(12),dp(14),dp(12));
    header.setTextSize(17);header.setMinHeight(dp(56));
    header.setSelected(a.optBoolean(3));
    return header;
   }
   if(kind.equals("stage")||kind.equals("check")){
    boolean checked=a.optBoolean(3);
    CheckBox box=new CheckBox(Main.this);
    box.setText(title);box.setTextSize(16);box.setGravity(Gravity.CENTER_VERTICAL|Gravity.START);
    box.setMinHeight(dp(58));box.setPaddingRelative(dp(14),dp(10),dp(12),dp(10));
    int fg=checked?ink:Color.WHITE;
    box.setTextColor(fg);box.setButtonTintList(android.content.res.ColorStateList.valueOf(fg));
    box.setChecked(checked);shape(box,checked?fill:card,18);
    box.setOnClickListener(v->run(cmd,""));
    if(kind.equals("stage")){
     LinearLayout line=row();
     line.addView(box,new LinearLayout.LayoutParams(0,-2,1));
     TextView arrow=button(a.optBoolean(5)?"▼":"▶",a.optString(4),false);
     arrow.setContentDescription(a.optString(6));arrow.setMinHeight(dp(58));
     LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(dp(54),-2);
     p.setMarginStart(dp(6));line.addView(arrow,p);
     return line;
    }
    if(a.optBoolean(4)){
     LinearLayout line=row();line.setPaddingRelative(dp(20),0,0,0);
     line.addView(box,-1,-2);return line;
    }
    return box;
   }
   if(kind.equals("b"))return button(title,cmd,false);
   LinearLayout l=row();l.setOrientation(LinearLayout.VERTICAL);shape(l,card,20);
   l.addView(label(title,14,accent),-1,-2);
   TextView current=label(value+"    ▾",18,Color.WHITE);l.addView(current,-1,-2);
   l.setOnClickListener(view->{
    AlertDialog.Builder box=new AlertDialog.Builder(Main.this).setTitle(title).setNegativeButton(android.R.string.cancel,null);
    if(kind.equals("pick")){
     JSONArray opts=a.optJSONArray(4);String[] names=new String[opts.length()];int index=-1;
     for(int j=0;j<names.length;j++){names[j]=opts.optJSONArray(j).optString(1);if(names[j].equals(value))index=j;}
     box.setSingleChoiceItems(names,index,(d,j)->{d.dismiss();run(cmd,opts.optJSONArray(j).optString(0));}).show();
    }else{
     EditText input=new EditText(Main.this);input.setSingleLine();input.setText(value);input.selectAll();
     if(kind.equals("num")){input.setInputType(2|4096);box.setMessage(a.optString(4)+" – "+a.optString(5));}
     box.setView(input).setPositiveButton(android.R.string.ok,(d,j)->run(cmd,input.getText().toString())).show();
    }
   });
   return l;
  }
 };
 byte[] io(String op,String url,byte[] data)throws Exception{
  if(op.equals("decode")||op.equals("encode")){
   int size=op.equals("encode")?Integer.parseInt(url):data.length;
   int end=4+ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN).getInt();
   Save save=new Save(Arrays.copyOfRange(data,4,end),end==size?null:Arrays.copyOfRange(data,end,size));
   if(op.equals("decode"))return save.plain;
   byte[][] pair=save.build(Arrays.copyOfRange(data,size,data.length),false);
   byte[] meta=pair[1]==null?new byte[0]:pair[1];
   return ByteBuffer.allocate(4+pair[0].length+meta.length).order(ByteOrder.LITTLE_ENDIAN).putInt(pair[0].length).put(pair[0]).put(meta).array();
  }
  ContentResolver cr=getContentResolver();Uri u=Uri.parse(url);
  if(op.equals("fd"))try(ParcelFileDescriptor fd=cr.openFileDescriptor(u,"r")){return ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(fd.detachFd()).array();}
  if(op.equals("list")){
   String id=DocumentsContract.isDocumentUri(this,u)?DocumentsContract.getDocumentId(u):DocumentsContract.getTreeDocumentId(u);
   JSONArray out=new JSONArray();
   try(Cursor c=cr.query(DocumentsContract.buildChildDocumentsUriUsingTree(u,id),new String[]{Document.COLUMN_DISPLAY_NAME,Document.COLUMN_DOCUMENT_ID,Document.COLUMN_MIME_TYPE},null,null,null)){
    while(c.moveToNext()&&out.length()<4096)out.put(new JSONArray().put(c.getString(0)).put(DocumentsContract.buildDocumentUriUsingTree(u,c.getString(1)).toString()).put(Document.MIME_TYPE_DIR.equals(c.getString(2))));
   }
   return out.toString().getBytes(UTF_8);
  }
  if(op.equals("name"))try(Cursor c=cr.query(u,new String[]{Document.COLUMN_DISPLAY_NAME},null,null,null)){if(c.moveToFirst())return c.getString(0).getBytes(UTF_8);throw new IOException();}
  if(op.equals("write"))try(OutputStream out=cr.openOutputStream(u,"wt")){out.write(data);return new byte[0];}
  int max=op.equals("large")?8388608:524288;
  try(InputStream in=cr.openInputStream(u);ByteArrayOutputStream bytes=new ByteArrayOutputStream()){
   byte[] chunk=new byte[8192];int n;
   while((n=in.read(chunk))!=-1){if(bytes.size()+n>max)throw new IOException("File too large");bytes.write(chunk,0,n);}
   return bytes.toByteArray();
  }
 }
}
