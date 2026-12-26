use super::*;
use crate::params::BlocoParamsParamId as P;
use crate::params::key_id;
use std::time::Duration;
use truce_test::{InputSource, TransportSpec, assert_no_audio_alloc, assertions, driver};

/// Puts a preset on a fresh set of parameters.
fn params_of(name: &str) -> Arc<BlocoParams> {
    let params = Arc::new(BlocoParams::new());
    let p = presets::library().iter().find(|p| p.name == name).unwrap_or_else(|| panic!("{name}"));
    for (k, v) in &p.values {
        params.set_plain(key_id(k).unwrap().into(), *v);
    }
    params
}

/// The picture shows what the engine is doing, so let it do something:
/// `notes` go down, and `blocks` of 256 samples go by.
fn strike(params: &BlocoParams, notes: &[(u8, f32)], blocks: usize) {
    let mut e = Engine::new(48_000.0);
    let c = params.controls();
    e.set_up(&c);
    let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
    let mut peak = 0.0f32;
    for b in 0..blocks {
        let beats = b as f64 * 256.0 / 48_000.0 * 2.0;
        e.begin(&c, Song { playing: true, beats, bar: 4.0 * (beats / 4.0).floor(), meter: 4.0, bpm: 112.0 });
        if b == 0 {
            notes.iter().for_each(|(n, v)| e.note_on(*n, *v, 0));
        }
        e.process(&c, &mut l, &mut r);
        peak = l.iter().fold(0.8 * peak, |m, x| m.max(x.abs()));
    }
    for s in 0..SECTIONS {
        for (to, from) in params.ui.swing[s].iter().zip(e.swing(s)) {
            store_f32(to, *from);
        }
    }
    store_f32(&params.ui.peak[0], peak);
    store_f32(&params.ui.peak[1], peak * 0.9);
    let at = e.shown();
    for (to, x) in [(&params.ui.step, at.step), (&params.ui.part, at.part), (&params.ui.fill, at.fill)] {
        to.store((x + 1) as u32, Ordering::Relaxed);
    }
    params.ui.lit.store(e.lit(), Ordering::Relaxed);
    store_f32(&params.ui.bpm, at.bpm);
}

fn shoot(params: &Arc<BlocoParams>, size: Option<(u32, u32)>, path: &str) {
    let mut editor = Bloco::editor(params.clone());
    if let Some((w, h)) = size {
        editor.set_size(w, h);
    }
    if let Some((px, w, h)) = editor.screenshot(params.clone()) {
        let path = std::path::Path::new(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        truce_test::save_png(path, &px, w, h);
    }
}

/// Renders the editor for the README.
/// `cargo test --release --lib screenshots -- --ignored`
#[test]
#[ignore = "writes docs/*.png"]
fn screenshots() {
    for (page, name, preset, keys, blocks) in [(0, "screenshot", "Ladeira", &[(36u8, 0.9f32), (42, 0.7), (38, 0.6), (43, 0.8), (63, 0.8)][..], 10), (1, "screenshot-dusk", "Ijexá", &[(38, 0.9)], 520), (2, "screenshot-night", "Samba-Reggae", &[(40, 0.9)], 484)]
    {
        let params = params_of(preset);
        params.page.store(page);
        strike(&params, keys, blocks);
        shoot(&params, None, &format!("docs/{name}.png"));
    }
}

/// The presets, open.
#[test]
#[ignore = "writes target/sizes/card-*.png, to be looked at"]
fn screenshot_cards() {
    let params = params_of("Estúdio");
    ui::TEST_CARD.store(1, Ordering::Relaxed);
    for (page, (w, h)) in [(0, (1120, 700)), (1, (640, 1080)), (2, (480, 380)), (0, (480, 900)), (1, (1400, 420))] {
        params.page.store(page);
        shoot(&params, Some((w, h)), &format!("target/sizes/card-{w}x{h}.png"));
    }
    let params = params_of("Ladeira");
    for s in 0..SECTIONS {
        ui::TEST_CARD.store(10 + s as u32, Ordering::Relaxed);
        params.page.store(s as u32 % 3);
        shoot(&params, Some(if s % 2 == 0 { (1120, 700) } else { (640, 1080) }), &format!("target/sizes/of-{s}.png"));
    }
    ui::TEST_CARD.store(0, Ordering::Relaxed);
}

/// Every size a host or a hand can make the window.
#[test]
#[ignore = "writes target/sizes/*.png, to be looked at"]
fn screenshot_sizes() {
    let (kit, group) = (params_of("Ladeira"), params_of("Pixote"));
    strike(&kit, &[(36, 0.9), (42, 0.7), (38, 0.6), (43, 0.8), (50, 0.8), (63, 0.8), (60, 0.7)], 10);
    strike(&group, &[(38, 0.9)], 300);
    for (i, (w, h)) in [(480, 380), (600, 1000), (900, 900), (1400, 420), (640, 1080), (820, 1180), (1180, 820), (640, 480), (800, 600), (1024, 640), (1920, 1080), (480, 900), (375, 812)].into_iter().enumerate() {
        let params = if i % 2 == 0 { &kit } else { &group };
        params.page.store(i as u32 % 3);
        shoot(params, Some((w, h)), &format!("target/sizes/{w}x{h}.png"));
    }
}

#[test]
fn info_and_buses_are_valid() {
    truce_test::assert_valid_info::<Plugin>();
    truce_test::assert_bus_config_instrument::<Plugin>();
    truce_test::assert_no_duplicate_param_ids::<Plugin>();
    truce_test::assert_param_defaults_match::<Plugin>();
    truce_test::assert_au_type_codes_ascii::<Plugin>();
    truce_test::assert_fourcc_roundtrip::<Plugin>();
}

#[test]
fn state_round_trips_and_survives_garbage() {
    truce_test::assert_state_round_trip::<Plugin>();
    truce_test::assert_corrupt_state_no_crash::<Plugin>();
    truce_test::assert_empty_state_no_crash::<Plugin>();
}

/// The colour of the page is saved with the project.
#[test]
fn the_page_is_remembered() {
    let a = BlocoParams::new();
    a.page.store(2);
    let b = BlocoParams::new();
    b.load_persist(&a.serialize_persist());
    assert_eq!(b.page.load(), 2);
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-12).log10()
}

