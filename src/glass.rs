// Optical layer for Android. Shader-free rendering works on API 23 and newer.
// Textures use straight alpha ARGB. Android converts them when creating the bitmap.
use jni::{
    objects::{JClass, JFloatArray},
    sys::jintArray,
    JNIEnv,
};
use std::f32::consts::PI;

#[derive(Clone, Copy)]
struct Color {
    r: f32,
    g: f32,
    b: f32,
}
impl Color {
    const WHITE: Self = Self {
        r: 1.,
        g: 1.,
        b: 1.,
    };
    fn from_argb(value: i32) -> Self {
        let channel = |shift: u32| ((value >> shift) & 255) as f32 / 255.;
        Self {
            r: channel(16),
            g: channel(8),
            b: channel(0),
        }
    }
    fn blend(self, other: Self, amount: f32) -> Self {
        let t = amount.clamp(0., 1.);
        let channel = |a: f32, b: f32| a + (b - a) * t;
        Self {
            r: channel(self.r, other.r),
            g: channel(self.g, other.g),
            b: channel(self.b, other.b),
        }
    }
    fn argb(self, alpha: f32) -> i32 {
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u32;
        ((byte(alpha) << 24) | (byte(self.r) << 16) | (byte(self.g) << 8) | byte(self.b)) as i32
    }
}

struct Lens {
    half_width: f32,
    half_height: f32,
    radius: f32,
    bevel: f32,
    tint: Color,
    active: bool,
}
#[derive(Clone, Copy)]
struct Edge {
    depth: f32,
    nx: f32,
    ny: f32,
}
impl Lens {
    fn new(width: usize, height: usize, radius: f32, tint: i32, active: bool) -> Self {
        let half_width = width as f32 * 0.5;
        let half_height = height as f32 * 0.5;
        let radius = radius.min(half_width).min(half_height).max(0.5);
        Self {
            half_width,
            half_height,
            radius,
            bevel: (radius * 0.32).clamp(1.5, 12.),
            tint: Color::from_argb(tint),
            active,
        }
    }
    // Signed distance to a rounded rectangle and outward normal along its rim.
    fn edge(&self, x: f32, y: f32) -> Edge {
        let dx = x.abs() - self.half_width + self.radius;
        let dy = y.abs() - self.half_height + self.radius;
        let ox = dx.max(0.);
        let oy = dy.max(0.);
        let length = (ox * ox + oy * oy).sqrt();
        if length > 0.0001 {
            Edge {
                depth: self.radius - length,
                nx: x.signum() * ox / length,
                ny: y.signum() * oy / length,
            }
        } else {
            Edge {
                depth: self.radius - dx.max(dy),
                nx: if dx > dy { x.signum() } else { 0. },
                ny: if dy >= dx { y.signum() } else { 0. },
            }
        }
    }
    fn pixel(&self, x: f32, y: f32) -> i32 {
        let edge = self.edge(x, y);
        if edge.depth <= -0.5 {
            return 0;
        }
        let coverage = (edge.depth + 0.5).min(1.);
        let u = x / self.half_width;
        let v = y / self.half_height;
        let base = if self.active { 0.89 } else { 0.56 };
        let face = (0.5 - 0.5 * v).clamp(0., 1.);
        let band = (0.55 - u * 0.45 - v * 0.31).clamp(0., 1.);
        let wash = 0.025 + face * face * 0.092 + band.powi(4) * 0.064;
        let mut color = self.tint.blend(Color::WHITE, wash);
        if edge.depth >= self.bevel {
            return color.argb(coverage * base);
        }
        // Rotate the surface normal across the bevel. Light arrives from the
        // top left and a weaker light reflects off the opposite inner edge.
        let slope = 1. - (edge.depth / self.bevel).max(0.);
        let angle = slope * (PI * 0.5);
        let (normal, z) = angle.sin_cos();
        let light = (-edge.nx * 0.6 - edge.ny * 0.8) * normal;
        let reflection = 0.04 + 0.96 * (1. - z).powi(5);
        let shine = (light * 0.82 + z * 0.57).max(0.).powi(12);
        let bounce = (-light * 0.94 + z * 0.34).max(0.).powi(8);
        let line = (1.25 - edge.depth).clamp(0., 1.);
        let rim = 0.12 * normal
            + reflection * 0.28
            + 0.38 * shine
            + 0.22 * bounce
            + line * (0.2 + 0.25 * light.abs());
        let cool = Color {
            r: 0.62,
            g: 0.83,
            b: 1.,
        };
        color = color.blend(cool, bounce * 0.2).blend(Color::WHITE, rim);
        color.argb(coverage * (base + rim * 0.45))
    }
    fn render(&self, width: usize, height: usize) -> Vec<i32> {
        let mut pixels = Vec::with_capacity(width * height);
        for row in 0..height {
            let y = (row as f32 + 0.5) - self.half_height;
            for col in 0..width {
                let x = (col as f32 + 0.5) - self.half_width;
                pixels.push(self.pixel(x, y));
            }
        }
        pixels
    }
}

