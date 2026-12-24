from pathlib import Path
s=Path("java/Main.java").read_text()
codec=s[s.index('  if(op.equals("decode")'):s.index('  ContentResolver cr=')]
Path("out/Main.java").write_text('''package tr.pitlane.ugeditor;
import java.io.*;
import java.nio.*;
import java.util.*;
public class Main {
 static { System.loadLibrary("pitlane"); }
 native String send(String cmd,String arg);
 byte[] io(String op,String url,byte[] data)throws Exception {
'''+codec+'''
 if(op.equals("list"))return ("[[~DATA.BIN~,~"+url+"/DATA.BIN~,false]]").replace('~',(char)34).getBytes("UTF-8");
 if(op.equals("read"))return java.nio.file.Files.readAllBytes(java.nio.file.Paths.get(url));
 if(op.equals("write")){java.nio.file.Files.write(java.nio.file.Paths.get(url),data);return new byte[0];}
 throw new IOException("Unknown op");
 }
 public static void main(String[] args)throws Exception{
 if(!LanguageFilter.fold("TÜRKÇE İngilizce Fransızca zh_CN").equals("turkce ingilizce fransizca zh-cn"))throw new AssertionError();
 Main m=new Main();
 BufferedReader reader=new BufferedReader(new InputStreamReader(System.in));
 for(String line;(line=reader.readLine())!=null;){
 String[] v=line.split(" ",2);
 System.out.println(m.send(v[0],v.length==2?v[1]:""));
 }
 }
}''')
import subprocess,os,json,struct
subprocess.run(['java','-jar',os.environ['ECJ_JAR'],'-1.8','-proc:none','-d','out/mock','out/Main.java','java/Save.java','java/LanguageFilter.java'],check=True)
p=subprocess.Popen(['java','-Djava.library.path=target/debug','-cp','out/mock','tr.pitlane.ugeditor.Main'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def run(cmd):
 p.stdin.write(cmd+'\n');p.stdin.flush()
 result=json.loads(p.stdout.readline())
 assert 'rows' in result and (cmd.startswith('language ') or cmd=="cars:apply" or cmd.startswith("remove_car:") or result['info'] in ('','Kaydedildi ve doğrulandı','Saved and verified')),(cmd,result.get('info'))
 return result
def find(ui,label):return next(row for row in ui['rows'] if row[1]==label)
run("start out")
langs=run('languages')['intent']
assert len(langs[4])==249
run("language de")
assert 'Deutsch' in run("start out")['langButton']
assert run("languages")["intent"][4][0][0]=="de"
run("language tr")
assert run('page:settings')['rows'][0][2]=='languages'
assert run("glass")["look"]["glass"]
assert run("material 2")["look"]["material"]==2
assert not run("optics")["look"]["optics"]
assert run("optics")["look"]["optics"]
assert run("start out")["look"]["material"]==2
run("theme 9")
assert run("accenthex #ffffff")["look"]["ink"]==-16777216
assert run("start out")["look"]["glass"]
assert not run("resetlook")["look"]["glass"]
run("back")
ui=run("demo:garage")
assert [x[0] for x in find(ui,"Randomizer")[4]]==[1,2,3,4]
assert len([r for r in run("randomize 4")["rows"] if r[0]=="check"])>0
run("v4:all")
assert run("v4:apply")["intent"][1]=="random_selected"
run("v4:cancel")
assert [v[0] for v in find(ui,"Gövde seti")[4]]==[0,1,3]
assert 'showcodes' not in json.dumps(ui)
assert [v[1] for v in find(ui,"Gövde seti")[4]]==["Stok","SNYPER *","WOLFPACK *"]
run("kit 3")
run("cat 1")
run("field:0 4")
run("undo")
run("redo")
for i in range(10):run('cat '+str(i))
run("demo:career")
view=run("tab:2")
assert [x[2] for x in view['rows'] if x[0]=='fold']==['stage:expand','hidden:expand']
assert not any(x[0]=='check' for x in view['rows'])
run("stage:expand")
run("stage:all")
run("stage:win")
run("hidden:expand")
run("hidden:all")
run("hidden:win")
run("undo")
run("redo")
a=bytearray(192)
struct.pack_into('<4sIIII',a,0,b'N2MC',1,1,118,34)
a[24:30]=b'PEUGOT'
a[53]=5;a[172]=1
h=2166136261
for x in a[24:]:h=((h^x)*16777619)&0xffffffff
struct.pack_into('<I',a,20,h)
f=Path('out/mock.bin');f.write_bytes(a)
run('result:file out/mock.bin')
assert run("glass")["look"]["glass"]
def pick_cars(*ids):
 view=run("cars:open")
 assert not view["bottom"][1][3]
 for i in ids:
  view=run("cars:"+str(i))
 assert view["bottom"][1][3]
 view=run(view["bottom"][1][1])
 assert "eklendi" in view["info"],view["info"]
 assert any(r[2]=="slot" and len(r[4])==1+len(ids) for r in view["rows"] if len(r)>4)
 assert view["bottom"][-1][3]
def remove_test(path,reopen,career):
 before=path.read_bytes()
 run("tab:1")
 run("slot 1")
 question=run("ask_remove")["intent"]
 assert question[:2]==["confirm","remove_car:1"]
 assert path.read_bytes()==before
 def count_slots(ui):
  return len(next(r for r in ui["rows"] if len(r)>4 and r[2]=="slot")[4])
 assert count_slots(run(question[1]))==2
 assert count_slots(run("undo"))==3
 assert count_slots(run("redo"))==2
 assert path.read_bytes()==before
 run("save")
 if career:
  assert path.read_bytes()[776:779]==bytes([2,254,4])
 else:
  assert len(path.read_bytes())==360
 run(reopen)
 assert count_slots(run("tab:1"))==2
 run("restore")
 assert path.read_bytes()==before
 print("Removal confirm, undo, redo, save, reopen and restore PASS",path)
pick_cars(1,2)
assert f.read_bytes()==a
run("save")
assert len(f.read_bytes())==528 and f.read_bytes()[192:197]==b'FOCUS' and f.read_bytes()[360:367]==b'COROLLA'
assert 'Ford Focus' in str(run('result:file out/mock.bin'))
run("restore")
assert f.read_bytes()==a
print('MYCARS picker save/reopen/restore PASS')
pick_cars(1,2)
run('save')
remove_test(f,'result:file out/mock.bin',False)
f.write_bytes(a)
run('result:file out/mock.bin')
run('kit 3')
run('save')
d=f.read_bytes()
assert d[45]==d[142]==d[143]==3
run('add 1')
run('save')
assert len(f.read_bytes())==360
run('restore')
assert f.read_bytes()==d
run('restore')
assert len(f.read_bytes())==360
career=bytearray(1858)
career[0:4]=b'N2SV'
career[4]=17
career[8]=5
for offset,value in [(536,2),(537,1),(692,1),(776,2),(553,5),(797,5),(672,1),(1388,1)]:
 career[offset]=value
career[777:781]=b'\xfe'*4
struct.pack_into('<II',career,12,45000,2500)
struct.pack_into('<5H',career,1844,0xc000,0xc001,0xc002,0xc003,0xc103)
h=2166136261
for x in career[12:1854]:h=((h^x)*16777619)&0xffffffff
struct.pack_into('<I',career,1854,h)
file=Path("out/career.bin")
file.write_bytes(career)
ui=run("result:file out/career.bin")
for amount in [100000,1000000,99999999]:
 cmd="cash:"+str(amount)
 assert cmd in json.dumps(ui)
 ui=run(cmd)
 assert find(ui,'Para')[3]==str(amount)
 assert file.read_bytes()==career
 assert find(run("undo"),'Para')[3]=="45000"
 assert find(run("redo"),'Para')[3]==str(amount)
 run("save")
 data=file.read_bytes()
 assert struct.unpack_from('<I',data,12)[0]==amount
 assert data[:12]==career[:12] and data[16:-4]==career[16:-4]
 assert find(run("result:file out/career.bin"),'Para')[3]==str(amount)
 run('restore')
 assert file.read_bytes()==career
 ui=run("result:file out/career.bin")
print("Cash presets and career file round trip PASS")

folder=Path("out/NFSU2VIEWCAREER")
folder.mkdir(exist_ok=True)
extended=career[:1844]+bytes(range(64))+career[1844:]
extended[4]=19
h=2166136261
for x in extended[12:-4]:h=((h^x)*16777619)&0xffffffff
struct.pack_into("<I",extended,len(extended)-4,h)
target=folder/"DATA.BIN"
target.write_bytes(extended)
run("pick:folder")
assert find(run("result:folder "+str(folder)),"Para")[3]=="45000"
run("cash:100000")
run("save")
assert target.read_bytes()[16:-4]==extended[16:-4]
assert find(run("result:folder "+str(folder)),"Para")[3]=="100000"
run("restore")
assert target.read_bytes()==extended
print("Folder v19 PASS")
pick_cars(3,4)
assert target.read_bytes()==extended
run("save")
assert target.read_bytes()[777:779]==bytes([3,4])
run("result:folder "+str(folder))
assert "Nissan 240SX" in str(run("tab:1"))
run("restore")
assert target.read_bytes()==extended
print("Career picker save/reopen/restore PASS")
pick_cars(3,4)
run("save")
remove_test(target,"result:folder "+str(folder),True)
target.write_bytes(extended)
run("result:folder "+str(folder))
run("tab:1")
run("randomize 4")
run("v4:0")
assert run("v4:apply")["intent"][1]=="random_selected"
def recovery_cmd(cmd):
 p.stdin.write(cmd+'\n');p.stdin.flush()
 r=json.loads(p.stdout.readline())
 assert 'rows' in r
 return r
assert recovery_cmd("random_selected")["info"].startswith("V4")
assert target.read_bytes()==extended
run("save")
assert target.read_bytes()!=extended
view=run("result:folder "+str(folder))
assert "ask_garage_revert" in json.dumps(view)
assert run("ask_garage_revert")["intent"][1]=="garage_revert"
assert "geri yüklendi" in recovery_cmd("garage_revert")["info"]
assert target.read_bytes()==extended
print("V4 selected slot and recovery JNI PASS")
print('JNI PASS')
p.terminate()
subprocess.run(['java','-jar',os.environ['ECJ_JAR'],'-1.8','-proc:none','-d','out/mock','qa/GlassTest.java'],check=True)
subprocess.run(['java','-ea','-Djava.library.path=target/debug','-cp','out/mock','tr.pitlane.ugeditor.Glass'],check=True)
subprocess.run(['java','-jar',os.environ['ECJ_JAR'],'-1.8','-proc:none','-d','out/mock','qa/OpticsTest.java'],check=True)
subprocess.run(['java','-ea','-Djava.library.path=target/debug','-cp','out/mock','tr.pitlane.ugeditor.Optics'],check=True)