/// `secs` of the engine after `play` has had its way with it, left and right.
fn hear(params: &BlocoParams, fs: f64, secs: f64, block: usize, mut play: impl FnMut(&mut Engine, usize, usize)) -> [Vec<f32>; 2] {
    let c = params.controls();
    let mut e = Engine::new(fs);
    e.set_up(&c);
    let n = (secs * fs) as usize;
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut done = 0;
    while done < n {
        let len = block.min(n - done);
        let beats = done as f64 / fs * 2.0;
        e.begin(&c, Song { playing: true, beats, bar: 4.0 * (beats / 4.0).floor(), meter: 4.0, bpm: 120.0 });
        play(&mut e, done, len);
        let [l, r] = &mut out;
        e.process(&c, &mut l[done..done + len], &mut r[done..done + len]);
        done += len;
    }
    out
}

/// One player, no place, no compressor: a drum as it is.
fn bare() -> Arc<BlocoParams> {
    let p = params_of("Um de Cada");
    for id in [P::Room, P::Glue, P::Output] {
        p.set_plain(id.into(), 0.0);
    }
    p
}

#[test]
fn untouched_it_is_exactly_silent() {
    let r = driver!(Plugin).sample_rate(48_000.0).channels(2).block_size(256).duration(Duration::from_millis(500)).input(InputSource::Silence).run();
    assert!(r.output.iter().flatten().all(|x| *x == 0.0));
}

#[test]
fn a_key_sounds_and_fades() {
    let r = driver!(Plugin)
        .sample_rate(44_100.0)
        .channels(2)
        .block_size(128)
        .duration(Duration::from_millis(9000))
        .script(|s| {
            s.wait_ms(100);
            s.note_on(36, 0.8);
            s.wait_ms(800);
            s.note_off(36);
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 44_100;
    let on = db(rms(&r.output[0][sr / 10..sr / 2]));
    let late = db(rms(&r.output[0][sr * 8..sr * 9]));
    assert!(on > -36.0, "too quiet: {on:.1} dBFS");
    assert!(late < on - 60.0, "does not fade: {on:.1} -> {late:.1}");
}

/// Every key of the map makes a sound of its own section, and no other does.
#[test]
fn every_key_in_the_map_sounds() {
    let params = params_of("Ladeira");
    let c = params.controls();
    let mut e = Engine::new(48_000.0);
    e.set_up(&c);
    let (mut l, mut r) = ([0.0f32; 512], [0.0f32; 512]);
    for note in 0..=127u8 {
        e.panic();
        for _ in 0..16 {
            e.process(&c, &mut l, &mut r);
        }
        e.note_on(note, 0.8, 0);
        let mut p = 0.0f32;
        for _ in 0..20 {
            e.process(&c, &mut l, &mut r);
            p = p.max(peak(&l)).max(peak(&r));
        }
        let mapped = dsp::notes::key(note).is_some();
        assert!((db(p) > -40.0) == mapped, "key {note}: {:.1} dBFS, mapped: {mapped}", db(p));
    }
}

/// Strongest frequency between `lo` and `hi`, by a slow Fourier sum refined
/// with a parabola.
fn loudest(x: &[f32], fs: f64, lo: f64, hi: f64) -> f64 {
    let n = x.len() as f64;
    let mag = |f: f64| {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (k, v) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * k as f64 / n).cos();
            let (s, c) = (std::f64::consts::TAU * f * k as f64 / fs).sin_cos();
            re += w * f64::from(*v) * c;
            im += w * f64::from(*v) * s;
        }
        re.hypot(im)
    };
    let step = 0.4 * fs / n;
    let mut best = (0.0, lo);
    let mut f = lo;
    while f <= hi {
        let m = mag(f);
        if m > best.0 {
            best = (m, f);
        }
        f += step;
    }
    let (a, b, c) = (mag(best.1 - step), best.0, mag(best.1 + step));
    best.1 + 0.5 * step * (a - c) / (a - 2.0 * b + c)
}

