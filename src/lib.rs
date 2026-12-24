//! Tambook: a bloco of samba-reggae drums, every drum modelled from the
//! head down and every section played by as many people as you ask for. The
//! physics and the players live in [`dsp`] (one file per thing that
//! happens); this file maps parameters and MIDI.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod denormals;
pub mod dsp;
pub mod params;
pub mod presets;
pub mod ui;

use dsp::bloco::SECTIONS;
use dsp::engine::Engine;
use dsp::roda::Song;
use params::{BlocoParams, UiShared, store_f32};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::bus::{BusLayout, ChannelConfig};

const MAX_CHUNK: usize = 512;

/// No host: nobody sets a tempo, so each rhythm walks at its own.
pub static STANDALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct BlocoState {
    engine: Option<Engine>,
    left: Vec<f32>,
    right: Vec<f32>,
    /// The mod wheel is a fist: 0 open, 1 closed.
    wheel: f32,
    last_epoch: u32,
    last_panic: u32,
    asked: u32,
    peak: [f32; 2],
    tail: u32,
}

impl Default for BlocoState {
    fn default() -> Self {
        Self { engine: None, left: vec![0.0; MAX_CHUNK], right: vec![0.0; MAX_CHUNK], wheel: 0.0, last_epoch: 0, last_panic: 0, asked: 0, peak: [0.0; 2], tail: 0 }
    }
}

pub struct Bloco;

impl Bloco {
    /// `wait`: samples into the chunk about to be played.
    fn handle_event(state: &mut BlocoState, body: &EventBody, wait: u32) {
        let engine = state.engine.as_mut().expect("engine");
        match *body {
            EventBody::NoteOn { note, velocity, .. } => engine.note_on(note, f32::from(velocity) / 127.0, wait),
            EventBody::NoteOff { note, .. } => engine.note_off(note, wait),
            EventBody::ControlChange { cc: 64, value, .. } => engine.pedal(value >= 64, wait),
            EventBody::ControlChange { cc: 1, value, .. } => state.wheel = f32::from(value) / 127.0,
            EventBody::ControlChange { cc: 123, .. } => engine.let_go(),
            EventBody::ControlChange { cc: 120, .. } => engine.panic(),
            _ => {}
        }
    }

    /// A new preset is a new bloco: the old one stops.
    fn check_editor(state: &mut BlocoState, ui: &UiShared) {
        let (epoch, panic) = (ui.preset_epoch.load(Ordering::Relaxed), ui.panic.load(Ordering::Relaxed));
        let engine = state.engine.as_mut().expect("engine");
        if epoch != state.last_epoch || panic != state.last_panic {
            engine.panic();
            state.wheel = 0.0;
        }
        state.last_epoch = epoch;
        state.last_panic = panic;
        ui.answer(&mut state.asked, |note, velocity, pad| if pad { engine.touch(note, velocity) } else { engine.note_on(note, velocity, 0) });
    }

    fn publish(state: &mut BlocoState, ui: &UiShared, n: usize) {
        let Some(engine) = state.engine.as_ref() else { return };
        for s in 0..SECTIONS {
            for (to, from) in ui.swing[s].iter().zip(engine.swing(s)) {
                store_f32(to, *from);
            }
        }
        let (at, lit) = (engine.shown(), engine.lit());
        for (to, x) in [(&ui.step, at.step), (&ui.part, at.part), (&ui.fill, at.fill)] {
            to.store((x + 1) as u32, Ordering::Relaxed);
        }
        ui.lit.store(lit, Ordering::Relaxed);
        store_f32(&ui.bpm, at.bpm);
        let fall = (-(n as f32) / (0.35 * engine.host_rate() as f32)).exp();
        for m in 0..2 {
            let shown = params::load_f32(&ui.peak[m]) * fall;
            store_f32(&ui.peak[m], shown.max(state.peak[m]));
            state.peak[m] = 0.0;
        }
    }
}

impl PluginLogic for Bloco {
    type Params = BlocoParams;
    type DspState = BlocoState;

    fn bus_layouts() -> Vec<BusLayout> {
        vec![BusLayout::new().with_output("Main", ChannelConfig::Stereo)]
    }

    fn reset(state: &mut Self::DspState, params: &Self::Params, config: &AudioConfig) {
        if state.engine.as_ref().is_none_or(|e| (e.host_rate() - config.sample_rate).abs() > 0.5) {
            state.engine = Some(Engine::new(config.sample_rate));
        }
        // Set the bloco up before the first note rather than during it.
        state.engine.as_mut().expect("engine").set_up(&params.controls());
        state.last_epoch = params.ui.preset_epoch.load(Ordering::Relaxed);
        state.last_panic = params.ui.panic.load(Ordering::Relaxed);
        state.asked = params.ui.count();
        state.tail = (config.sample_rate * 8.0) as u32;
    }

    fn latency(state: &Self::DspState) -> u32 {
        state.engine.as_ref().map_or(0, Engine::latency)
    }

    fn tail(state: &Self::DspState) -> u32 {
        state.tail
    }

    fn process(state: &mut Self::DspState, params: &Self::Params, buffer: &mut AudioBuffer, events: &EventList, context: &mut ProcessContext) -> ProcessStatus {
        let _ftz = denormals::NoDenormals::new();
        let n = buffer.num_samples();
        if n == 0 || state.engine.is_none() {
            return ProcessStatus::Normal;
        }
        let mut c = params.controls();
        let t = context.transport;
        let song = Song { playing: t.playing, beats: t.position_beats, bar: t.bar_start_beats, meter: 4.0 * f64::from(t.time_sig_num) / f64::from(t.time_sig_den.max(1)), bpm: if STANDALONE.load(Ordering::Relaxed) && !t.playing { 0.0 } else { t.tempo } };
        state.engine.as_mut().expect("engine").begin(&c, song);
        Self::check_editor(state, &params.ui);
        let n_out = buffer.num_output_channels();
        let mut ev = 0;
        let mut done = 0;
        while done < n {
            let len = (n - done).min(MAX_CHUNK);
            // Blows carry their own delay, so the chunk is not cut up.
            while let Some(e) = events.get(ev) {
                let at = e.sample_offset as usize;
                if at >= done + len && done + len < n {
                    break;
                }
                Self::handle_event(state, &e.body, at.saturating_sub(done).min(len - 1) as u32);
                ev += 1;
            }
            c.common.choke = state.wheel;
            let engine = state.engine.as_mut().expect("engine");
            let (l, r) = (&mut state.left[..len], &mut state.right[..len]);
            engine.process(&c, l, r);
            for (p, x) in state.peak.iter_mut().zip([&*l, &*r]) {
                *p = x.iter().fold(*p, |m, v| m.max(v.abs()));
            }
            if n_out >= 2 {
                buffer.output(0)[done..done + len].copy_from_slice(l);
                buffer.output(1)[done..done + len].copy_from_slice(r);
            } else if n_out == 1 {
                for (o, (l, r)) in buffer.output(0)[done..done + len].iter_mut().zip(l.iter().zip(r.iter())) {
                    *o = 0.5 * (l + r);
                }
            }
            done += len;
        }
        Self::publish(state, &params.ui, n);
        ProcessStatus::Normal
    }

    fn editor(params: Arc<Self::Params>) -> Box<dyn Editor> {
        ui::editor(params)
    }
}

truce::plugin! {
    logic: Bloco,
    params: BlocoParams,
}

#[cfg(feature = "rt-paranoid")]
truce::enable_rt_paranoid!();

#[cfg(test)]
mod tests;
