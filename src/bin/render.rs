//! Offline renderer for listening tests and analysis.
//!
//! ```text
//! tambook-render one  <out.wav> <instrument> <stroke> <velocity> [seconds] [air] [seed]
//! tambook-render midi <out.wav> <in.mid> [preset] [parameter=value …] [tail=s] [rate=Hz] [block=samples] [runs=n]
//! tambook-render roda <out.wav> <beats:key,beats:key …> <preset> [bpm=…] [the same]
//! tambook-render place <out.wav> <studio|street|square|court> [in.wav] [seconds]
//! tambook-render dump <instrument> <stroke> <blows> [inches metres head head pitch]
//! ```
use tambook::dsp::design::*;
use tambook::dsp::drum::*;
use tambook::dsp::strike::Stroke;

fn kind(s: &str) -> Kind {
    ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(s)).unwrap_or_else(|| panic!("no instrument called {s}"))
}
fn stroke(s: &str) -> Stroke {
    [Stroke::Open, Stroke::Accent, Stroke::Muted, Stroke::Rim, Stroke::Buzz, Stroke::Slap, Stroke::Bass].into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(s)).unwrap_or_else(|| panic!("no stroke called {s}"))
}
/// The voices of an instrument and the shapes of a few blows, for tools/ddsp_fit.py.
/// The drum can be another one: `inches metres head head pitch` after the count.
fn dump(k: Kind, st: Stroke, blows: usize, other: &[String]) {
    use tambook::dsp::{acoustics::*, rng::Rng, strike::touch};
    let head = |n: &str| match n {
        "polyester" => POLYESTER,
        "napa" => NAPA,
        "nylon" => NYLON,
        "film" => FILM,
        "leather" => LEATHER,
        _ => panic!("no head called {n}"),
    };
    let mut sp = spec(k);
    if let [inches, depth, up, low, pitch] = other {
        sp.radius = 0.0127 * inches.parse::<f64>().unwrap();
        sp.upper = head(up);
        sp.pitch = pitch.parse().unwrap();
        sp.body = match sp.body {
            Body::TwoHeads { ratio, .. } => Body::TwoHeads { depth: depth.parse().unwrap(), lower: head(low), ratio },
            Body::OpenCone { .. } => Body::OpenCone { length: depth.parse().unwrap(), mouth: 0.9 * sp.radius },
        };
    }
    let d = &Design::new(k, sp);
    let t = touch(d, st);
    let mut r = Rng::new(99);
    let list = |f: &dyn Fn(&Voice) -> f64| -> String { d.voices.iter().map(|v| format!("{:.6e}", f(v))).collect::<Vec<_>>().join(",") };
    print!(
        "{{\"f\":[{}],\"alpha\":[{}],\"alpha_out\":[{}],\"alpha_air\":[{}],\"far\":[{}],\"near\":[{}],\"part\":[{}],\"blows\":[",
        list(&|v| v.f),
        list(&|v| v.alpha),
        list(&|v| v.alpha_out),
        list(&|v| v.alpha_air),
        list(&|v| v.far),
        list(&|v| v.near),
        list(&|v| v.part as usize as f64)
    );
    for b in 0..blows {
        let rr = (t.at + t.wander * f64::from(r.gauss())).abs().min(0.97);
        let th = 0.45 + 0.3 * f64::from(r.gauss());
        print!("{}[{}]", if b > 0 { "," } else { "" }, list(&|v| d.shape(v, rr, th, t.patch, t.line)));
    }
    println!("]}}");
}