/// The drums come out at the pitches they were built for, at any rate, and
/// the rods move them by what they say.
#[test]
fn the_drums_are_in_tune() {
    use crate::dsp::design::{Kind, designs};
    use crate::dsp::drum::{Blow, Drum, Person, Setup};
    use crate::dsp::strike::Stroke;
    let who = Person { cents: 0.0, ring: 1.0, hard: 1.0, reach: 0.0, strength: 1.0 };
    for fs in [44_100.0, 96_000.0] {
        for (kind, want) in [(Kind::FundoII, 58.0), (Kind::FundoI, 66.0), (Kind::Dobra, 120.0), (Kind::Virado, 122.0), (Kind::Repique, 305.0)] {
            for tune in [0.0f32, 3.0] {
                let mut d = Drum::new(&designs()[kind as usize], fs, who, 3);
                d.retune(Setup { tune, ..Setup::default() });
                d.hit(Blow { stroke: Stroke::Open, velocity: 0.15, wait: 0 });
                let mut x = vec![0.0f32; (0.9 * fs) as usize];
                for c in x.chunks_mut(32) {
                    d.play(c, Some(0));
                }
                let want = want * 2f64.powf(f64::from(tune) / 12.0);
                let got = loudest(&x[(0.12 * fs) as usize..(0.62 * fs) as usize], fs, want * 0.8, want * 1.25);
                let cents = 1200.0 * (got / want).log2();
                assert!(cents.abs() < 35.0, "{kind:?} at {fs} Hz, {tune} st: {got:.1} Hz for {want:.1}, {cents:+.0} cents");
            }
        }
    }
}

/// What is left above five kilohertz, sample by sample.
fn treble(x: &[f32]) -> Vec<f32> {
    let mut s = [0.0f32; 6];
    let mut one = |mut x: f32| {
        let (soft, hard) = s.split_at_mut(2);
        for s in soft {
            *s += 0.72 * (x - *s);
            x = *s;
        }
        for d in hard {
            (x, *d) = (x - *d, x);
        }
        x.abs()
    };
    x.iter().map(|x| one(*x)).collect()
}

/// Wires that are tightened under a ringing head stay where they are. Put back
/// to rest, they were flung off it, now and then at twenty times the stroke;
/// they part from it and meet it again when they please, so it takes many
/// moments to know.
#[test]
fn the_wires_can_be_tightened_while_the_head_rings() {
    use crate::dsp::design::{Kind, designs};
    use crate::dsp::drum::{Blow, Drum, Person, Setup};
    use crate::dsp::strike::Stroke;
    let run = |seed: u64, from: f32, to: f32, at: usize| {
        let who = Person { cents: 4.0 * seed as f32, ring: 1.0, hard: 1.0, reach: 1.0, strength: 1.0 };
        let mut d = Drum::new(&designs()[Kind::Caixa as usize], 48_000.0, who, seed);
        d.retune(Setup { wires: from, ..Setup::default() });
        d.hit(Blow { stroke: Stroke::Open, velocity: 0.8, wait: 0 });
        let mut x = vec![0.0f32; 9_600];
        for (i, c) in x.chunks_mut(32).enumerate() {
            if i == at {
                d.retune(Setup { wires: to, ..Setup::default() });
            }
            d.play(c, Some(0));
        }
        x
    };
    for seed in [1, 2, 3] {
        for (a, b) in [(0.45, 1.0), (0.45, 0.1)] {
            let still = [a, b].map(|v| run(seed, v, v, 0));
            for at in (30..200).step_by(17) {
                for (from, to) in [(a, b), (b, a)] {
                    let x = run(seed, from, to, at);
                    let after = |x: &[f32]| peak(&x[32 * at..]);
                    // The head gives when all of them let go of it at once, but
                    // that is no second stroke.
                    let most = 3.0 * after(&still[0]).max(after(&still[1])).max(0.15 * peak(&still[0]));
                    assert!(after(&x) < most, "drum {seed}, wires {from} to {to} after {:.0} ms: {} of at most {most}", at as f32 / 1.5, after(&x));
                }
            }
        }
    }
}

