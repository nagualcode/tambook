//! The bloco, the place and the last compressor, behind one door.

use super::bank::RUN;
use super::bloco::{Common, SEATS, SECTIONS, Section, SectionControls, Who, assemble};
use super::design::Kind;
use super::glue::{Glue, ceiling};
use super::notes;
use super::space::{Place, Space};
use super::strike::Stroke;
use super::upsample::Upsampler;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Controls {
    pub sections: [SectionControls; SECTIONS],
    pub common: Common,
    pub place: Place,
    pub room: f32,
    pub glue: f32,
    /// Linear.
    pub output: f32,
}

impl Default for Controls {
    fn default() -> Self {
        Self { sections: [SectionControls::default(); SECTIONS], common: Common::default(), place: Place::Street, room: 0.35, glue: 0.3, output: 1.0 }
    }
}

/// Most samples of the bloco computed at a stretch.
const PIECE: usize = 256;

pub struct Engine {
    host: f64,
    /// The rate the bloco plays at.
    fs: f64,
    over: usize,
    up: Upsampler,
    /// Samples since the last look at the tension of the heads.
    grid: usize,
    sections: Vec<Section>,
    space: Space,
    glue: Glue,
    room: f32,
    output: f32,
    /// Samples of silence left after a panic.
    hush: u32,
    /// Host samples still to come out of the upsampler once all is quiet.
    drain: usize,
}

impl Engine {
    pub fn new(host: f64) -> Self {
        let over = Upsampler::factor(host);
        let fs = host / over as f64;
        Self { host, fs, over, up: Upsampler::new(over), grid: 0, sections: assemble(fs), space: Space::new(fs), glue: Glue::new(fs), room: 0.0, output: 1.0, hush: 0, drain: 0 }
    }

    pub fn host_rate(&self) -> f64 {
        self.host
    }

    /// Host samples between a blow and its sound that are nobody's fault.
    pub fn latency(&self) -> u32 {
        self.up.latency()
    }

    /// Take on these controls and have every drum ready for them (allocates
    /// nothing, but takes its time: not for the audio thread).
    pub fn set_up(&mut self, c: &Controls) {
        for (s, sc) in self.sections.iter_mut().zip(&c.sections) {
            s.control(*sc, c.common);
            s.catch_up(usize::MAX);
        }
        self.space.go(c.place);
        self.room = c.room;
        self.output = c.output;
    }

    /// `wait`: samples from the start of the next [`Self::process`].
    pub fn note_on(&mut self, note: u8, velocity: f32, wait: u32) {
        if let Some(k) = notes::key(note) {
            for &(kind, stroke, who) in k.hits {
                self.hit(kind, stroke, who, velocity, wait);
            }
        }
    }

    pub fn hit(&mut self, kind: Kind, stroke: Stroke, who: Who, velocity: f32, wait: u32) {
        if self.hush == 0 {
            let wait = (wait as usize).saturating_sub(self.up.until()).div_ceil(self.over) as u32;
            self.sections[kind as usize].play(stroke, velocity, who, wait);
        }
    }

    pub fn panic(&mut self) {
        for s in &mut self.sections {
            s.silence();
        }
        self.space.clear();
        self.glue.clear();
        self.up.clear();
        self.hush = (0.15 * self.fs) as u32;
    }

    /// Nothing sounding, nothing on its way.
    pub fn is_asleep(&self) -> bool {
        self.drain == 0 && self.space.asleep && self.sections.iter().all(Section::is_idle)
    }

    /// Who is keeping the engine up (analysis).
    pub fn awake(&self) -> String {
        let s: Vec<String> = self.sections.iter().filter(|s| !s.is_idle()).map(|s| format!("{:?} {}", s.kind, s.why())).collect();
        format!("{} drain {} space {}", s.join(", "), self.drain, !self.space.asleep)
    }

    /// How much each head is moving, for the picture.
    pub fn swing(&self, section: usize) -> &[f32; SEATS] {
        &self.sections[section].swing
    }

    pub fn process(&mut self, c: &Controls, l: &mut [f32], r: &mut [f32]) {
        for (s, sc) in self.sections.iter_mut().zip(&c.sections) {
            s.control(*sc, c.common);
        }
        if self.space.place() != c.place {
            self.space.go(c.place);
        }
        if self.hush > 0 {
            l.fill(0.0);
            r.fill(0.0);
            let n = self.skip(l.len());
            self.hush = self.hush.saturating_sub(n);
            return;
        }
        if self.is_asleep() {
            l.fill(0.0);
            r.fill(0.0);
            self.room = c.room;
            self.output = c.output;
            self.skip(l.len());
            // Use the quiet to bring everyone up to date.
            self.keep_up(8);
            return;
        }
        if self.over == 1 {
            self.play(c, l, r);
            return;
        }
        for (l, r) in l.chunks_mut(PIECE).zip(r.chunks_mut(PIECE)) {
            let (mut a, mut b) = ([0.0f32; PIECE], [0.0f32; PIECE]);
            let n = self.up.needed(l.len());
            self.play(c, &mut a[..n], &mut b[..n]);
            self.drain = if a[..n].iter().chain(&b[..n]).any(|x| *x != 0.0) { 2 * self.latency() as usize + PIECE } else { self.drain.saturating_sub(l.len()) };
            self.up.run([&a[..n], &b[..n]], [&mut *l, &mut *r]);
            // What lies between the samples can still go past the ceiling.
            for x in l.iter_mut().chain(r.iter_mut()) {
                *x = x.clamp(-0.999, 0.999);
            }
        }
    }

    /// Let `n` host samples pass in silence; returns how many of the bloco's.
    fn skip(&mut self, n: usize) -> u32 {
        let own = self.up.needed(n);
        self.up.skip(n);
        self.grid = (self.grid + own) % RUN;
        own as u32
    }

    /// The bloco at its own rate.
    fn play(&mut self, c: &Controls, l: &mut [f32], r: &mut [f32]) {
        let mut done = 0;
        while done < l.len() {
            // The heads are looked at on a grid of its own, whatever lengths
            // the host asks for.
            let fresh = self.grid == 0;
            let n = (RUN - self.grid).min(l.len() - done);
            self.grid = (self.grid + n) % RUN;
            let (l, r) = (&mut l[done..done + n], &mut r[done..done + n]);
            done += n;
            l.fill(0.0);
            r.fill(0.0);
            if fresh {
                self.keep_up(3);
                self.room += 0.05 * (c.room - self.room);
                if (c.room - self.room).abs() < 1e-4 {
                    self.room = c.room;
                }
            }
            for s in &mut self.sections {
                s.render(l, r, fresh);
            }
            self.space.run(l, r, self.room, fresh);
            self.glue.run(l, r, c.glue);
            let step = (c.output - self.output) / n as f32;
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.output += step;
                *a = ceiling(*a * self.output);
                *b = ceiling(*b * self.output);
            }
            self.output = c.output;
        }
    }

    fn keep_up(&mut self, mut most: usize) {
        for s in &mut self.sections {
            if most == 0 {
                break;
            }
            most -= s.catch_up(most);
        }
    }
}
