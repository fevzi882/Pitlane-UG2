package tr.pitlane.ugeditor;
import android.app.*;
import android.os.*;
import android.content.*;
import android.webkit.*;
import android.widget.Toast;
import android.util.Base64;
import java.io.*;
public class Main extends Activity {
 WebView web;android.net.Uri source;
 String language="tr";
 org.json.JSONObject codes,messages;
 String asset(String name)throws Exception{return new String(read(getAssets().open(name),200000),"UTF-8");}
 String tr(String value){
 if(messages==null||value==null)return value;
 if(messages.has(value))return messages.optString(value,value);
 String prefix="Yedek yüklenemedi. ";
 if(value.startsWith(prefix))return tr(prefix.trim())+" "+value.substring(prefix.length());
 return value;
 }
 android.content.SharedPreferences journal(){return getSharedPreferences("pitlane_events",MODE_PRIVATE);}
 synchronized void event(String code){
 try{String old=journal().getString("rows","");journal().edit().putString("rows",Journal.append(old,code)).apply();}catch(Exception ignored){}
 }
 String exportBody,exportExt;
 org.json.JSONObject versions() throws Exception{
 android.content.pm.PackageInfo info=getPackageManager().getPackageInfo(getPackageName(),0);
 return new org.json.JSONObject().put("version",info.versionName).put("build",info.versionCode)
 .put("android",Build.VERSION.RELEASE).put("api",Build.VERSION.SDK_INT);
 }
 String snapshot(){
 try{
 org.json.JSONObject obj=versions();
 obj.put("app","Pitlane UG2 "+obj.getString("version"));
 obj.put("generated",Journal.timestamp("yyyy-MM-dd HH:mm:ss Z"));
 obj.put("api",Build.VERSION.SDK_INT);obj.put("language",language);
 obj.put("model",Build.MANUFACTURER+" "+Build.MODEL);
 if(Build.VERSION.SDK_INT>=26)try{
 android.content.pm.PackageInfo w=WebView.getCurrentWebViewPackage();
 if(w!=null)obj.put("webview",w.versionName);
 }catch(Exception ignored){}
 obj.put("rows",journal().getString("rows",""));
 return obj.toString();
 }catch(Exception e){return "{}";}
 }
 void exportEvents(String ext,String body){
 if(ext==null||!ext.matches("txt|csv|json")||body==null||body.isEmpty()||body.length()>500000||exportBody!=null)return;
 try{
 exportBody=body;exportExt=ext;
 String mime="json".equals(ext)?"application/json":"csv".equals(ext)?"text/csv":"text/plain";
 startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(mime).putExtra(Intent.EXTRA_TITLE,"Pitlane-Diagnostics-"+Journal.timestamp("yyyyMMdd-HHmmss")+"."+ext),7);
 }catch(Exception e){exportBody=null;event("ERROR LOG_PICKER");msg("Dosya seçici açılamadı.");}
 }
 void writeEvents(android.net.Uri uri){
 try{
 if(exportBody==null||uri.equals(source)||uri.equals(metaUri)||uri.equals(perfUri)||uri.equals(waitBin))throw new IOException();
 byte[] content=exportBody.getBytes("UTF-8");
 try(OutputStream out=getContentResolver().openOutputStream(uri,"wt")){out.write(content);out.flush();}
 event("OK LOG_EXPORT "+exportExt.toUpperCase(java.util.Locale.ROOT)+" BYTES "+content.length);
 msg(language.equals("tr")?"Rapor kaydedildi (."+exportExt+")":"✓ Pitlane · LOG (."+exportExt+")");
 }catch(Exception e){event("ERROR LOG_EXPORT");msg("Yazılamadı. Farklı bir klasör deneyin.");}
 finally{exportBody=null;}
 }
 void issue(Exception e){
 String reason=e instanceof SecurityException?"ACCESS_DENIED":e instanceof FileNotFoundException?"FILE_NOT_FOUND":e instanceof IOException?"IO":"FORMAT_OR_SYSTEM";
 String s=e.getMessage();
 if(s!=null){
 if(s.contains("eşleşmiyor"))reason="PAIR_MISMATCH";
 else if(s.contains("Şifreleme"))reason="ENCRYPTION_MODE";
 else if(s.contains("Geri yükleme tamamlanamadı"))reason="ROLLBACK_FAILED";
 else if(s.contains("Önceki dosyalar"))reason="ROLLBACK_OK";
 else if(s.contains("değişmiş"))reason="SAVE_CHANGED";
 else if(s.contains("SFO"))reason="SFO_INVALID";
 else if(s.startsWith("DATA.BIN yok"))reason="NO_DATA_BIN";
 else if(s.startsWith("OpenUG2 kayıt"))reason="SFO_FOLDER";
 else if(s.startsWith("OpenUG2 Mode"))reason="UNKNOWN_MAGIC";
 else if(s.contains("DATA.BIN"))reason="DATA_INVALID";
 else if(s.contains("Yedek")||s.contains("yedek"))reason="BACKUP_UNAVAILABLE";
 }
 event("ERROR "+reason+" "+e.getClass().getSimpleName().toUpperCase(java.util.Locale.ROOT).replaceAll("[^A-Z0-9_]",""));
 }
 void msg(String s){Toast.makeText(this,tr(s),Toast.LENGTH_LONG).show();}
 public void onCreate(Bundle b){
 super.onCreate(b);event("INFO APP_OPEN");
 try{
 codes=new org.json.JSONObject(asset("languages.json"));
 java.util.Locale sys=java.util.Locale.getDefault();
 String id=sys.getLanguage();
 if(id.equals("zh"))id=(sys.getScript().equals("Hant")||sys.getCountry().matches("TW|HK|MO"))?"zh-TW":"zh-CN";
 else if(id.equals("in"))id="id";else if(id.equals("he"))id="iw";else if(id.equals("fil"))id="tl";else if(id.equals("jv"))id="jw";
 else if(id.equals("nb")||id.equals("nn"))id="no";
 else if(id.equals("pt")&&sys.getCountry().equals("PT"))id="pt-PT";
 else if(id.equals("fr")&&sys.getCountry().equals("CA"))id="fr-CA";
 language=prefs().getString("ui.language",id);
 if(!codes.has(language))language="tr";
 messages=new org.json.JSONObject(asset("msg/"+language+".json"));
 }catch(Exception bad){language="tr";}
 getWindow().setStatusBarColor(0xff0b1016);getWindow().setNavigationBarColor(0xff0b1016);
 try{
 if((getApplicationInfo().flags & android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE)!=0) WebView.setWebContentsDebuggingEnabled(true);
 web=new WebView(this);setContentView(web);web.setBackgroundColor(0xff0b1016);
 WebSettings s=web.getSettings();s.setJavaScriptEnabled(true);s.setAllowFileAccess(false);s.setAllowContentAccess(false);s.setBlockNetworkLoads(true);
 web.setWebChromeClient(new WebChromeClient());web.setWebViewClient(new WebViewClient(){public boolean shouldOverrideUrlLoading(WebView v,String url){return true;}});
 web.addJavascriptInterface(new Bridge(),"Pit");
 String style="";
 bars(prefs().getInt("sky",354));
 web.loadDataWithBaseURL("https://pitlane.invalid/",asset(language.equals("tr")?"index.html":language+".html").replace("/*LIST*/null",asset("languages.json")).replace("/*palette*/",style),"text/html","UTF-8",null);
 }catch(Throwable e){event("ERROR WEBVIEW_START");msg("Android System WebView bileşenini güncelleyin.");}
 }
 byte[] read(InputStream stream,int max)throws Exception{
 try(InputStream in=stream){ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] a=new byte[4096];int n;
 while((n=in.read(a))!=-1){if(out.size()+n>max)throw new IOException();out.write(a,0,n);}return out.toByteArray();}}
 android.net.Uri perfUri;
 byte[] current;
 android.content.SharedPreferences prefs(){return getSharedPreferences("pitlane",MODE_PRIVATE);}
 byte[] options(android.net.Uri u)throws Exception{
 byte[] a=read(getContentResolver().openInputStream(u),97);
 if(a.length<53||a.length>61||a.length==60||a.length==61&&a[60]!=9||a[28]!=78||a[29]!=50||a[30]!=79||a[31]!=80||a[32]!=a.length-33||a[37]<0||a[37]>1||a[51]<0||(a[51]>3&&a[51]!=10)||a[52]<0||a[52]>1||(a.length==61&&(a[59]<0||a[59]>1)))throw new IOException();
 return a;
 }
 void showPerf(){
 String key=perfUri.toString();boolean live=current.length==61;
 boolean enabled=live?current[59]==1:prefs().contains(key);
 web.evaluateJavascript("showPerf("+enabled+","+live+","+current[51]+","+current[52]+","+current[37]+")",null);
 }
 void writePerf(byte[] a)throws Exception{
 try(OutputStream out=getContentResolver().openOutputStream(perfUri,"wt")){out.write(a);}
 if(!java.util.Arrays.equals(a,options(perfUri)))throw new IOException();
 }
 void togglePerf(){togglePerf(false);}
 void togglePerf(boolean low){
 if(perfUri==null||current==null)return;
 String key=perfUri.toString();boolean live=current.length==61;
 String old=prefs().getString(key,null);
 byte[] next=current.clone();
 try{
 if(!java.util.Arrays.equals(current,options(perfUri))){msg("Dosya değişmiş. Tekrar seçin.");return;}
 if(live)next[59]=(byte)(1-next[59]);
 else if(old==null){
 if(!prefs().edit().putString(key,Base64.encodeToString(current,2)).commit())throw new IOException();
 next[37]=1;next[51]=0;next[52]=(byte)(low?0:1);if(next.length>57)next[57]=1;
 }else{
 byte[] saved=Base64.decode(old,2);
 for(int ix:new int[]{37,51,52,57})if(ix<next.length&&ix<saved.length)next[ix]=saved[ix];
 }
 try{writePerf(next);}catch(Exception err){
 try{writePerf(current);if(!live&&old==null)prefs().edit().remove(key).commit();msg("Yazılamadı. Önceki ayarlar geri yüklendi.");}
 catch(Exception fatal){event("ERROR OPTIONS_ROLLBACK");msg("Yazma başarısız. options.sav yedeğini geri yükleyin.");}return;}
 current=next;
 if(!live&&old!=null)prefs().edit().remove(key).commit();
 showPerf();event("OK PERFORMANCE_SAVE");msg("Kaydedildi. Oyunu yeniden başlatın.");
 }catch(Exception err){issue(err);msg("Ayarlar okunamadı. Dosyayı yeniden seçin.");}
 }

 Save session;
 byte[] waiting;
 android.net.Uri waitBin,metaUri;
 class Store extends PairWriter{
 final android.net.Uri[] ref;
 final String key;
 Store(android.net.Uri d,android.net.Uri m){
 ref=new android.net.Uri[]{d,m};
 key="backup:"+d.getAuthority()+":"+android.provider.DocumentsContract.getDocumentId(d)+(m==null?"":"/"+android.provider.DocumentsContract.getDocumentId(m));
 }
 byte[] readPart(int i)throws Exception{return ref[i]==null?null:read(getContentResolver().openInputStream(ref[i]),i==0?32768:65536);}
 void writePart(int i,byte[] data)throws Exception{
 try(OutputStream out=getContentResolver().openOutputStream(ref[i],"wt")){out.write(data);}
 }
 void backup(byte[][] pair)throws Exception{
 String val=Base64.encodeToString(pair[0],2)+":"+(pair[1]==null?"":Base64.encodeToString(pair[1],2));
 if(!prefs().edit().putString(key,val).commit())throw new IOException("Yedek alınamadı. Kayıt değiştirilmedi.");event("OK AUTO_BACKUP");
 }
 Save previous()throws Exception{
 String val=prefs().getString(key,null);
 if(val==null)throw new IOException("Bu kayıt için henüz yedek yok.");
 String[] a=val.split(":",-1);
 return new Save(Base64.decode(a[0],2),a[1].isEmpty()?null:Base64.decode(a[1],2));
 }
 }
 void showSave(final Save file,final Store store){
 if(onlyCars&&file.plain[2]!=77&&file.plain[2]!=83){
  event("INFO GARAGE_PROFILE_SKIPPED");
  folderHelp(loc("Bu dosya sürücü profilini içeriyor. Garajı bulmak için SAVEDATA klasörünü seç.","This is a driver profile. Select SAVEDATA to find your garage."),true);return;
 }
 if(onlyCars)event(file.plain[2]==83?"INFO ROUTE CAREER":"INFO ROUTE MYCARS");
 String data=Base64.encodeToString(file.plain,2);
 byte[] a=file.plain;
 String mode=file.encrypted?"MODE1 ":"PLAIN ";
 if(a[2]==83||a[2]==77){
 java.nio.ByteBuffer h=java.nio.ByteBuffer.wrap(a).order(java.nio.ByteOrder.LITTLE_ENDIAN);
 event("INFO "+mode+(a[2]==83?"N2SV":"N2MC")+" V"+h.getInt(4)+" N"+h.getInt(8)+" BYTES "+a.length);
 }else event("INFO "+mode+"N2PF BYTES "+a.length);
 String previousData="";
 if(file.plain[2]==83&&prefs().contains(store.key)){
 try{
 Save prior=store.previous();
 if(file.folder.equals(prior.folder)&&prior.plain[2]==83)previousData=Base64.encodeToString(prior.plain,2);
 }catch(Exception invalid){event("INFO NO_RACE_BACKUP");}
 }
 web.evaluateJavascript("acceptFile('"+data+"',false,"+file.encrypted+","+(file.sfo!=null)+",'"+previousData+"',"+onlyCars+","+org.json.JSONObject.quote(file.folder)+")",ok->{if("true".equals(ok)){event("OK OPEN "+(file.encrypted?"MODE1 ":"PLAIN ")+(file.plain[2]==83?"CAREER":file.plain[2]==77?"MYCARS":"PROFILE"));session=file;source=store.ref[0];metaUri=store.ref[1];}});
 }
 void openPair(Store store)throws Exception{
 byte[][] before=new byte[2][];
 for(int i=0;i<2;i++){
 try{before[i]=store.readPart(i);}catch(Exception e){event(i==0?"ERROR READ_BIN":"ERROR READ_SFO");throw e;}
 }
 event("INFO BIN "+before[0].length+" SFO "+(before[1]==null?0:before[1].length));
 try{showSave(new Save(before[0],before[1]),store);}
 catch(Exception ex){
 if(!prefs().contains(store.key))throw ex;
 new AlertDialog.Builder(this).setTitle(tr("Kayıt okunamadı")).setMessage(tr("Bu klasördeki dosyalar son otomatik yedekle değiştirilsin mi? PPSSPP kapalı olmalı.")).setPositiveButton(tr("Yedeği yükle"),(d,w)->{
 try{Save prev=store.previous();store.apply(before,new byte[][]{prev.raw,prev.sfo},true);showSave(prev,store);event("OK RECOVERY");msg("Yedek doğrulandı ve yüklendi.");}catch(Exception e){issue(e);msg("Yedek yüklenemedi. "+tr(String.valueOf(e.getMessage())));}
 }).setNegativeButton(tr("İptal"),null).show();
 }
 }
 void commitSave(String data,boolean restore){event(restore?"START RESTORE":"START SAVE");
 try{
 if(session==null||source==null)throw new IOException("Klasörü yeniden açın.");
 Store store=new Store(source,metaUri);
 Save next;
 if(restore){next=store.previous();if(!session.folder.equals(next.folder))throw new IOException("Yedek farklı bir profile ait.");}
 else{
 byte[][] pair=session.build(Base64.decode(data,2),false);
 next=new Save(pair[0],pair[1]);if(next.encrypted)event("OK MODE1_REENCRYPT");
 }
 store.apply(new byte[][]{session.raw,session.sfo},new byte[][]{next.raw,next.sfo},false);
 if(next.plain[2]==77){
  int oldCount=java.nio.ByteBuffer.wrap(session.plain).order(java.nio.ByteOrder.LITTLE_ENDIAN).getInt(8);
  int newCount=java.nio.ByteBuffer.wrap(next.plain).order(java.nio.ByteOrder.LITTLE_ENDIAN).getInt(8);
  event("OK MYCARS VERIFIED FROM "+oldCount+" TO "+newCount+" BYTES "+next.plain.length);
 }
 session=next;event(restore?"OK RESTORE_VERIFIED":"OK SAVE_VERIFIED");
 if(restore)showSave(next,store);
 else web.evaluateJavascript("savedDirect('"+Base64.encodeToString(next.plain,2)+"')",null);
 msg(restore?"Yedek geri yüklendi ve doğrulandı.":"Kaydedildi ve doğrulandı. Önceki kayıt yedeklendi.");
 }catch(Exception e){issue(e);
 String reason=e instanceof IOException&&e.getMessage()!=null?e.getMessage():loc("Kaydedilemedi. Klasör iznini kontrol edin.","Cannot save. Check folder permissions.");
 if(session!=null&&session.plain[2]==77)new AlertDialog.Builder(this).setTitle(loc("MYCARS kaydedilemedi","MYCARS save failed")).setMessage(reason).setPositiveButton("OK",null).show();else msg(reason);}

 }
 boolean onlyCars;
 void folder(android.net.Uri tree)throws Exception{
  scanFolder(tree,android.provider.DocumentsContract.getTreeDocumentId(tree),true);
 }
 void scanFolder(android.net.Uri tree,String root,boolean parent){
  final boolean cars=onlyCars;
  new Thread(()->{
   try{
    SaveFolders result=SaveFolders.scan(root,cars,id->{
     android.net.Uri children=android.provider.DocumentsContract.buildChildDocumentsUriUsingTree(tree,id);
     java.util.Map<String,String> entries=new java.util.LinkedHashMap<>();
     try(android.database.Cursor files=getContentResolver().query(children,new String[]{"document_id","_display_name"},null,null,null)){
      if(files==null)throw new IOException("DIRECTORY_QUERY");
      while(files.moveToNext()){
       String name=files.getString(1),doc=files.getString(0);
       if(name!=null&&doc!=null)entries.put(name,doc);
      }
     }
     return entries;
    });
    event(result.report());
    runOnUiThread(()->{
     if(isFinishing()||isDestroyed())return;
     if(parent&&!result.slots.isEmpty()){
      String[] names=result.slots.keySet().toArray(new String[0]);
      String auto=result.autoTarget(cars);
      if(auto!=null){event("INFO GARAGE_AUTO");scanFolder(tree,auto,false);return;}
      String[] labels=new String[names.length];
      for(int j=0;j<names.length;j++){
       String code=names[j];
       String type=code.contains("MYCARS")?loc("Araçlarım","My Cars"):code.contains("CAREER")?loc("Kariyer garajı","Career garage"):loc("Sürücü profili","Driver profile");
       labels[j]=type+" · "+code;
      }
      new AlertDialog.Builder(this).setTitle(loc("Kaydı seç","Select save")).setItems(labels,(d,i)->scanFolder(tree,result.slots.get(names[i]),false)).setNegativeButton(tr("İptal"),null).show();
      return;
     }
     if(result.bin==null){
      event("ERROR NO_DATA_BIN");
      String reason=result.sfo!=null?loc("PARAM.SFO var ama DATA.BIN bulunamadı. Bu klasörü değiştirmedim.","PARAM.SFO found without DATA.BIN. No changes made."):
       cars&&result.other>0?loc("Sadece profil kaydı bulundu.","Only a driver profile was found."):
       loc("Seçilen konumda uygun kayıt bulunamadı. PPSSPP’nin kullandığı PSP veya SAVEDATA klasörünü seç.","No matching save here. Select the PSP or SAVEDATA folder used by PPSSPP.");
      folderHelp(reason,cars);return;
     }
     try{
      if(cars&&root.toUpperCase(java.util.Locale.ROOT).matches(".*NFSU2VIEWPROFILE(IDX|[0-7]?)$")){
       folderHelp(loc("Bu klasörde garaj yok. Bir üstteki SAVEDATA klasörünü seç.","This folder has no garage. Select the parent SAVEDATA folder."),true);return;
      }
      android.net.Uri bin=android.provider.DocumentsContract.buildDocumentUriUsingTree(tree,result.bin);
      android.net.Uri sfo=result.sfo==null?null:android.provider.DocumentsContract.buildDocumentUriUsingTree(tree,result.sfo);
      openPair(new Store(bin,sfo));
     }catch(Exception ex){issue(ex);folderHelp(ex instanceof IOException&&ex.getMessage()!=null?ex.getMessage():loc("Kayıt okunamadı.","Cannot read save."),cars);}
    });
   }catch(Exception e){
    event("ERROR DIRECTORY_QUERY");
    runOnUiThread(()->{if(!isDestroyed()&&!isFinishing())folderHelp(loc("Klasör okunamadı. Dosya erişim iznini kontrol et.","Cannot list this folder. Check file access."),cars);});
   }
  },"Pitlane-Folders").start();
 }
 void folderHelp(String reason,boolean cars){
  String note=loc("PSP veya SAVEDATA klasörünü seç. Kariyer araçları CAREER içinde, ana menüden modifiye ettiğin araçlar MYCARS içinde saklanır.","Select PSP or SAVEDATA. CAREER holds career cars. MYCARS holds cars customized from the main menu.");
  new AlertDialog.Builder(this).setTitle(loc("Kayıt açılamadı","Could not open save")).setMessage(reason+"\n\n"+note)
    .setPositiveButton(loc("Klasör seç","Folder"),(d,w)->chooseSave(true,cars))
    .setNeutralButton("DATA.BIN",(d,w)->chooseSave(false,cars))
    .setNegativeButton(tr("İptal"),null).show();
 }
 void chooseSave(boolean folder,boolean cars){
  onlyCars=cars;
  try{Intent pick=folder?new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE):new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
   startActivityForResult(pick.addFlags(3),folder?5:1);}
  catch(Exception e){issue(e);msg(loc("Dosya seçici açılamadı.","File picker unavailable."));}
 }
 byte[] liveDelta,patchedSource;
 android.net.Uri inputSource;
 String loc(String tr,String en){return "tr".equals(language)?tr:en;}
 android.net.Uri child(android.net.Uri tree,String folder,String name)throws Exception{
 android.net.Uri list=android.provider.DocumentsContract.buildChildDocumentsUriUsingTree(tree,folder);
 try(android.database.Cursor c=getContentResolver().query(list,new String[]{"document_id","_display_name"},null,null,null)){
 if(c==null)throw new IOException();
 while(c.moveToNext())if(name.equalsIgnoreCase(c.getString(1)))return android.provider.DocumentsContract.buildDocumentUriUsingTree(tree,c.getString(0));
 }
 return null;
 }
 byte[] readIni(android.net.Uri file)throws Exception{return read(getContentResolver().openInputStream(file),524288);}
 void writeIni(android.net.Uri file,byte[] bytes)throws Exception{
 try(OutputStream out=getContentResolver().openOutputStream(file,"wt")){out.write(bytes);}
 if(!java.util.Arrays.equals(bytes,readIni(file)))throw new IOException();
 }
 String profileName(android.net.Uri u)throws Exception{
 try(android.database.Cursor c=getContentResolver().query(u,new String[]{"_display_name"},null,null,null)){
 if(c==null||!c.moveToFirst())throw new IOException();
 return c.getString(0);
 }}
 void openEmulator(){
 for(String pkg:new String[]{"org.ppsspp.ppsspp","org.ppsspp.ppssppgold"}){
 try{Intent launch=getPackageManager().getLaunchIntentForPackage(pkg);if(launch!=null){startActivity(launch);return;}}catch(Exception ignored){}
 }
 msg(loc("PPSSPP’yi telefonundan aç.","Open PPSSPP manually."));
 }
 void gameFolder(android.net.Uri tree){gameProfile(tree,null);}
 void gameProfile(android.net.Uri tree,android.net.Uri direct){gameProfile(tree,direct,false);}
 void gameProfile(android.net.Uri tree,android.net.Uri direct,boolean refresh){
 new Thread(()->{
 try{
 boolean single=direct!=null;
 String id=single?null:android.provider.DocumentsContract.getTreeDocumentId(tree);
 android.net.Uri sub=single?null:child(tree,id,"SYSTEM");
 String folder=sub==null?id:android.provider.DocumentsContract.getDocumentId(sub);
 android.net.Uri file=single?direct:child(tree,folder,GameIni.FILE);
 if(single&&!GameIni.FILE.equalsIgnoreCase(profileName(file))){
 event("ERROR PROFILE_NAME");runOnUiThread(()->msg(loc("Yalnızca NFSU20001_ppsspp.ini dosyasını seç.","Select NFSU20001_ppsspp.ini only.")));return;}
 if(file==null&&child(tree,folder,"ppsspp.ini")==null){
 runOnUiThread(()->msg(loc("PPSSPP klasörü tanınmadı. Tek dosya seçeneğini dene.","Use the single file option.")));return;}
 String doc=single&&android.provider.DocumentsContract.isDocumentUri(this,file)?android.provider.DocumentsContract.getDocumentId(file):"";
 String key=single?(doc.toLowerCase(java.util.Locale.ROOT).endsWith("/"+GameIni.FILE.toLowerCase(java.util.Locale.ROOT))?"ini215:"+file.getAuthority()+":"+doc.substring(0,doc.lastIndexOf('/')):"ini216:"+file):"ini215:"+tree.getAuthority()+":"+folder;
 byte[] before=file==null?new byte[0]:readIni(file);
 String backup=prefs().getString(key,null);
 boolean undo=backup!=null&&!refresh;
 boolean remove=undo&&backup.equals("NEW");
 if(file==null&&remove){prefs().edit().remove(key).commit();runOnUiThread(()->msg(loc("Profil zaten kaldırılmış.","Already removed.")));return;}
 byte[] after=undo?(remove?null:Base64.decode(backup,2)):GameIni.apply(before);
 String prompt=undo?(remove?loc("Pitlane’in oluşturduğu oyuna özel dosya silinecek. Daha sonra yaptığın oyun ayarları da silinir.","Remove the game profile created by Pitlane, including subsequent changes?"):loc("Önceki oyun ayarları geri yüklenecek. Sonradan yapılan değişiklikler kaybolur.","Restore previous game settings and replace subsequent edits?")):loc("1× PSP çözünürlüğü, 60 Hz, MSAA ve doku büyütme kapalı. Görüntü daha düşük çözünürlüklü olur. İlk yedek korunur.","1× PSP, 60 Hz, MSAA and texture upscaling off. Lower resolution. Original backup is retained.");
 runOnUiThread(()->{
 if(isFinishing()||isDestroyed())return;
 AlertDialog.Builder dialog=new AlertDialog.Builder(this);
 if(undo&&file!=null)dialog.setNeutralButton(loc("Güncelle","Update"),(d,w)->gameProfile(tree,direct,true));
 dialog.setTitle("OpenUG2 · PPSSPP").setMessage(GameIni.FILE+"\n\n"+(undo?loc("Güncelle ile ilk yedeği koruyarak yeni profili uygula. Geri al ile önceki duruma dön.\n\n","Update keeps the original backup. Restore reverts changes.\n\n"):"CPU → Auto (0)\n")+prompt+"\n\n"+loc("PPSSPP tamamen kapalı olmalı.","Close PPSSPP first.")).setNegativeButton(tr("İptal"),null).setPositiveButton(undo?loc("Geri al","Restore"):loc("Uygula","Apply"),(d,w)->new Thread(()->{
 android.net.Uri target=file;boolean changed=false;
 try{
 android.net.Uri latest=single?file:child(tree,folder,GameIni.FILE);
 if(!java.util.Objects.equals(latest,file)||file!=null&&!java.util.Arrays.equals(before,readIni(file)))throw new IOException();
 if(backup==null&&!prefs().edit().putString(key,file==null?"NEW":Base64.encodeToString(before,2)).commit())throw new IOException();
 if(remove){
 if(!android.provider.DocumentsContract.deleteDocument(getContentResolver(),file)||(!single&&child(tree,folder,GameIni.FILE)!=null))throw new IOException();
 }else{
 if(file==null){
 target=android.provider.DocumentsContract.createDocument(getContentResolver(),android.provider.DocumentsContract.buildDocumentUriUsingTree(tree,folder),"application/octet-stream",GameIni.FILE);
 if(target==null||!target.equals(child(tree,folder,GameIni.FILE)))throw new IOException();
 }
 changed=true;writeIni(target,after);
 }
 if(undo)prefs().edit().remove(key).commit();
 event(undo?"OK GAME_INI_RESTORE":"OK GAME_INI_APPLY");
 runOnUiThread(()->new AlertDialog.Builder(this).setTitle(undo?loc("Profil geri alındı","Profile restored"):loc("Profil uygulandı","Profile applied")).setMessage(loc("PPSSPP’yi yeniden açıp ISO’yu başlat. Bu işlem oyunun FPS sınırını değiştirmez.","Restart PPSSPP and launch the ISO. The game FPS cap stays unchanged.")).setPositiveButton(android.R.string.ok,null).show());
 }catch(Exception err){
 try{
 if(changed&&file!=null)writeIni(file,before);
 if(file==null&&target!=null&&!android.provider.DocumentsContract.deleteDocument(getContentResolver(),target))throw new IOException();
 if(backup==null)prefs().edit().remove(key).commit();
 }catch(Exception failure){event("ERROR GAME_INI_ROLLBACK");}
 event("ERROR GAME_INI_WRITE");runOnUiThread(()->msg(loc("Profil yazılamadı. PPSSPP içinden ayarlamayı dene.","Profile change not verified. Select the folder again.")));
 }
 },"Pitlane-Apply").start()).show();
 });
 }catch(Exception e){event("ERROR GAME_INI_READ");runOnUiThread(()->msg(loc("Profil okunamadı. PPSSPP içinden ayarlamayı dene.","Cannot read PSP/SYSTEM.")));}
 },"Pitlane-Profile").start();
 }
 void perfTool(int id){
 try{
 Intent intent;
 if(id==15)intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").addFlags(3);
 else if(id==16)intent=new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE,GameIni.FILE);
 else if(id==17){openEmulator();return;}
 else if(id==8||id==14)intent=new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(3);
 else if(id==10||id==12)intent=new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE,id==10?"options.sav":"main-pitlane.c");
 else if(id==13){liveDelta=LivePatch.unpack(read(getAssets().open("Pitlane-Live.patch"),16384));patchReady();return;}
 else if(id==9||id==11)intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").addFlags(1);
 else return;
 startActivityForResult(intent,id);
 }catch(Exception e){event("ERROR PERF_PICKER");msg("Dosya seçici açılamadı.");}
 }
 void patchReady(){
 event("OK PATCH_VERIFIED");
 new AlertDialog.Builder(this).setTitle("Pitlane Live · 120 Hz").setMessage(loc("Yama doğrulandı. OpenUG2 668a64f kaynak sürümünden psp-viewer/main.c dosyasını seç. Yamalı kopya ayrı kaydedilir. Oyuna eklemek için yeniden derleme gerekir. ISO değişmez.","Verified. Select psp-viewer/main.c from OpenUG2 668a64f to save a patched copy. Requires rebuilding. ISO stays unchanged.")).setPositiveButton("main.c →",(d,w)->perfTool(11)).setNegativeButton(tr("İptal"),null).show();
 }
 void useOptions(android.net.Uri uri){
 try{current=options(uri);event("OK OPTIONS_READ");perfUri=uri;showPerf();}
 catch(Exception e){issue(e);msg("Uyumlu bir OpenUG2 options.sav seçin.");}
 }
 void scanOptions(android.net.Uri tree,String id,String path,java.util.Map<String,android.net.Uri> found)throws Exception{
 android.net.Uri children=android.provider.DocumentsContract.buildChildDocumentsUriUsingTree(tree,id);
 java.util.Map<String,String> next=new java.util.LinkedHashMap<>();
 try(android.database.Cursor c=getContentResolver().query(children,new String[]{"document_id","_display_name","mime_type"},null,null,null)){
 if(c==null)throw new IOException();
 while(c.moveToNext()){
 String name=c.getString(1);if(name==null)continue;
 if("options.sav".equalsIgnoreCase(name))found.put(path+name,android.provider.DocumentsContract.buildDocumentUriUsingTree(tree,c.getString(0)));
 else if("vnd.android.document/directory".equals(c.getString(2))&&name.matches("(?i)PSP|SYSTEM|GAME|NFSU2VIEW")&&path.split("/").length<4&&next.size()<4)next.put(name,c.getString(0));
 }}
 for(String key:next.keySet())if((path.isEmpty()||path.equalsIgnoreCase("PSP/")&&key.matches("(?i)SYSTEM|GAME")||path.matches("(?i)(PSP/)?(SYSTEM|GAME)/")&&key.equalsIgnoreCase("NFSU2VIEW")))scanOptions(tree,next.get(key),path+key+"/",found);
 }
 void perfResult(int id,android.net.Uri uri){
 if(id==8||id==11)msg(loc("Dosyalar kontrol ediliyor…","Checking files…"));
 new Thread(()->{
 try{
 if(id==8){
 java.util.Map<String,android.net.Uri> files=new java.util.LinkedHashMap<>();
 scanOptions(uri,android.provider.DocumentsContract.getTreeDocumentId(uri),"",files);
 String[] labels=files.keySet().toArray(new String[0]);event("INFO OPTIONS_FOUND "+labels.length);
 runOnUiThread(()->{
 if(isFinishing()||isDestroyed())return;
 if(labels.length==0)new AlertDialog.Builder(this).setTitle("options.sav").setMessage(loc("Dosya bulunamadı. Oyunda bir video ayarını değiştirip menüden çık. Alternatif olarak PPSSPP kapalıyken ISO için PSP/SYSTEM/NFSU2VIEW içine standart 30 FPS ayar dosyası kaydedebilirsin. Mevcut bir dosyanın üzerine yazma.","No options.sav found. Change a video option and leave the menu, or save default settings in PSP/SYSTEM/NFSU2VIEW with PPSSPP closed. Do not overwrite existing files.")).setPositiveButton("+ options.sav",(d,w)->perfTool(10)).setNegativeButton(tr("İptal"),null).show();
 else if(labels.length==1)useOptions(files.get(labels[0]));
 else new AlertDialog.Builder(this).setTitle("ISO → SYSTEM · EBOOT → GAME").setItems(labels,(d,w)->useOptions(files.get(labels[w]))).show();
 });
 }else if(id==9){
 liveDelta=LivePatch.unpack(read(getContentResolver().openInputStream(uri),131072));
 runOnUiThread(()->{if(!isFinishing()&&!isDestroyed())patchReady();});
 }else if(id==11){
 patchedSource=LivePatch.apply(read(getContentResolver().openInputStream(uri),3000000),liveDelta);
 inputSource=uri;event("OK PATCH_BUILT");
 runOnUiThread(()->{if(!isFinishing()&&!isDestroyed())perfTool(12);});
 }else if(id==10||id==12){
 if(uri.equals(inputSource)||uri.equals(perfUri)||uri.equals(source)||uri.equals(metaUri))throw new IOException();
 byte[] bytes=id==10?LivePatch.defaults():patchedSource;if(bytes==null)throw new IOException();
 try(InputStream in=getContentResolver().openInputStream(uri)){if(in==null||in.read()!=-1)throw new IOException();}
 try(OutputStream out=getContentResolver().openOutputStream(uri,"wt")){out.write(bytes);}
 if(!java.util.Arrays.equals(bytes,read(getContentResolver().openInputStream(uri),bytes.length)))throw new IOException();
 event(id==10?"OK OPTIONS_CREATED":"OK PATCH_EXPORTED");
 runOnUiThread(()->{if(isFinishing()||isDestroyed())return;if(id==10)useOptions(uri);else msg(loc("Yamalı kaynak kopyası kaydedildi. Oyunu yeniden derlemen gerekiyor.","Patched copy saved. Rebuild required."));});
 }
 }catch(Exception e){
 event("ERROR PERF_TOOL "+id);
 runOnUiThread(()->msg(id==8?loc("PSP klasörüne erişilemedi. SYSTEM klasörünü seçmeyi dene.","Select the SYSTEM folder."):id==9?loc("Pitlane-Live.patch veya orijinal Pitlane-Live-120Hz.zip seç.","Select Pitlane-Live.patch or Pitlane-Live-120Hz.zip."):id==11?loc("Bu kaynak uyumsuz. ISO için üstteki PPSSPP profilini kullan.","Original main.c from 668a64f required."):loc("Yeni ve boş bir dosya seç. Kayıt doğrulanamadı.","Choose a new empty file. Save not verified.")));
 }finally{if(id==12)patchedSource=null;}
 },"Pitlane-Tools").start();
 }
 void bars(int h){
 int top=android.graphics.Color.HSVToColor(new float[]{h,.92f,.185f});
 getWindow().setStatusBarColor(top);getWindow().setNavigationBarColor(android.graphics.Color.HSVToColor(new float[]{h,.68f,.106f}));
 web.setBackgroundColor(top);
 }
 int namesTicket;
 void namesRead(android.net.Uri uri){
  final int ticket=namesTicket;
  new Thread(()->{
   String encoded="";
   try(java.io.InputStream in=getContentResolver().openInputStream(uri)){
    java.io.ByteArrayOutputStream out=new java.io.ByteArrayOutputStream();byte[] buf=new byte[8192];int n;
    while((n=in.read(buf))>0){if(out.size()+n>589840)throw new IOException();out.write(buf,0,n);}
    byte[] raw=out.toByteArray();if(RaceSource.magic(raw,"N2PN"))encoded=Base64.encodeToString(raw,2);
   }catch(Exception ignored){}
   final String js="importTitles("+ticket+",'"+encoded+"')";
   runOnUiThread(()->{if(!isDestroyed()&&ticket==visualTicket)web.evaluateJavascript(js,null);});
  },"ShopNames").start();
 }
 public class Bridge{
 @JavascriptInterface public String getTone(){return "["+prefs().getInt("sky",354)+","+prefs().getInt("accent",6)+"]";}
 @JavascriptInterface public void putTone(int sky,int accent){
 if(sky<0||sky>=360||accent<0||accent>=360)return;
 prefs().edit().putInt("sky",sky).putInt("accent",accent).apply();
 runOnUiThread(()->bars(sky));
 }
 @JavascriptInterface public void performanceTool(int id){if(id==8||id==9||id==13||id>=14&&id<=17)runOnUiThread(()->perfTool(id));}
 @JavascriptInterface public void diagnostic(String detail){if(detail!=null&&detail.matches("N2(SV|MC|PF) [A-Z0-9 .-]{1,74}"))event("ERROR "+detail);}
 @JavascriptInterface public String versionInfo(){try{return versions().toString();}catch(Exception e){return "{}";}}
 @JavascriptInterface public String logData(){return snapshot();}
 @JavascriptInterface public void exportLog(String ext,String data){runOnUiThread(()->exportEvents(ext,data));}
 @JavascriptInterface public void trace(int id){
 String[] events={"EDIT CAREER","EDIT GARAGE","EDIT RACES","EDIT PROFILE","EDIT UNDO","EDIT REDO","OK RACE_TABLE","ERROR RACE_TABLE","ERROR SAVE_VALIDATION","ERROR OUTPUT_VALIDATION","ERROR UI","EDIT WORLD_MAP","EDIT HIDDEN_RACES","INFO COMPATIBLE_LAYOUT","INFO READ_ONLY_LAYOUT","EDIT RESET_WINS","EDIT RESTORE_RANKS"};
 if(id>=0&&id<events.length)event(events[id]);
 }

 @JavascriptInterface public void language(final String code){
 if(code==null||codes==null||!codes.has(code))return;
 runOnUiThread(()->{if(!language.equals(code)){prefs().edit().putString("ui.language",code).apply();recreate();}});
 }
 @JavascriptInterface public void myCars(){
  runOnUiThread(()->new AlertDialog.Builder(Main.this).setTitle(loc("Garajı bul","Find garage"))
   .setMessage(loc("PPSSPP’yi kapat. PSP veya SAVEDATA klasörünü seç. Tek garaj varsa otomatik açılır. Birden fazla kayıt varsa seçebilirsin.","Close PPSSPP and select PSP or SAVEDATA. A single garage opens automatically. If several saves exist, choose one."))
   .setPositiveButton(loc("Klasör seç","Folder"),(d,w)->chooseSave(true,true))
   .setNeutralButton("DATA.BIN",(d,w)->chooseSave(false,true))
   .setNegativeButton(loc("İptal","Cancel"),null).show());
 }
 @JavascriptInterface public void tree(){runOnUiThread(()->{onlyCars=false;try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(3),5);}catch(Exception e){issue(e);msg("Klasör seçilemedi. Tek dosya açın.");}});}

 @JavascriptInterface public void optionsFile(){runOnUiThread(()->{try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addFlags(3).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),4);}catch(Exception e){issue(e);msg("Dosya seçici açılamadı.");}});}
 @JavascriptInterface public void lowMode(){runOnUiThread(()->{if(current!=null&&current.length!=61&&!prefs().contains(perfUri.toString()))togglePerf(true);});}
 @JavascriptInterface public void applyMode(){runOnUiThread(()->togglePerf());}

 @JavascriptInterface public void pick(final boolean map){runOnUiThread(new Runnable(){public void run(){onlyCars=false;try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addFlags(map?1:3).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"),map?3:1);}catch(Exception e){issue(e);msg("Dosya seçici açılamadı.");}}});}
 @JavascriptInterface public void save(final String data,final boolean backup){runOnUiThread(()->commitSave(data,backup));}
 @JavascriptInterface public void pickNames(int ticket){
  runOnUiThread(()->{
   namesTicket=ticket;
   try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").addFlags(1),32);}
   catch(Exception e){msg("N2PN · "+e.getClass().getSimpleName());}
  });
 }
 @JavascriptInterface public void visualPick(String model,int ticket){
  if(!model.matches("[a-zA-Z0-9_-]{1,15}"))return;
  runOnUiThread(()->{
   visualModel=model;visualTicket=ticket;
   try{ startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addFlags(1).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"),31); }
   catch(Exception e){msg("ISO · "+e.getClass().getSimpleName());}
  });
 }
 @JavascriptInterface public void reloadGarage(String model,int ticket){
  if(!model.matches("[a-zA-Z0-9_-]{1,15}"))return;
  runOnUiThread(()->{if(currentIso!=null){visualModel=model;visualTicket=ticket;visualRead(currentIso);}});
 }

 }
 android.net.Uri currentIso;
 String visualModel; int visualTicket;
 void visualRead(android.net.Uri uri){
  final String model=visualModel;final int ticket=visualTicket;final Save target=session;
  msg("tr".equals(language)?"Parça listesi okunuyor…":"Reading parts…");
  new Thread(()->{
   try(FileInputStream in=new android.os.ParcelFileDescriptor.AutoCloseInputStream(getContentResolver().openFileDescriptor(uri,"r"))){
    org.json.JSONObject json=new org.json.JSONObject();
    VisualSource source=new VisualSource(in.getChannel());
    for(java.util.Map.Entry<String,byte[]> item:source.catalog(model).entrySet())
     json.put(item.getKey(),Base64.encodeToString(item.getValue(),2));
    String call="visualLoad("+ticket+","+json.toString()+")";
    runOnUiThread(()->{if(!isDestroyed()&&session==target&&ticket==visualTicket){currentIso=uri;web.evaluateJavascript(call,null);}});
   }catch(Exception e){runOnUiThread(()->msg("tr".equals(language)?"Katalog okunamadı. OpenUG2 PSP ISO dosyasını seç.":"Cannot read catalog. Choose an OpenUG2 PSP ISO."));}
  },"VisualCatalog").start();
 }
 boolean readingRace;
 void importRaces(android.net.Uri uri){
 if(readingRace)return;
 readingRace=true;final Save target=session;
 msg(language.equals("tr")?"Yarış listesi okunuyor…":"ISO · career.n2cr …");
 new Thread(()->{
 try{
 android.os.ParcelFileDescriptor fd=getContentResolver().openFileDescriptor(uri,"r");
 if(fd==null)throw new FileNotFoundException();
 try(FileInputStream stream=new android.os.ParcelFileDescriptor.AutoCloseInputStream(fd)){
 RaceSource reader=new RaceSource(stream.getChannel());
 byte[] data=reader.read();
 if(data.length<12)throw new RaceSource.Problem("TRUNCATED");
 event("INFO "+(reader.iso?"ISO":"N2CR")+" V"+RaceSource.number(data,4)+" N"+RaceSource.number(data,8));
 String js="loadMap('"+Base64.encodeToString(data,2)+"',"+reader.iso+")";
 runOnUiThread(()->{if(!isDestroyed()&&!isFinishing()&&target==session&&target!=null)web.evaluateJavascript(js,null);});
 }
 }catch(Exception e){
 String reason=e instanceof RaceSource.Problem?((RaceSource.Problem)e).code:"READ";
 event("ERROR RACE_SOURCE "+reason);
 String notice="COMPRESSED".equals(reason)?"Sıkıştırılmış disk desteklenmiyor. OpenUG2 .iso dosyasını seç.":"MISSING".equals(reason)?"Bu diskte career.n2cr bulunamadı. PPSSPP’de açtığın OpenUG2 PSP ISO dosyasını seç.":"READ".equals(reason)?"Dosya okunamadı. ISO’yu telefonun yerel depolamasından seç.":"OpenUG2 ISO veya career.n2cr okunamadı. Dosyayı kontrol et.";
 runOnUiThread(()->{if(!isDestroyed())msg("tr".equals(language)?notice:"ISO · career.n2cr · "+reason);});
 }finally{runOnUiThread(()->readingRace=false);}
 },"Pitlane-Races").start();
 }
 protected void onActivityResult(int req,int result,Intent i){super.onActivityResult(req,result,i);if(result!=RESULT_OK||i==null||i.getData()==null){if(req==7)exportBody=null;if(req==12)patchedSource=null;event("CANCEL PICKER");return;}
 if(req==7){writeEvents(i.getData());return;}
 if(req>=1&&req<=6)event("START "+new String[]{"","OPEN_FILE","COPY","RACE_TABLE","OPTIONS","OPEN_FOLDER","OPEN_SFO"}[req]);
 android.net.Uri uri=i.getData();
 if(req==32){namesRead(uri);return;}
 if(req==31){visualRead(uri);return;}
 if(req==15){gameProfile(null,uri);return;}
 if(req==16){
 new Thread(()->{
 try{
 if(!GameIni.FILE.equalsIgnoreCase(profileName(uri))||readIni(uri).length!=0)throw new IOException();
 writeIni(uri,GameIni.apply(new byte[0]));event("OK PROFILE_EXPORT");
 runOnUiThread(()->msg(loc("Profil kaydedildi. PPSSPP yalnızca kendi PSP/SYSTEM konumundaki profili kullanır.","Saved. Only active in PPSSPP’s PSP/SYSTEM directory.")));
 }catch(Exception e){event("ERROR PROFILE_EXPORT");runOnUiThread(()->msg(loc("Boş bir dosya ve tam NFSU20001_ppsspp.ini adı gerekiyor. Mevcut profil için dosya seç düğmesini kullan.","Use the exact filename and an empty file. Open an existing profile separately.")));}
 },"ProfileExport").start();return;}
 if(req==14){gameFolder(uri);return;}
 if(req>=8&&req<=12){perfResult(req,uri);return;}
 if(req==4){useOptions(uri);return;}
 if(req==3){importRaces(uri);return;}
 try{if(req==5)folder(uri);
 else if(req==1){
 byte[] file=read(getContentResolver().openInputStream(uri),32768);
 if(Save.known(file))openPair(new Store(uri,null));
 else if(file.length>=36&&Save.known(Save.decrypt(file))){
 waiting=file;waitBin=uri;event("INFO MODE1_NEEDS_SFO");
 new AlertDialog.Builder(this).setTitle(tr("Şifreli kayıt bulundu")).setMessage(tr("Doğrulama ve yeniden şifreleme için aynı klasördeki PARAM.SFO dosyasını seçin.")).setPositiveButton(tr("PARAM.SFO seç"),(d,w)->{try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addFlags(3).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"),6);}catch(Exception e){issue(e);msg("Seçici açılamadı.");}}).setNegativeButton(tr("Vazgeç"),null).show();
 }else {event("ERROR UNSUPPORTED_SAVE");msg("Bu dosya desteklenen bir OpenUG2 kaydı değil. DATA.BIN seçin.");}
 }else if(req==6){if(waiting==null||waitBin==null||uri.equals(waitBin))throw new IOException("DATA.BIN ve PARAM.SFO dosyalarını yeniden seçin.");openPair(new Store(waitBin,uri));waiting=null;waitBin=null;}
 }catch(Exception e){issue(e);msg((req==5||req==6||req==1)&&e instanceof IOException&&e.getMessage()!=null?e.getMessage():req==3?"career.n2cr okunamadı.":req!=2?"Kayıt okunamadı. DATA.BIN ve PARAM.SFO dosyalarını kontrol edin.":"Yazılamadı. Farklı bir klasör deneyin.");}}
 public void onBackPressed(){if(web!=null)web.evaluateJavascript("back()",ok->{if(!"true".equals(ok))finish();});else finish();}
}