fn write(path: &str, fs: f64, channels: &[&[f32]]) {
    let spec = hound::WavSpec { channels: channels.len() as u16, sample_rate: fs as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    for i in 0..channels[0].len() {
        for c in channels {
            w.write_sample(c[i]).unwrap();
        }
    }
    w.finalize().unwrap();
}

/// One drum, one blow, straight from the head.
fn one(a: &[String]) {
    let fs = 48_000.0;
    let d = &designs()[kind(&a[1]) as usize];
    let arg = |i: usize, or: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let (secs, air, seed) = (arg(4, 2.0), arg(5, 0.5), arg(6, 1.0));
    let who = Person { cents: 0.0, ring: 1.0, hard: 1.0, reach: 1.0, strength: 1.0 };
    let mut dr = Drum::new(d, fs, who, seed as u64);
    dr.retune(Setup { air: air as f32, ..Setup::default() });
    dr.hit(Blow { stroke: stroke(&a[2]), velocity: a[3].parse().unwrap(), wait: 480 });
    let mut out = vec![0.0f32; (secs * fs) as usize];
    let t0 = std::time::Instant::now();
    for c in out.chunks_mut(32) {
        dr.play(c, Some(0));
    }
    let el = t0.elapsed().as_secs_f64();
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    eprintln!("{} {} v{}: peak {peak:.3}  {:.0}x real time", a[1], a[2], a[3], secs / el);
    write(&a[0], fs, &[&out]);
}

/// Notes of a standard MIDI file, (seconds, note, velocity, 0 for up), and
/// the tempo it starts at.
fn read_midi(path: &str) -> (Vec<(f64, u8, f32)>, f64) {
    let b = std::fs::read(path).expect("midi file");
    let u16_at = |i: usize| u32::from(b[i]) << 8 | u32::from(b[i + 1]);
    let u32_at = |i: usize| u16_at(i) << 16 | u16_at(i + 2);
    assert!(&b[..4] == b"MThd", "not a MIDI file");
    let ppq = f64::from(u16_at(12));
    let mut at = 14;
    let mut notes: Vec<(u64, u8, u8)> = Vec::new();
    let mut tempi: Vec<(u64, f64)> = vec![(0, 500_000.0)];
    while at + 8 <= b.len() {
        let len = u32_at(at + 4) as usize;
        let (mut i, end) = (at + 8, at + 8 + len);
        let (mut t, mut run) = (0u64, 0u8);
        let var = |i: &mut usize| -> u64 {
            let mut v = 0u64;
            loop {
                let x = b[*i];
                *i += 1;
                v = v << 7 | u64::from(x & 0x7f);
                if x & 0x80 == 0 {
                    return v;
                }
            }
        };
        while i < end {
            t += var(&mut i);
            let mut s = b[i];
            if s & 0x80 != 0 {
                i += 1;
                if s < 0xf0 {
                    run = s;
                }
            } else {
                s = run;
            }
            match s & 0xf0 {
                0x80 | 0x90 => {
                    notes.push((t, b[i], if s & 0xf0 == 0x90 { b[i + 1] } else { 0 }));
                    i += 2;
                }
                0xa0 | 0xb0 | 0xe0 => i += 2,
                0xc0 | 0xd0 => i += 1,
                _ => {
                    let meta = if s == 0xff {
                        i += 1;
                        b[i - 1]
                    } else {
                        0
                    };
                    let n = var(&mut i) as usize;
                    if meta == 0x51 {
                        tempi.push((t, f64::from(u32_at(i - 1) & 0xff_ffff)));
                    }
                    i += n;
                }
            }
        }
        at = end;
    }
    tempi.sort_by_key(|t| t.0);
    let secs = |tick: u64| -> f64 {
        let mut s = 0.0;
        for (k, &(from, us)) in tempi.iter().enumerate() {
            let to = tempi.get(k + 1).map_or(tick, |n| n.0.min(tick));
            if to > from {
                s += (to - from) as f64 / ppq * us * 1e-6;
            }
        }
        s
    };
    let mut out: Vec<_> = notes.into_iter().map(|(t, n, v)| (secs(t), n, f32::from(v) / 127.0)).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let us = tempi.iter().rfind(|t| t.0 == 0).map_or(500_000.0, |t| t.1);
    (out, 6e7 / us)
}

/// A MIDI file through the whole plug-in's engine. Anything before the
/// ceiling is linear in `output`, so `output=-20` shows how hard it works.
fn midi(a: &[String]) {
    let (notes, bpm) = read_midi(&a[1]);
    perform(&a[0], &a[1], &notes, bpm, &a[2..]);
}

/// Keys held one after another, each until the next: `0:36,16:38,30:41,32:47`.
/// `+` keeps the one before down as well.
fn roda(a: &[String]) {
    let bpm: f64 = a[2..].iter().find_map(|w| w.strip_prefix("bpm=")).map_or_else(|| tambook::dsp::roda::RHYTHMS.iter().find(|r| r.name.eq_ignore_ascii_case(&a[2])).map_or(100.0, |r| f64::from(r.bpm)), |b| b.parse().unwrap());
    let mut notes: Vec<(f64, u8, f32)> = Vec::new();
    let mut down: Vec<u8> = Vec::new();
    for w in a[1].split(',') {
        let (at, key) = w.split_once(':').expect("beats:key");
        let at = at.parse::<f64>().unwrap() * 60.0 / bpm;
        if !key.starts_with('+') {
            notes.extend(down.drain(..).map(|k| (at, k, 0.0)));
        }
        let key: u8 = key.trim_start_matches('+').parse().unwrap();
        if key > 0 {
            notes.push((at, key, 0.8));
            down.push(key);
        }
    }
    let rest: Vec<String> = a[2..].iter().filter(|w| !w.starts_with("bpm=")).cloned().collect();
    perform(&a[0], &a[2], &notes, bpm, &rest);
}

fn perform(out: &str, what: &str, notes: &[(f64, u8, f32)], bpm: f64, set: &[String]) {
    use tambook::dsp::engine::Engine;
    use tambook::dsp::roda::Song;
    use tambook::params::{BlocoParams, key_id};
    use truce::prelude::*;
    let params = BlocoParams::new();
    let (mut tail, mut fs, mut block, mut runs) = (3.0f64, 48_000.0f64, 256usize, 1usize);
    for w in set {
        if let Some((k, v)) = w.split_once('=') {
            let v: f64 = v.parse().expect("a number");
            match k {
                "tail" => tail = v,
                "rate" => fs = v,
                "block" => block = v as usize,
                "runs" => runs = v as usize,
                _ => params.set_plain(key_id(k).unwrap_or_else(|| panic!("no parameter called {k}")).into(), v),
            }
        } else {
            let p = tambook::presets::library().iter().find(|p| p.name.eq_ignore_ascii_case(w)).unwrap_or_else(|| panic!("no preset called {w}"));
            for (k, v) in &p.values {
                params.set_plain(key_id(k).unwrap().into(), *v);
            }
        }
    }
    let c = params.controls();
    let n = ((notes.last().map_or(0.0, |x| x.0) + tail) * fs) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    // Played over and over, the quickest time of each block is its own; the
    // rest is somebody else's.
    let mut took = vec![f64::MAX; n.div_ceil(block)];
    for _ in 0..runs {
        let mut e = Engine::new(fs);
        e.set_up(&c);
        let mut next = 0;
        for (at, took) in (0..n).step_by(block).zip(&mut took) {
            let len = block.min(n - at);
            let b0 = std::time::Instant::now();
            let beats = at as f64 / fs * bpm / 60.0;
            e.begin(&c, Song { playing: true, beats, bar: 4.0 * (beats / 4.0).floor(), meter: 4.0, bpm });
            while next < notes.len() && notes[next].0 * fs < (at + len) as f64 {
                let (t, note, v) = notes[next];
                let wait = (t * fs) as u32 - at as u32;
                if v > 0.0 {
                    e.note_on(note, v, wait)
                } else {
                    e.note_off(note, wait)
                }
                next += 1;
            }
            e.process(&c, &mut l[at..at + len], &mut r[at..at + len]);
            *took = took.min(b0.elapsed().as_secs_f64());
        }
    }
    let el: f64 = took.iter().sum();
    let worst = took.iter().fold(0.0f64, |m, t| m.max(*t)) * fs / block as f64;
    let peak = l.iter().chain(&r).fold(0.0f32, |m, x| m.max(x.abs()));
    let rms = (l.iter().chain(&r).map(|x| f64::from(*x).powi(2)).sum::<f64>() / (2 * n) as f64).sqrt();
    let secs = n as f64 / fs;
    eprintln!("{what}: {secs:.1} s in {el:.2} s ({:.1}x real time, worst block {:.0}% of its time), peak {:.1} dBFS, rms {:.1} dBFS", secs / el, worst * 100.0, 20.0 * f64::from(peak).log10(), 20.0 * rms.log10());
    write(out, fs, &[&l, &r]);
}

/// What a place adds to an impulse every four seconds, or to a file.
fn place(a: &[String]) {
    use tambook::dsp::{bank::RUN, space::*};
    let fs = 48_000usize;
    let p = PLACES.into_iter().find(|p| format!("{p:?}").eq_ignore_ascii_case(&a[1])).expect("a place");
    let (mut l, mut r) = if let Some(f) = a.get(2).filter(|f| f.ends_with(".wav")) {
        let x: Vec<f32> = hound::WavReader::open(f).expect("wav").into_samples::<f32>().map(Result::unwrap).collect();
        (x.iter().step_by(2).copied().collect::<Vec<_>>(), x.iter().skip(1).step_by(2).copied().collect::<Vec<_>>())
    } else {
        let n = fs * a.get(2).map_or(60, |s| s.parse().unwrap());
        let x: Vec<f32> = (0..n).map(|k| if k % (4 * fs) == 64 { 1.0 } else { 0.0 }).collect();
        (x.clone(), x)
    };
    let dry = [l.clone(), r.clone()];
    let mut s = Space::new(fs as f64);
    s.clear();
    s.go(p);
    for (x, y) in l.chunks_mut(RUN).zip(r.chunks_mut(RUN)) {
        s.run(x, y, 1.0, 0);
    }
    for (wet, dry) in [&mut l, &mut r].into_iter().zip(&dry) {
        wet.iter_mut().zip(dry).for_each(|(w, d)| *w -= d);
    }
    write(&a[0], fs as f64, &[&l, &r]);
}

fn main() {
    let _ftz = tambook::denormals::NoDenormals::new();
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("one") => one(&a[2..]),
        Some("midi") => midi(&a[2..]),
        Some("roda") => roda(&a[2..]),
        Some("place") => place(&a[2..]),
        Some("dump") => dump(kind(&a[2]), stroke(&a[3]), a[4].parse().unwrap(), &a[5..]),
        _ => eprintln!("see the top of src/bin/render.rs"),
    }
}
