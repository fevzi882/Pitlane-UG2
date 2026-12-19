// A shared, opaque background texture. The root and the refraction shader use
// the same image, so neither needs to capture or read back the view tree.
use jni::{
    objects::{JClass, JFloatArray},
    sys::{jintArray, jstring},
    JNIEnv,
};
const PROGRAM: &str = include_str!("lens.agsl");
const WIDTH: usize = 240;
const HEIGHT: usize = 480;
#[derive(Clone, Copy)]
struct Rgb {
    red: f32,
    green: f32,
    blue: f32,
}
impl Rgb {
    fn unpack(pixel: i32) -> Self {
        Self {
            red: ((pixel >> 16) & 255) as f32,
            green: ((pixel >> 8) & 255) as f32,
            blue: (pixel & 255) as f32,
        }
    }
    fn pixel(self) -> i32 {
        let to_byte = |value: f32| value.round().clamp(0., 255.) as u32;
        (0xff000000 | (to_byte(self.red) << 16) | (to_byte(self.green) << 8) | to_byte(self.blue))
            as i32
    }
    fn mix(&self, other: Self, t: f32) -> Self {
        let blend = |a: f32, b: f32| a + t * (b - a);
        Self {
            red: blend(self.red, other.red),
            green: blend(self.green, other.green),
            blue: blend(self.blue, other.blue),
        }
    }
    fn illuminate(&self, intensity: f32) -> Self {
        Self {
            red: self.red * intensity,
            green: self.green * intensity,
            blue: self.blue * intensity,
        }
    }
}

struct Palette {
    sky: Rgb,
    middle: Rgb,
    floor: Rgb,
    glow: Rgb,
}
impl Palette {
    fn new(sky: i32, middle: i32, floor: i32, glow: i32) -> Self {
        Self {
            sky: Rgb::unpack(sky),
            middle: Rgb::unpack(middle),
            floor: Rgb::unpack(floor),
            glow: Rgb::unpack(glow),
        }
    }
    fn base(&self, y: f32) -> Rgb {
        let t = y * 2.;
        if t < 1. {
            self.sky.mix(self.middle, t * (2. - t))
        } else {
            self.middle.mix(self.floor, (t - 1.) * (t - 1.))
        }
    }
}