#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Glass_texture(
    env: JNIEnv,
    _: JClass,
    width: i32,
    height: i32,
    radius: f32,
    color: i32,
    active: u8,
) -> jintArray {
    if !(1..=1024).contains(&width) || !(1..=512).contains(&height) || !radius.is_finite() {
        return std::ptr::null_mut();
    }
    let lens = Lens::new(width as usize, height as usize, radius, color, active != 0);
    let pixels = lens.render(width as usize, height as usize);
    let Ok(array) = env.new_int_array(width * height) else {
        return std::ptr::null_mut();
    };
    if env.set_int_array_region(&array, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

// Closed-form damped oscillator. Each frame starts at the previous position
// and velocity so a new touch can reverse a release without a jump.
#[derive(Default, Clone, Copy)]
struct Spring {
    position: f32,
    velocity: f32,
}
struct Response {
    frequency: f32,
    damping: f32,
    precision: f32,
}
const PRESS: Response = Response {
    frequency: 42.,
    damping: 0.82,
    precision: 0.002,
};
const RELEASE: Response = Response {
    frequency: 25.,
    damping: 0.53,
    precision: 0.002,
};
const FOLLOW: Response = Response {
    frequency: 49.,
    damping: 0.88,
    precision: 0.001,
};
const SLIDE: Response = Response {
    frequency: 24.,
    damping: 0.72,
    precision: 0.001,
};
impl Spring {
    fn step(&mut self, target: f32, response: &Response, seconds: f32) -> bool {
        if seconds >= 0.25 {
            self.position = target;
            self.velocity = 0.;
            return false;
        }
        let offset = self.position - target;
        let omega = response.frequency;
        let loss = omega * response.damping;
        let damped = (omega * omega - loss * loss).sqrt();
        let decay = (-loss * seconds).exp();
        let (sin, cos) = (damped * seconds).sin_cos();
        let wave = sin / damped;
        let speed = self.velocity;
        self.position = target + decay * (offset * cos + (speed + loss * offset) * wave);
        self.velocity = decay * (speed * cos - (loss * speed + omega * omega * offset) * wave);
        if (self.position - target).abs() < response.precision
            && self.velocity.abs() < response.precision * omega
        {
            self.position = target;
            self.velocity = 0.;
            false
        } else {
            true
        }
    }
}

const SIZE: usize = 18;
struct Motion {
    press: Spring,
    x: Spring,
    y: Spring,
    slider: Spring,
}
struct Touch {
    down: bool,
    x: f32,
    y: f32,
    tab: f32,
}
impl Touch {
    fn new(down: bool, x: f32, y: f32, tab: f32) -> Self {
        Self {
            down,
            x: x.clamp(0., 1.),
            y: y.clamp(0., 1.),
            tab: tab.clamp(0., 1.),
        }
    }
}
impl Motion {
    fn unpack(state: &[f32; SIZE]) -> Self {
        let pair = |idx: usize| Spring {
            position: state[idx],
            velocity: state[idx + 1],
        };
        Self {
            press: pair(0),
            x: pair(2),
            y: pair(4),
            slider: pair(6),
        }
    }
    // Handle taps shorter than a display interval. A release impulse lets the
    // lens respond even if both events arrived before the next draw.
    fn tap(&mut self, touch: &Touch) {
        if self.press.position < 0.12 && !touch.down {
            self.x.position = touch.x;
            self.y.position = touch.y;
            self.x.velocity = 0.;
            self.y.velocity = 0.;
            self.press.velocity = self.press.velocity.max(18.);
        }
    }
    fn visible_center(&self, count: f32, stretch: f32) -> f32 {
        if count <= 1. {
            return 0.5;
        }
        let half = (0.5 * stretch / count).min(0.5);
        self.slider.position.clamp(half, 1. - half)
    }
    fn constrain(&mut self, count: f32) {
        let lower = 0.5 / count;
        let upper = 1. - lower;
        if self.slider.position < lower && self.slider.velocity < 0. {
            self.slider.position = lower;
            self.slider.velocity = 0.;
        }
        if self.slider.position > upper && self.slider.velocity > 0. {
            self.slider.position = upper;
            self.slider.velocity = 0.;
        }
    }
    fn advance(&mut self, touch: Touch, dt: f32) -> bool {
        let mut moving = self.press.step(
            if touch.down { 1. } else { 0. },
            if touch.down { &PRESS } else { &RELEASE },
            dt,
        );
        moving |= self.x.step(touch.x, &FOLLOW, dt);
        moving |= self.y.step(touch.y, &FOLLOW, dt);
        moving |= self
            .slider
            .step(touch.tab, if touch.down { &FOLLOW } else { &SLIDE }, dt);
        moving
    }
    fn pack(&self, state: &mut [f32; SIZE]) {
        state[..8].copy_from_slice(&[
            self.press.position,
            self.press.velocity,
            self.x.position,
            self.x.velocity,
            self.y.position,
            self.y.velocity,
            self.slider.position,
            self.slider.velocity,
        ]);
        let pressure = self.press.position.clamp(-0.3, 1.1);
        let velocity = self.slider.velocity.abs().min(8.);
        let dx = self.x.position - 0.5;
        let dy = self.y.position - 0.5;
        // Stretch along travel and conserve the perceived volume of the lens.
        state[8] = 1. + pressure * 0.014 + velocity * 0.015;
        state[9] = 1. - pressure * 0.058 - velocity * 0.007;
        state[10] = pressure * dx * 5.;
        state[11] = pressure * dy * 5.;
        state[12] = pressure.clamp(0., 1.) * 0.32;
        state[13] = 0.76 + pressure * 0.36;
        state[14] = self.visible_center(state[17], state[8]);
        state[15] = self.press.velocity.abs().min(16.) * 0.006;
    }
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Glass_step(
    env: JNIEnv,
    _: JClass,
    output: JFloatArray,
    seconds: f32,
    down: u8,
    x: f32,
    y: f32,
    target: f32,
) -> u8 {
    let mut state = [0.; SIZE];
    if env.get_float_array_region(&output, 0, &mut state).is_err() {
        return 0;
    }
    let mut motion = Motion::unpack(&state);
    let touch = Touch::new(down != 0, x, y, target);
    if state[16] > 0. {
        motion.tap(&touch);
        state[16] = 0.;
    }
    let moving = motion.advance(touch, seconds.max(0.));
    motion.constrain(state[17].clamp(1., 8.));
    motion.pack(&mut state);
    if env.set_float_array_region(&output, 0, &state).is_err() {
        return 0;
    }
    moving as u8
}

// Track one pointer only. A scroll, second finger, or system cancellation
// must not commit a tab. Ordinary buttons leave click handling to Android.
#[derive(PartialEq, Eq)]
enum Phase {
    Begin,
    Move,
    End,
    Cancel,
    Other,
}
impl From<i32> for Phase {
    fn from(code: i32) -> Self {
        match code {
            0 => Self::Begin,
            1 => Self::End,
            2 => Self::Move,
            3 | 4 | 5 => Self::Cancel,
            _ => Self::Other,
        }
    }
}

struct Strip {
    width: f32,
    height: f32,
    count: i32,
    current: i32,
}
impl Strip {
    fn center(&self, index: i32) -> f32 {
        (index as f32 + 0.5) / self.count as f32
    }
    fn hit(&self, x: f32) -> i32 {
        ((x * self.count as f32) as i32).clamp(0, self.count - 1)
    }
    fn target(&self, x: f32) -> f32 {
        x.clamp(self.center(0), self.center(self.count - 1))
    }
    fn contains(&self, x: f32, y: f32, slop: f32) -> bool {
        (-slop..=self.width + slop).contains(&x) && (-slop..=self.height + slop).contains(&y)
    }
    fn valid(&self) -> bool {
        self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.
            && self.height > 0.
            && (1..=8).contains(&self.count)
            && (0..self.count).contains(&self.current)
    }
}

#[derive(PartialEq, Eq)]
enum Tracking {
    Idle,
    Pressed,
    Sliding,
}
struct Pointer {
    x: f32,
    y: f32,
    target: f32,
    tracking: Tracking,
    start_x: f32,
    start_y: f32,
}
impl Pointer {
    fn load(input: &[f32; 8]) -> Self {
        let tracking = match input[3] as i32 {
            1 => Tracking::Pressed,
            2 => Tracking::Sliding,
            _ => Tracking::Idle,
        };
        Self {
            x: input[0],
            y: input[1],
            target: input[2],
            tracking,
            start_x: input[6],
            start_y: input[7],
        }
    }
    fn store(&self, input: &mut [f32; 8]) {
        input[0] = self.x;
        input[1] = self.y;
        input[2] = self.target;
        input[3] = match self.tracking {
            Tracking::Idle => 0.,
            Tracking::Pressed => 1.,
            Tracking::Sliding => 2.,
        };
        input[6] = self.start_x;
        input[7] = self.start_y;
    }
    fn cancel(&mut self, strip: &Strip) {
        self.tracking = Tracking::Idle;
        self.target = strip.center(strip.current);
    }
    fn update(&mut self, strip: &Strip, phase: Phase, x: f32, y: f32, slop: f32) -> Option<i32> {
        if phase == Phase::Cancel || !strip.contains(x, y, slop) {
            self.cancel(strip);
            return None;
        }
        if phase == Phase::Begin {
            self.start_x = x;
            self.start_y = y;
            self.tracking = Tracking::Pressed;
        }
        if phase == Phase::Other || self.tracking == Tracking::Idle {
            return None;
        }
        let horizontal = (x - self.start_x).abs();
        let vertical = (y - self.start_y).abs();
        if vertical > slop && vertical > horizontal && strip.count > 1 {
            self.cancel(strip);
            return None;
        }
        self.x = (x / strip.width).clamp(0., 1.);
        self.y = (y / strip.height).clamp(0., 1.);
        if strip.count == 1 {
            self.target = 0.5;
            if phase == Phase::End {
                self.tracking = Tracking::Idle;
            }
            return None;
        }
        if horizontal > slop {
            self.tracking = Tracking::Sliding;
        }
        let selected = if self.tracking == Tracking::Sliding {
            strip.hit(self.x)
        } else {
            strip.hit(self.start_x / strip.width)
        };
        if phase == Phase::End {
            self.tracking = Tracking::Idle;
            self.target = strip.center(selected);
            if selected != strip.current {
                return Some(selected);
            }
        } else if self.tracking == Tracking::Sliding {
            self.target = strip.target(self.x);
        } else {
            self.target = strip.center(selected);
        }
        None
    }
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Glass_gesture(
    env: JNIEnv,
    _: JClass,
    input: JFloatArray,
    action: i32,
    x: f32,
    y: f32,
    slop: f32,
    count: i32,
    current: i32,
) -> i32 {
    let mut values = [0.; 8];
    if env.get_float_array_region(&input, 0, &mut values).is_err() {
        return -1;
    }
    let strip = Strip {
        width: values[4],
        height: values[5],
        count,
        current,
    };
    if !strip.valid() {
        return -1;
    }
    let mut pointer = Pointer::load(&values);
    let selection = pointer.update(&strip, action.into(), x, y, slop.max(0.));
    pointer.store(&mut values);
    if env.set_float_array_region(&input, 0, &values).is_err() {
        return -1;
    }
    selection.unwrap_or(-1)
}

// The moving reflection is a single reusable texture. Splitting its narrow
// rim into spectral bands avoids rebuilding a gradient on each touch frame.
struct Reflection {
    x: f32,
    y: f32,
    distance: f32,
}
impl Reflection {
    fn at(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            distance: (x * x + y * y).sqrt(),
        }
    }
    fn band(&self, center: f32, width: f32) -> f32 {
        let t = ((self.distance - center) / width).abs().min(1.);
        1. - t * t * (3. - 2. * t)
    }
    fn shine(&self) -> f32 {
        let diagonal = self.y * 0.83 + self.x * 0.56;
        let crescent = (-diagonal * 1.3).clamp(0., 1.);
        let focus = self.band(0.74, 0.055) * crescent.powi(3);
        let opposite = self.band(0.7, 0.094) * diagonal.max(0.).powi(2);
        focus * 0.92 + opposite * 0.48
    }
    fn pixel(&self) -> i32 {
        if self.distance >= 1. {
            return 0;
        }
        let diffusion = (1. - self.distance).powi(2);
        let center = self.band(0., 0.46);
        let highlight = self.shine();
        let alpha = 0.6 * diffusion + 0.32 * center + highlight;
        let blue = self.band(0.77, 0.04);
        let red = self.band(0.71, 0.035);
        Color {
            r: 0.88 + red * 0.12 - blue * 0.24,
            g: 0.96 - 0.12 * red,
            b: 1. - 0.22 * red,
        }
        .argb(alpha)
    }
}
fn reflection_map(size: usize) -> Vec<i32> {
    let scale = 2. / size as f32;
    let coordinate = |v: usize| (v as f32 + 0.5) * scale - 1.;
    let mut output = Vec::with_capacity(size * size);
    for iy in 0..size {
        let y = coordinate(iy);
        for ix in 0..size {
            output.push(Reflection::at(coordinate(ix), y).pixel());
        }
    }
    output
}
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Glass_reflection(
    env: JNIEnv,
    _: JClass,
    size: i32,
) -> jintArray {
    if !(1..=512).contains(&size) {
        return std::ptr::null_mut();
    }
    let pixels = reflection_map(size as usize);
    let Ok(array) = env.new_int_array(size * size) else {
        return std::ptr::null_mut();
    };
    if env.set_int_array_region(&array, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

// Return an offset for the background glow based on visible row progress.
// Normalize by item count so lists with fewer rows still shift smoothly.
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Glass_parallax(
    _: JNIEnv,
    _: JClass,
    first: i32,
    total: i32,
    top: i32,
    height: i32,
) -> f32 {
    let partial = if height > 0 {
        (-(top as f32) / height as f32).clamp(0., 1.)
    } else {
        0.
    };
    let progress = (first.max(0) as f32 + partial) / total.max(1) as f32;
    0.37 + 0.23 * (progress.min(1.) * PI).sin()
}