/// Nor do the other screws tick when they are turned while the drum rings.
#[test]
fn a_drum_can_be_tuned_while_it_rings() {
    let fs = 48_000.0;
    let run = |key: u8, id: P, from: f64, to: f64, at: usize| {
        let p = bare();
        p.set_plain(id.into(), from);
        let mut c = p.controls();
        let mut e = Engine::new(fs);
        e.set_up(&c);
        let mut out = vec![0.0f32; 9_600];
        let mut right = [0.0f32; 48];
        for (ms, l) in out.chunks_mut(48).enumerate() {
            if ms == at {
                p.set_plain(id.into(), to);
                c = p.controls();
            }
            let beats = ms as f64 / 500.0;
            e.begin(&c, Song { playing: true, beats, bar: 0.0, meter: 4.0, bpm: 120.0 });
            if ms == 0 {
                e.note_on(key, 0.8, 0);
            }
            e.process(&c, l, &mut right);
        }
        out
    };
    for (key, id, a, b) in [(38u8, P::CaixaRing, 1.0, 0.4), (38, P::CaixaRing, 1.0, 2.0), (38, P::CaixaTune, 0.0, 0.5), (36, P::Fundo2Tune, 0.0, 0.5), (36, P::Fundo2Ring, 1.0, 0.4), (43, P::DobraTune, -3.0, 3.0), (42, P::RepiqueTune, 0.0, 0.5)] {
        let still = [a, b].map(|v| run(key, id, v, v, 0));
        let top = peak(&still[0]);
        assert!(top > 0.01, "key {key} is silent");
        let high = still.each_ref().map(|x| treble(x));
        for at in [27, 35, 48, 61, 77, 100, 131] {
            for (from, to) in [(a, b), (b, a)] {
                let x = run(key, id, from, to, at);
                let w = at * 48..(at + 60) * 48;
                let loud = still.iter().map(|x| peak(&x[w.clone()])).fold(0.10 * top, f32::max);
                assert!(peak(&x[w.clone()]) < 2.0 * loud, "key {key}, {from} to {to} after {at} ms: {loud} -> {}", peak(&x[w.clone()]));
                let least = high.iter().map(|x| peak(&x[(at - 15) * 48..w.end])).fold(0.007 * top, f32::max);
                let seam = peak(&treble(&x)[w.clone()]);
                assert!(seam < 3.0 * least, "key {key}, {from} to {to} after {at} ms, above 5 kHz: {least} -> {seam}");
            }
        }
    }
}

/// Share of the energy above `hz`, dB.
fn bright(x: &[f32], fs: f32, hz: f32) -> f32 {
    let k = 1.0 - (-std::f32::consts::TAU * hz / fs).exp();
    let (mut a, mut b) = (0.0, 0.0);
    let hi: Vec<f32> = x
        .iter()
        .map(|v| {
            a += k * (v - a);
            let y = v - a;
            b += k * (y - b);
            y - b
        })
        .collect();
    db(rms(&hi) / rms(x))
}

/// Nobody told it to: a hard blow is brighter than a soft one, because the
/// mallet stiffens as it is squeezed.
#[test]
fn a_hard_blow_is_brighter() {
    let p = bare();
    for note in [36u8, 43, 63] {
        let hit = |v: f32| {
            hear(&p, 48_000.0, 0.25, 256, |e, at, _| {
                if at == 0 {
                    e.note_on(note, v, 0)
                }
            })
            .map(|x| x)[0]
                .clone()
        };
        let (soft, hard) = (bright(&hit(0.12), 48_000.0, 1200.0), bright(&hit(1.0), 48_000.0, 1200.0));
        assert!(hard > soft + 1.0, "key {note}: soft {soft:.1} dB, hard {hard:.1} dB above 1.2 kHz");
    }
}

