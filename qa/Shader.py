# Run after Smoke.py with skia-python and numpy installed.
import skia as sk
import numpy as np
from pathlib import Path
pixels=np.fromfile('out/backdrop',dtype=np.uint8).reshape(480,240,4)
image=sk.Image.fromarray(pixels,colorType=sk.ColorType.kBGRA_8888_ColorType)
def render(profile,pressure,thickness=18):
    effect=sk.RuntimeEffect.MakeForShader(Path(f'out/lens{profile}').read_text())
    b=sk.RuntimeShaderBuilder(effect)
    b.setChild("scene",image.makeShader(sk.SamplingOptions(sk.FilterMode.kLinear)))
    b.setUniform("lens",sk.V4(100,25,25,18))
    b.setUniform("viewport",sk.V4(120,60,1,1))
    b.setUniform("contact",sk.V4(48,1,pressure,thickness))
    b.setUniform("stretch",sk.V2(1,1))
    surface=sk.Surface(200,50)
    c=surface.getCanvas()
    c.translate(100,25)
    c.drawRoundRect(sk.Rect.MakeXYWH(-100,-25,200,50),25,25,sk.Paint(Shader=b.makeShader()))
    return surface.makeImageSnapshot().toarray()[:,:,:3].astype(int)
for mode in range(3):
    static=render(mode,0)
    plain=render(mode,0,0)
    pressed=render(mode,1)
    shifted=np.count_nonzero(np.any(static!=plain,axis=2))
    touched=np.count_nonzero(np.any(static!=pressed,axis=2))
    print(mode,shifted,touched)
    assert shifted>500 and touched>500
    assert (static[25,100]==plain[25,100]).all()