// A smooth band with a narrow bright contour makes changes in orientation
// visible through the bevel. Evaluate each curve just once per image column.
struct Ribbon {
    center: f32,
    width: f32,
    strength: f32,
    direction: f32,
}
impl Ribbon {
    fn light(&self, y: f32) -> f32 {
        let distance = (y - self.center) * self.direction;
        let v = distance / self.width;
        if v.abs() > 5. {
            return 0.;
        }
        let thin = v * 14.;
        let line = 0.48 / (1. + thin * thin);
        let offset = if v > 0. { v * 2. } else { v * 6. };
        let diffused = 0.44 / (1. + offset * offset);
        self.strength * (line + diffused)
    }
}
struct Column {
    x: f32,
    bands: [Ribbon; 4],
}
impl Column {
    fn new(x: f32) -> Self {
        let a = (x * 3.55 + 0.32).cos();
        let b = (x * 4.2 - 1.5).sin();
        Self {
            x,
            bands: [
                Ribbon {
                    center: 0.14 + a * 0.085,
                    width: 0.075,
                    strength: 0.39,
                    direction: 1.,
                },
                Ribbon {
                    center: 0.33 + b * 0.09,
                    width: 0.058,
                    strength: 0.22,
                    direction: -1.,
                },
                Ribbon {
                    center: 0.69 - a * 0.11,
                    width: 0.085,
                    strength: 0.32,
                    direction: 1.,
                },
                Ribbon {
                    center: 0.91 + b * 0.054,
                    width: 0.067,
                    strength: 0.42,
                    direction: -1.,
                },
            ],
        }
    }
    fn pixel(&self, palette: &Palette, base: Rgb, y: f32) -> i32 {
        let dx = self.x - 0.86;
        let dy = (y - 0.29) * 2.;
        let haze = 0.18 / (1. + 8. * (dx * dx + dy * dy));
        let contour = self.bands.iter().fold(0., |sum, b| sum + b.light(y));
        let light = palette.glow.mix(
            Rgb {
                red: 224.,
                green: 244.,
                blue: 255.,
            },
            0.22,
        );
        let glow = base.mix(light, (haze + contour).min(0.55));
        let vignette = 1. - 0.12 * (self.x * 2. - 1.).powi(2);
        glow.illuminate(vignette).pixel()
    }
}
fn backdrop(palette: Palette) -> Vec<i32> {
    let columns: Vec<_> = (0..WIDTH)
        .map(|i| Column::new((i as f32 + 0.5) / WIDTH as f32))
        .collect();
    let mut pixels = Vec::with_capacity(WIDTH * HEIGHT);
    for row in 0..HEIGHT {
        let y = (row as f32 + 0.5) / HEIGHT as f32;
        let base = palette.base(y);
        for column in &columns {
            pixels.push(column.pixel(&palette, base, y));
        }
    }
    pixels
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Optics_program(
    env: JNIEnv,
    _: JClass,
    profile: i32,
) -> jstring {
    let source = Material::parse(profile as usize)
        .unwrap_or_default()
        .shader();
    env.new_string(source)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Optics_backdrop(
    env: JNIEnv,
    _: JClass,
    sky: i32,
    middle: i32,
    floor: i32,
    glow: i32,
) -> jintArray {
    let pixels = backdrop(Palette::new(sky, middle, floor, glow));
    let Ok(array) = env.new_int_array(pixels.len() as i32) else {
        return std::ptr::null_mut();
    };
    if env.set_int_array_region(&array, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

// Observe consecutive redraws, ignoring pauses between gestures. Never
// schedule a frame to measure performance. Slow frames first limit shading
// to the pressed lens, then switch the session back to ordinary glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quality {
    Full,
    Interactive,
    Lite,
}
impl Quality {
    fn number(self) -> f32 {
        match self {
            Self::Full => 0.,
            Self::Interactive => 1.,
            Self::Lite => 2.,
        }
    }
    fn from_number(n: f32) -> Self {
        if n >= 2. {
            Self::Lite
        } else if n >= 1. {
            Self::Interactive
        } else {
            Self::Full
        }
    }
    fn reduce(self) -> Self {
        match self {
            Self::Full => Self::Interactive,
            Self::Interactive | Self::Lite => Self::Lite,
        }
    }
}
#[derive(Debug)]
struct FrameWindow {
    quality: Quality,
    samples: u32,
    slow: u32,
    cost: f32,
}
impl FrameWindow {
    fn reset(&mut self) {
        self.samples = 0;
        self.slow = 0;
        self.cost = 0.;
    }
    fn observe(&mut self, millis: f32) {
        if self.quality == Quality::Lite || millis < 3. {
            return;
        }
        if millis > 100. || !millis.is_finite() {
            self.reset();
            return;
        }
        self.samples += 1;
        self.cost += millis;
        if millis > 23. {
            self.slow += 1;
        }
        if self.samples >= 12 {
            let mean = self.cost / self.samples as f32;
            if self.slow >= 5 && mean > 21. {
                self.quality = self.quality.reduce();
            }
            self.reset();
        }
    }
    fn read(state: &[f32; 4]) -> Self {
        Self {
            quality: Quality::from_number(state[0]),
            samples: state[1].clamp(0., 12.) as u32,
            slow: state[2].clamp(0., 12.) as u32,
            cost: state[3],
        }
    }
    fn store(&self) -> [f32; 4] {
        [
            self.quality.number(),
            self.samples as f32,
            self.slow as f32,
            self.cost,
        ]
    }
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Optics_sample(
    env: JNIEnv,
    _: JClass,
    buffer: JFloatArray,
    millis: f32,
) {
    let mut data = [0.; 4];
    if env.get_float_array_region(&buffer, 0, &mut data).is_err() {
        return;
    }
    let mut frames = FrameWindow::read(&data);
    frames.observe(millis);
    let _ = env.set_float_array_region(&buffer, 0, &frames.store());
}

// Profiles tune the lens curvature without increasing texture fetches.
// Thickness is measured in multiples of the rounded bevel's width.
#[derive(Clone, Copy, Default)]
pub enum Material {
    Soft,
    #[default]
    Balanced,
    Strong,
}
struct Calibration {
    index: f32,
    thickness: f32,
    edge_angle: f32,
    pressure_gain: f32,
    contact_slope: f32,
}
impl Material {
    pub fn parse(value: usize) -> Option<Self> {
        match value {
            0 => Some(Self::Soft),
            1 => Some(Self::Balanced),
            2 => Some(Self::Strong),
            _ => None,
        }
    }
    pub fn id(self) -> usize {
        match self {
            Self::Soft => 0,
            Self::Balanced => 1,
            Self::Strong => 2,
        }
    }
    fn calibration(self) -> Calibration {
        match self {
            Self::Soft => Calibration {
                index: 1.33,
                thickness: 0.84,
                edge_angle: 59.,
                pressure_gain: 0.6,
                contact_slope: 0.10,
            },
            Self::Balanced => Calibration {
                index: 1.47,
                thickness: 1.22,
                edge_angle: 67.,
                pressure_gain: 1.,
                contact_slope: 0.13,
            },
            Self::Strong => Calibration {
                index: 1.57,
                thickness: 1.65,
                edge_angle: 71.,
                pressure_gain: 1.2,
                contact_slope: 0.17,
            },
        }
    }
    fn shader(self) -> String {
        let params = self.calibration();
        let incident = 1. / params.index;
        let inclination = params.edge_angle.to_radians().sin();
        let constants = [
            ("IOR_RATIO", incident),
            ("RIM_SLOPE", inclination),
            ("TOUCH_SLOPE", params.contact_slope),
            ("BASE_DEPTH", params.thickness),
            ("PRESS_GAIN", params.pressure_gain),
        ];
        let mut source = PROGRAM.to_string();
        for (key, value) in constants {
            source = source.replace(key, &format!("{value:.7}"));
        }
        source
    }
}

struct Labels {
    mode: &'static str,
    automatic: &'static str,
    lite: &'static str,
    intensity: &'static str,
    profiles: [&'static str; 3],
    explanation: &'static str,
}
impl Labels {
    fn new(lang: &str) -> Self {
        match lang{
            "tr"=>Self{
                mode:"Optik kırılma",
                automatic:"Otomatik",
                lite:"Hafif",
                intensity:"Kırılma şiddeti",
                profiles:["Yumuşak","Dengeli","Belirgin"],
                explanation:"Android 13 ve üstünde otomatik mod GPU kullanır. Kareler gecikirse efekt hafifler. Hafif modda kırılma kapanır.",
            },
            "fr"=>Self{
                mode:"Réfraction",
                automatic:"Auto",
                lite:"Léger",
                intensity:"Intensité",
                profiles:["Douce","Équilibrée","Forte"],
                explanation:"Sur Android 13 ou plus récent, le mode automatique utilise le GPU. Le mode léger désactive la réfraction.",
            },
            "de"=>Self{
                mode:"Lichtbrechung",
                automatic:"Automatisch",
                lite:"Leicht",
                intensity:"Stärke",
                profiles:["Sanft","Ausgewogen","Stark"],
                explanation:"Ab Android 13 nutzt die Automatik die GPU. Im leichten Modus ist die Lichtbrechung aus.",
            },
            "es"=>Self{
                mode:"Refracción",
                automatic:"Automático",
                lite:"Ligero",
                intensity:"Intensidad",
                profiles:["Suave","Equilibrada","Intensa"],
                explanation:"En Android 13 o posterior, el modo automático usa la GPU. El modo ligero desactiva la refracción.",
            },
            "ru"=>Self{
                mode:"Преломление",
                automatic:"Авто",
                lite:"Лёгкий",
                intensity:"Интенсивность",
                profiles:["Мягкая","Средняя","Сильная"],
                explanation:"На Android 13 и новее авторежим использует GPU. В лёгком режиме преломление отключено.",
            },
            "ja"=>Self{
                mode:"光の屈折",
                automatic:"自動",
                lite:"軽量",
                intensity:"屈折の強さ",
                profiles:["弱","標準","強"],
                explanation:"Android 13 以降では自動モードで GPU を使用します。軽量モードでは屈折を無効にします。",
            },
            "it"=>Self{
                mode:"Rifrazione",
                automatic:"Auto",
                lite:"Leggera",
                intensity:"Intensità",
                profiles:["Delicata","Bilanciata","Forte"],
                explanation:"Su Android 13 e successivi la modalità automatica usa la GPU. La modalità leggera disattiva la rifrazione.",
            },
            _=>Self{
                mode:"Refraction",
                automatic:"Auto",
                lite:"Lite",
                intensity:"Refraction strength",
                profiles:["Soft","Balanced","Strong"],
                explanation:"Auto uses the GPU on Android 13 and later and reduces effects when frames slow down. Lite turns refraction off.",
            }
        }
    }
}
impl crate::App {
    pub fn optical_controls(&self, ui: &mut crate::Ui) {
        if !self.glass {
            return;
        }
        let words = Labels::new(&self.lang);
        let mode = if self.lite {
            words.lite
        } else {
            words.automatic
        };
        ui.button(&format!("{} · {mode}", words.mode), "optics");
        if !self.lite {
            let choices = words
                .profiles
                .iter()
                .enumerate()
                .map(|(i, name)| (i, name.to_string()))
                .collect();
            ui.pick(
                words.intensity,
                "material",
                words.profiles[self.material.id()],
                choices,
            );
        }
        ui.text(words.explanation);
    }
}