/// Eight drums are eight drums, not one drum eight times as loud: the
/// energy adds up, the peaks do not.
#[test]
fn a_section_is_many_drums() {
    let p = bare();
    let play = |n: f64| {
        p.set_plain(P::RepiquePlayers.into(), n);
        p.set_plain(P::Loose.into(), 1.0);
        let x = hear(&p, 48_000.0, 0.6, 256, |e, at, _| {
            if at == 0 {
                e.note_on(42, 0.7, 0)
            }
        });
        (db(rms(&x[0])), db(peak(&x[0])))
    };
    let (one, eight) = (play(1.0), play(8.0));
    let (energy, top) = (eight.0 - one.0, eight.1 - one.1);
    eprintln!("eight repiques against one: energy {energy:+.1} dB, peak {top:+.1} dB");
    assert!((3.0..13.0).contains(&energy), "energy of eight against one: {energy:+.1} dB (9 if nobody listens to anybody)");
    assert!(top < 15.0, "peak of eight against one: {top:+.1} dB (18 would be eight copies)");
}

/// Somebody answers the moment the key goes down, however loose the section.
#[test]
fn the_first_player_is_on_time() {
    let p = params_of("Arrastão");
    for note in [36u8, 38, 42, 43, 50, 60, 63] {
        let x = hear(&p, 48_000.0, 0.2, 64, |e, at, _| {
            if at == 0 {
                e.note_on(note, 0.9, 0)
            }
        });
        let first = x[0].iter().zip(&x[1]).position(|(l, r)| l.abs().max(r.abs()) > 1e-4).expect("no sound");
        assert!(first < 72, "key {note}: first sound after {:.2} ms", first as f64 / 48.0);
    }
}

/// The same groove whatever the host's block size.
#[test]
fn block_size_does_not_change_the_music() {
    let p = params_of("Ladeira");
    let groove: Vec<(usize, u8, f32)> = (0..24).map(|k| (977 + 5231 * k / 2, [36u8, 38, 42, 43, 41, 63, 46, 50][k % 8], 0.4 + 0.02 * k as f32)).collect();
    let play = |block: usize| hear(&p, 48_000.0, 1.6, block, |e, at, len| groove.iter().filter(|g| (at..at + len).contains(&g.0)).for_each(|g| e.note_on(g.1, g.2, (g.0 - at) as u32)));
    let want = play(512);
    for block in [32usize, 64, 100, 333, 2048] {
        let got = play(block);
        let diff: Vec<f32> = got[0].iter().zip(&want[0]).map(|(a, b)| a - b).collect();
        let (e, m) = (db(rms(&diff)), db(rms(&want[0])));
        assert!(e < m - 90.0, "blocks of {block}: difference {e:.1} dB against {m:.1} dB");
    }
}

/// The same loudness at any sample rate.
#[test]
fn sample_rate_does_not_change_the_level() {
    let p = bare();
    for note in [36u8, 42, 38, 63, 62] {
        let play = |fs: f64| {
            db(rms(&hear(&p, fs, 0.8, 256, |e, at, _| {
                if at == 0 {
                    e.note_on(note, 0.7, 0)
                }
            })[0]))
        };
        let want = play(48_000.0);
        for fs in [44_100.0, 88_200.0, 96_000.0, 192_000.0] {
            let got = play(fs);
            assert!((got - want).abs() < 2.0, "key {note} at {fs} Hz: {got:.1} dB against {want:.1} dB");
        }
    }
}

