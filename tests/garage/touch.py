from playwright.sync_api import sync_playwright
from pathlib import Path
with sync_playwright() as w:
 b=w.chromium.launch(executable_path=str(Path('chrome').resolve()),args=['--no-sandbox'])
 p=b.new_page(has_touch=True,viewport={'width':360,'height':780})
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
 for width,height in [(360,780),(320,640),(393,852)]:
  p.set_viewport_size(dict(width=width,height=height))
  load(raw)
  for i in [0,1,2,3,0]:
   p.locator('nav button').nth(i).tap(timeout=2500)
   assert p.evaluate('tab')==i
   assert 'v17' not in p.locator('body').inner_text()
   if width==360 and i==0:p.screenshot(path="screen12.png")
   p.evaluate('window.scrollTo(0,document.body.scrollHeight)')
   assert p.evaluate("""()=>document.documentElement.scrollWidth<=innerWidth&&[...document.querySelectorAll("nav button,footer button")].every(el=>{let r=el.getBoundingClientRect();return r.height>=48&&r.width>=48&&[.15,.5,.85].every(x=>document.elementFromPoint(r.left+x*r.width,r.top+r.height/2)===el)})""")
  print(width,'PASS')
