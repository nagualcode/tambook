//! The last thing in the chain: a compressor that leans on the whole
//! bloco, and a ceiling nobody should notice.

pub struct Glue {
    fs: f32,
    env: f32,
    gain: f32,
    low: [f32; 2],
}

impl Glue {
    pub fn new(fs: f64) -> Self {
        Self { fs: fs as f32, env: 0.0, gain: 1.0, low: [0.0; 2] }
    }

    pub fn clear(&mut self) {
        self.env = 0.0;
        self.gain = 1.0;
        self.low = [0.0; 2];
    }

    /// `amount` 0 … 1: threshold −6 … −26 dB, ratio up to 4.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], amount: f32) {
        if amount <= 0.001 {
            self.gain = 1.0;
        } else {
            let thr = 10f32.powf((-6.0 - 20.0 * amount) / 20.0);
            let slope = 1.0 - 1.0 / (1.3 + 2.7 * amount);
            let makeup = 10f32.powf(9.0 * amount * slope / 20.0);
            let detect = 1.0 - (-1.0 / (0.004 * self.fs)).exp();
            let attack = 1.0 - (-1.0 / (0.011 * self.fs)).exp();
            let release = 1.0 - (-1.0 / (0.130 * self.fs)).exp();
            // The detector hears less of the fundos, or they would pump
            // everything else.
            let hp = 1.0 - (-std::f32::consts::TAU * 90.0 / self.fs).exp();
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.low[0] += hp * (*a - self.low[0]);
                self.low[1] += hp * (*b - self.low[1]);
                let (x, y) = (*a - 0.75 * self.low[0], *b - 0.75 * self.low[1]);
                self.env += detect * (0.5 * (x * x + y * y) - self.env);
                let lv = (2.0 * self.env).sqrt();
                let want = if lv > thr { (thr / lv).powf(slope) } else { 1.0 };
                self.gain += if want < self.gain { attack } else { release } * (want - self.gain);
                let g = self.gain * makeup;
                *a *= g;
                *b *= g;
            }
        }
    }
}

/// Straight up to −3 dBFS, then bends, never reaching 0.
#[inline]
pub fn ceiling(x: f32) -> f32 {
    const T: f32 = 0.708;
    let a = x.abs();
    if a <= T {
        return x;
    }
    let u = (a - T) / (1.0 - T);
    let y = T + (1.0 - T) * 0.985 * u / (1.0 + u.powi(3)).cbrt();
    y.copysign(x)
}
