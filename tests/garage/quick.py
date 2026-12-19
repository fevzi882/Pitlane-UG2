from playwright.sync_api import sync_playwright
from pathlib import Path
with sync_playwright() as w:
 browser=w.chromium.launch(executable_path=str(Path('chrome').resolve()),args=['--no-sandbox'])
 p=browser.new_page(has_touch=True)
 p.set_default_timeout(2500)
 for lang,width in [('index',320),('index',360),('en',390),('ar',360)]:
  p.set_viewport_size({'width':width,'height':780})
  p.goto(Path('app/assets/'+lang+'.html').resolve().as_uri())
  p.evaluate('window.Pit={myCars:()=>window.findCalled=true}')
  tiles=p.locator('.actions button')
  assert tiles.count()==6 and tiles.locator('svg').count()==6
  assert p.evaluate("""()=>{let a=[...document.querySelectorAll('.actions button')];return new Set(a.map(e=>e.offsetTop)).size===2&&a.every(e=>{let r=e.getBoundingClientRect();return r.height>=48&&r.width>=48&&document.elementFromPoint(r.x+r.width/2,r.y+r.height/2).closest('button')===e&&e.scrollWidth<=e.clientWidth})}""")
  if width==360 and lang=='index':p.screenshot(path='quick13.png')
  tiles.nth(4).tap()
  assert p.evaluate('window.findCalled')
  tiles.nth(5).tap()
  assert p.evaluate("kind==='N2MC'&&demo")
  print(lang,width,'OK')