#[test]
fn panic_silences_everything_at_once() {
    let r = driver!(Plugin)
        .sample_rate(48_000.0)
        .channels(2)
        .block_size(64)
        .duration(Duration::from_millis(1600))
        .script(|s| {
            s.wait_ms(900);
            s.note_on(59, 1.0);
            s.wait_ms(100);
            s.cc(120, 0.0); // All Sound Off
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 48_000;
    assert!(rms(&r.output[0][sr * 92 / 100..sr * 99 / 100]) > 0.01, "nothing sounding before the panic");
    assert!(r.output[0][sr + 128..].iter().all(|x| *x == 0.0), "something survived it");
}

/// In a kit a key is a blow, held or not. In a rhythm it is a part, for as
/// long as it is held, and one the pedal can hold.
#[test]
fn a_group_plays_while_its_key_is_down() {
    let run = |rhythm: f64, pedal: f32| {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .bpm(120.0)
            .set_param(P::Rhythm, rhythm / 12.0)
            .duration(Duration::from_millis(8000))
            .script(move |s| {
                s.cc(64, pedal);
                s.note_on(36, 0.8);
                s.wait_ms(2000);
                s.note_off(36);
                s.wait_ms(1900);
                s.cc(64, 0.0);
            })
            .run();
        let sr = 48_000;
        [sr / 2..2 * sr, 3 * sr..sr * 39 / 10, 7 * sr..8 * sr].map(|k| db(rms(&r.output[0][k])))
    };
    let [on, off, _] = run(0.0, 0.0);
    assert!(off < on - 12.0, "a blow went on: {on:.1} {off:.1}");
    let [on, off, _] = run(1.0, 0.0);
    assert!(on > -30.0 && off < on - 12.0, "the group did not stop: {on:.1} {off:.1}");
    let [on, held, after] = run(1.0, 1.0);
    assert!(held > on - 3.0 && after < on - 25.0, "the pedal: {on:.1} {held:.1} {after:.1}");
}

/// Whoever comes in, comes in where the host is.
#[test]
fn the_group_comes_in_where_the_host_is() {
    // Fundo I alone: seconds until it is heard, the host starting at `beats`.
    let first = |beats: f64, meter: (u8, u8)| {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .transport(TransportSpec { playing: true, bpm: 120.0, position_beats: beats, time_signature: meter })
            .set_param(P::Rhythm, 1.0 / 12.0)
            .set_param(P::Loose, 0.0)
            .duration(Duration::from_millis(2500))
            .script(|s| s.note_on(50, 0.8))
            .run();
        r.output[0].iter().position(|x| x.abs() > 0.01).expect("a fundo") as f64 / 48_000.0
    };
    let steps: Vec<usize> = (0..16).filter(|s| crate::dsp::roda::RHYTHMS[0].at(crate::dsp::design::Kind::FundoI, 1, *s / 4, *s % 4 * 12) != b'.').collect();
    for beats in [0.0, 0.6, 32.0, 33.7] {
        for meter in [(4, 4), (2, 4)] {
            let want = steps.iter().map(|s| (0.25 * *s as f64 - beats).rem_euclid(4.0) * 0.5).fold(9.0, f64::min);
            let got = first(beats, meter);
            assert!((got - want).abs() < 0.02, "from beat {beats}: {got:.3} s against {want:.3} s");
        }
    }
}

/// The mod wheel is the leader's fist: heads stop ringing while it is closed.
#[test]
fn the_wheel_is_a_fist() {
    let run = |cc: f32| {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .duration(Duration::from_millis(900))
            .script(move |s| {
                s.note_on(36, 0.9);
                s.wait_ms(200);
                s.cc(1, cc);
            })
            .run();
        db(rms(&r.output[0][33_600..43_200]))
    };
    let (open, closed) = (run(0.0), run(1.0));
    assert!(closed < open - 25.0, "open {open:.1} dB, closed {closed:.1} dB");
}

/// What the editor asks for is played, once.
#[test]
fn the_editor_can_strike() {
    let ui = UiShared::default();
    let mut seen = ui.count();
    ui.ask(42, 0.5, false);
    ui.ask(36, 1.0, true);
    let mut got = Vec::new();
    ui.answer(&mut seen, |n, v, pad| got.push((n, (v * 127.0).round() as u32, pad)));
    ui.answer(&mut seen, |n, v, pad| got.push((n, (v * 127.0).round() as u32, pad)));
    assert_eq!(got, [(42, 63, false), (36, 127, true)]);
}

#[test]
fn process_is_allocation_free() {
    assert_no_audio_alloc(|| {
        driver!(Plugin)
            .duration(Duration::from_millis(260))
            .script(|s| {
                s.note_on(59, 1.0);
                s.note_on(39, 0.9);
                s.wait_ms(30);
                // Everything that makes a drum be set up again.
                for id in [P::CaixaRing, P::Distance, P::Loose, P::Room, P::Glue] {
                    s.set_param(id, 0.9);
                }
                s.set_param(P::CaixaTune, -4.0);
                s.set_param(P::Fundo2Ring, 0.3);
                s.set_param(P::TimbauAttack, 4.0);
                s.set_param(P::RepiquePlayers, 12.0);
                s.set_param(P::BacurinhaSide, -1.0);
                s.set_param(P::Place, 3.0);
                s.note_on(38, 0.8);
                s.note_on(42, 0.8);
                s.wait_ms(80);
                s.cc(1, 0.7);
                s.note_on(62, 0.8);
                s.set_param(P::DobraOn, 0.0);
                s.wait_ms(60);
                s.cc(120, 0.0);
                s.wait_ms(20);
                s.note_on(36, 0.8);
            })
            .run()
    });
}

/// The checker above is really on (CI builds with `rt-paranoid`).
#[cfg(feature = "rt-paranoid")]
#[test]
fn the_rt_checker_is_active() {
    assert!(truce_core::rt::is_active());
}

#[test]
fn extreme_settings_stay_finite_and_bounded() {
    for (tune, ring, attack) in [(7.0, 3.0, 10.0), (-7.0, 3.0, 0.1), (7.0, 0.15, 10.0), (-7.0, 0.15, 10.0)] {
        let p = params_of("Arrastão");
        for s in params::SECTION_IDS {
            for (id, x) in [(s.tune, tune), (s.ring, ring), (s.attack, attack), (s.level, 12.0), (s.players, 12.0)] {
                p.set_plain(id.into(), x);
            }
        }
        for (id, x) in [(P::Room, 1.0), (P::Glue, 1.0), (P::Output, 12.0), (P::Distance, 0.0), (P::Loose, 2.0)] {
            p.set_plain(id.into(), x);
        }
        for fs in [44_100.0, 48_000.0, 96_000.0] {
            let x = hear(&p, fs, 0.5, 256, |e, at, _| {
                if at % 1024 == 0 {
                    (35..=81).for_each(|n| e.note_on(n, 1.0, 0))
                }
            });
            for v in x.iter().flatten() {
                assert!(v.is_finite() && v.abs() < 1.0, "tune {tune} ring {ring} attack {attack} at {fs}: {v}");
            }
        }
    }
}

#[test]
fn every_preset_sounds_and_stays_bounded() {
    for p in presets::library() {
        let params = params_of(&p.name);
        let x = hear(&params, 48_000.0, 1.5, 256, |e, at, _| {
            if p.category == "Rhythm" {
                if at == 0 {
                    e.note_on(40, 0.8, 0);
                }
            } else if at % 12_288 == 0 {
                for n in [36u8, 38, 42, 43, 50, 60, 63] {
                    e.note_on(n, 0.8, 0);
                }
            }
        });
        let (level, top) = (db(rms(&x[0])), peak(&x[0]).max(peak(&x[1])));
        assert!(x.iter().flatten().all(|v| v.is_finite()) && top < 1.0, "{}: peak {top}", p.name);
        assert!((-34.0..-8.0).contains(&level), "{}: {level:.1} dBFS", p.name);
    }
}

/// With nothing ringing the engine stops computing and gives exact zeros; a
/// key wakes it at once.
#[test]
fn a_silent_bloco_sleeps_and_wakes_on_a_key() {
    let p = params_of("Praça");
    let c = p.controls();
    let mut e = Engine::new(48_000.0);
    e.set_up(&c);
    let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
    e.note_on(59, 1.0, 0);
    for _ in 0..200 {
        e.process(&c, &mut l, &mut r);
    }
    assert!(!e.is_asleep(), "asleep in the middle of it");
    let mut secs = 1.0;
    while !e.is_asleep() {
        e.process(&c, &mut l, &mut r);
        secs += 256.0 / 48_000.0;
        assert!(secs < 14.0, "still awake after {secs:.0} s: {}", e.awake());
    }
    e.process(&c, &mut l, &mut r);
    assert!(l.iter().chain(&r).all(|v| *v == 0.0));
    e.note_on(36, 0.7, 0);
    e.process(&c, &mut l, &mut r);
    assert!(peak(&l) > 1e-3 && !e.is_asleep());
}

/// How fast it runs (analysis).
/// `cargo test --release --lib speed -- --ignored --nocapture`
#[test]
#[ignore = "prints timings"]
fn speed() {
    for name in ["Um de Cada", "Estúdio", "Ladeira", "Terça-feira", "Arrastão"] {
        let p = params_of(name);
        let t = std::time::Instant::now();
        let mut k = 0;
        hear(&p, 48_000.0, 10.0, 256, |e, at, _| {
            if at / 256 % 32 == 0 {
                for n in [[36u8, 38, 42, 63, 60], [38, 42, 43, 62, 50], [41, 38, 42, 63, 60], [39, 46, 43, 64, 52]][k % 4] {
                    e.note_on(n, 0.8, 0);
                }
                k += 1;
            }
        });
        eprintln!("{name}: {:.1}x real time", 10.0 / t.elapsed().as_secs_f64());
    }
}

/// Where the solved modes end and the drawn ones begin (analysis).
#[test]
#[ignore = "prints the voices"]
fn voices() {
    use crate::dsp::design::{Part, designs};
    for d in designs() {
        let of = |p: Part| {
            let mut f: Vec<f64> = d.voices.iter().filter(|v| v.part == p).map(|v| v.f).collect();
            f.sort_by(f64::total_cmp);
            if f.is_empty() { "none".into() } else { format!("{} from {:.0} to {:.0} Hz", f.len(), f[0], f[f.len() - 1]) }
        };
        eprintln!("{:?}: low {}, high {}, under {}, shell {}", d.kind, of(Part::Low), of(Part::High), of(Part::Under), of(Part::Shell));
        let mut low: Vec<_> = d.voices.iter().filter(|v| v.part == Part::Low).collect();
        low.sort_by(|a, b| a.f.total_cmp(&b.f));
        eprintln!("  tension {:.0} N/m, waves at {:.0} m/s: {}", d.tension, d.wave, low.iter().take(14).map(|v| format!("({},·) {:.0} Hz {:.2} s", v.m, v.f, 6.91 / v.alpha)).collect::<Vec<_>>().join("  "));
    }
}

/// The voices that carry furthest, for one blow where it usually lands
/// (analysis).
#[test]
#[ignore = "prints the voices"]
fn loud_voices() {
    use crate::dsp::design::{Kind, designs};
    use crate::dsp::strike::{Stroke, touch};
    for (k, s) in [(Kind::Repique, Stroke::Open), (Kind::Repique, Stroke::Accent), (Kind::Bacurinha, Stroke::Open), (Kind::Timbau, Stroke::Open), (Kind::Timbau, Stroke::Slap)] {
        let d = &designs()[k as usize];
        let t = touch(d, s);
        let mut v: Vec<(f64, f64, f64, usize, String)> = d
            .voices
            .iter()
            .map(|v| {
                let mut e = 0.0;
                for i in 0..24 {
                    let th = f64::from(i) * 0.7;
                    let r = t.at + t.wander * (f64::from(i % 7) - 3.0) / 2.5;
                    e += d.shape(v, r.clamp(0.0, 0.97), th, t.patch, t.line).powi(2) / 24.0;
                }
                // Level as heard over a tenth of a second.
                let w = std::f64::consts::TAU * v.f;
                (20.0 * (e.sqrt() * v.far.abs() * w / v.alpha.max(10.0).sqrt()).log10(), v.f, 6.91 / v.alpha, v.m, format!("{:?}", v.part))
            })
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let top = v[0].0;
        eprintln!("{k:?} {s:?}: {}", v.iter().take(16).map(|x| format!("{:.0}Hz {:.0}dB {:.2}s m{} {}", x.1, x.0 - top, x.2, x.3, x.4)).collect::<Vec<_>>().join(" | "));
    }
}

/// What the pieces cost (analysis).
#[test]
#[ignore = "prints timings"]
fn costs() {
    use crate::dsp::bank;
    use crate::dsp::design::{ALL, designs};
    use crate::dsp::drum::{Blow, Drum, Person, Setup};
    use crate::dsp::simd::Simd;
    use crate::dsp::strike::Stroke;
    let who = Person { cents: 0.0, ring: 1.0, hard: 1.0, reach: 1.0, strength: 1.0 };
    let us = |n: usize, t: std::time::Instant| t.elapsed().as_secs_f64() * 1e6 / n as f64;
    for kind in ALL {
        let mut d = Drum::new(&designs()[kind as usize], 48_000.0, who, 3);
        let mut x = [0.0f32; 32];
        // A blow: landing, then the first 32 samples, then ringing.
        let (mut land, mut touch, mut ring) = (0.0, 0.0, 0.0);
        for k in 0..200 {
            d.hit(Blow { stroke: Stroke::Open, velocity: 0.7, wait: 0 });
            let t = std::time::Instant::now();
            d.play(&mut x[..1], Some(0));
            land += us(200, t);
            let t = std::time::Instant::now();
            d.play(&mut x, Some(0));
            touch += us(200, t);
            for _ in 0..60 {
                d.play(&mut x, Some(0));
            }
            let t = std::time::Instant::now();
            d.play(&mut x, Some(0));
            ring += us(200, t);
            let _ = k;
        }
        let t = std::time::Instant::now();
        for k in 0..200 {
            d.retune(Setup { tune: k as f32 * 0.01, ..Setup::default() });
        }
        let tune = us(200, t);
        let t = std::time::Instant::now();
        for k in 0..200 {
            d.retune(Setup { wires: k as f32 * 0.005, ..Setup::default() });
        }
        eprintln!("{kind:?}: land {land:.1} us, touched {touch:.2} us per 32, ringing {ring:.2} us per 32 (667 us of time), retune {tune:.1} us, wires {:.1} us", us(200, t));
    }
    let mut b = bank::Block::row(crate::dsp::design::N);
    for i in 0..crate::dsp::design::N {
        let (b, i) = (&mut b[i / bank::WIDE], i % bank::WIDE);
        b.tune(i, 50.0 + 60.0 * i as f64, 5.0, 1.0, 48_000.0);
        b.c[i] = 1.0;
    }
    let simd = Simd::detect();
    bank::set_tension(simd, &mut b, 1.0);
    bank::leap(simd, &mut b, 0.0);
    b[0].v[3] = 1.0;
    let mut x = [0.0f32; 32];
    let t = std::time::Instant::now();
    for _ in 0..20_000 {
        bank::run(simd, &mut b, crate::dsp::design::N / 8, 0.0, &mut x);
    }
    eprintln!("bank alone: {:.2} us per 32", us(20_000, t));
}
