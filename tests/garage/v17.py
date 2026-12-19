from playwright.sync_api import sync_playwright
from pathlib import Path
with sync_playwright() as w:
 b=w.chromium.launch(executable_path=str(Path('chrome').resolve()),args=['--no-sandbox'])
 p=b.new_page(viewport={'width':360,'height':780})
 p.on('pageerror',lambda e:print(e))
 p.on('dialog',lambda d:(print('dialog',d.message),d.accept()))
 p.goto(Path('app/assets/index.html').resolve().as_uri())
 import base64
 import struct
 a=bytearray(2346)
 struct.pack_into('<4sII',a,0,b'N2SV',17,249)
 a[536]=2;a[537]=1;a[540]=a[784]=36;a[553]=a[797]=5;a[672]=a[1388]=1;a[692]=1
 a[776:781]=bytes([2,254,254,254,254])
 for i in range(249):struct.pack_into('<H',a,1844+i*2,0xc000+i)
 h=2166136261
 for x in a[12:2342]:h=((h^x)*16777619)&0xffffffff
 struct.pack_into('<I',a,2342,h)
 raw=bytes(a)
 def load(data):
  assert p.evaluate("x=>acceptFile(x,false,true,true,'',true,'NFSU2VIEWCAREER')",base64.b64encode(data).decode())
 def dump():
  return base64.b64decode(p.evaluate('encoded(output())'))
 load(raw)
 p.set_default_timeout(2500)
 print(p.evaluate('[v,n,career17,slot,tab,visualModel(),b[537]]'))
 print(p.locator('nav').inner_text())
 assert p.locator('nav .selected').inner_text()=='Garaj'
 assert dump()==raw
 assert p.locator('.vgrid button').count()==9
 for i in range(9):
  p.locator('.vgrid button').nth(i).click()
  assert p.evaluate("document.documentElement.scrollWidth<=360")
 p.locator('.vgrid button').nth(2).click()
 p.locator('.vshop select').first.select_option(value='12')
 after=dump()
 print("paint", [i for i,(x,y) in enumerate(zip(raw,after)) if x!=y])
 assert after[540]==after[784]==12
 assert all(i in [540,784] or i>=2342 for i,(x,y) in enumerate(zip(raw,after)) if x!=y)
 p.evaluate('undo(false)');assert dump()==raw
 p.locator('#careerChoice').select_option(value='25')
 p.locator('[onclick="install17(false)"]').click()
 assert p.evaluate("slot===1&&visualModel()==='SKYLINE'&&b[777]===25&&b[537]===2")
 p.evaluate('pack(1408,3)')
 after=dump()
 assert after[1408:1417]==bytes([3]*9)
 p.locator('[onclick="install17(true)"]').click()
 after=dump()
 print("full",after[776:782],after[537])
 assert after[537]==5 and raw[540:692]==after[540:692] and raw[12:537]==after[12:537] and raw[1544:2342]==after[1544:2342]
 assert raw[692:777]==after[692:777]
 p.evaluate('undo(false);undo(false);undo(false)');assert dump()==raw
 load(after)
 assert p.evaluate('career17&&tab===1')

 assert p.evaluate('''()=>{b[1700]^=1;try{output();return false}catch(_){return true}}''')
 assert p.evaluate("()=>{let a=orig.slice();a[784]^=1;put(a,2342,hash(a,12,2342),4);acceptFile(encoded(a),false);return !career17&&tab===0}")
 print('PASS')
