#!/usr/bin/env python3
"""Hold the engine's own strokes against recorded ones, band by band.

    closed_loop.py                 the table in docs/ACOUSTICS.md
    closed_loop.py --fit 3 [arm]   move `colour()` in src/dsp/design.rs towards
                                   the recordings, rebuilding each time

Recorded strokes are cut by tools/strokes.py into reference/strokes/<name>/
(not in the repository: see docs/RESEARCH.md for where they come from).
`name@k` plays a reference k times as fast, which is what a drum k times
smaller sounds like. `a+b` is a below 250 Hz and b from there up: a telephone
hears the stick of a surdo and not its floor. `a,b` is the middle of both."""
import glob, os, re, subprocess, sys, tempfile
import numpy as np, soundfile as sf
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
RENDER, REF, DESIGN = (os.path.join(ROOT, p) for p in ('target/release/tambook-render', 'reference/strokes', 'src/dsp/design.rs'))
HZ = np.array([60, 120, 250, 500, 1000, 1800, 3000, 5000, 8000, 11000.])
EDGE = np.concatenate([[42], np.sqrt(HZ[:-1]*HZ[1:]), [np.sqrt(11000*15000)]])
ARMS = {  # line of colour(), limits, and which strokes speak for it
    'repique': ('Kind::Repique | Kind::Bacurinha =>', (-18, 24), [('Repique', 'Open', 'ba_repique_a,ba_repique_b,ba_repique_c', 1.)]),
    'caixa': ('Kind::Caixa =>', (-24, 14), [('Caixa', 'Open', 'caixa', 1.)]),
    'timbau': ('Kind::Timbau =>', (-10, 10), [('Timbau', 'Open', 'ba_open', .5), ('Timbau', 'Slap', 'ba_slap', .5)]),
    'fundo': ('Kind::FundoII | Kind::FundoI =>', (-9, 14), [('FundoII', 'Open', 'gusurdo@.682+ba_fundo_a,ba_fundo_b', .5), ('FundoI', 'Open', 'gusurdo@.776+ba_fundo_a,ba_fundo_b', .5)]),
    'dobra': ('Kind::Dobra | Kind::Virado =>', (-9, 12), [('Dobra', 'Open', 'tom@1.349+ba_dobra', .5), ('Virado', 'Open', 'tom@1.37+ba_dobra', .5)]),
}
def load(p):
    x, sr = sf.read(p, always_2d=True); return x.mean(1), sr
def bands(x, sr, t0=0., t1=.10):
    e = np.abs(x); o = max(0, int(np.argmax(e > .05*e.max()))-int(.001*sr)); s = x[o+int(t0*sr):o+int(t1*sr)]
    w = np.ones(len(s)); k = int(.02*sr); w[-k:] = np.linspace(1, 0, k); n = 1 << 15
    X = np.abs(np.fft.rfft(s*w, n))**2; f = np.arange(len(X))*sr/n
    return np.array([10*np.log10(X[(f >= a) & (f < b)].sum()+1e-14) for a, b in zip(EDGE[:-1], EDGE[1:])])
def level(L): return L-10*np.log10((10**(L/10)).sum(-1, keepdims=True))
def middle(xs): return level(np.median(level(np.array([bands(x, sr) for x, sr in xs])), 0))
def recorded(name):
    name, _, k = name.partition('@'); return [(x, int(sr*float(k or 1))) for x, sr in map(load, sorted(glob.glob(f'{REF}/{name}/*.wav')))]
def target(ref):
    low, _, high = ref.rpartition('+'); each = lambda names: level(np.mean([middle(recorded(n)) for n in names.split(',')], 0)); r = each(high)
    if low: l = each(low); r = level(np.concatenate([l[:2], r[2:]+l[2]-r[2]]))
    return r
def model(kind, stroke, speeds=(.55, .8), n=24):
    out = []
    with tempfile.TemporaryDirectory() as d:
        for v in speeds:
            for seed in range(1, n+1):
                subprocess.run([RENDER, 'one', d+'/x.wav', kind, stroke, str(v), '0.6', '0.5', str(seed)], check=True, stderr=subprocess.DEVNULL); out.append(load(d+'/x.wav'))
    return out
def table():
    print('| Stroke | | '+' | '.join(f'{h:.0f}' for h in HZ)+' | mean error |\n|---|---|'+'---|'*11)
    for _, _, strokes in ARMS.values():
        for kind, stroke, ref, _ in strokes+([('Timbau', 'Bass', 'ba_bass', 0)] if strokes[0][0] == 'Timbau' else []):
            r, m = target(ref), middle(model(kind, stroke)); ok = r > -36; num = lambda L: ' | '.join(f'{x:.0f}' for x in L)
            print(f'| {kind} {stroke} | recorded | {num(r)} | |\n| | model | {num(m)} | {np.abs(r-m)[ok].mean():.1f} dB |')
def fit(rounds, arms):
    for it in range(rounds):
        for arm in arms:
            key, lim, strokes = ARMS[arm]; d = np.zeros(10)
            for kind, stroke, ref, w in strokes:
                r = target(ref); d += w*np.where(r > -55, r-middle(model(kind, stroke)), 0)
            s = open(DESIGN).read(); i = s.index(key+' [', s.index('fn colour('))+len(key)+2; j = s.index(']', i)
            c = np.array([float(x) for x in s[i:j].split(',')]); c = np.clip(c+.7*np.clip(d-.5*d[3:7].mean(), -9, 9), *lim)
            open(DESIGN, 'w').write(s[:i]+', '.join(f'{x:.1f}' for x in c)+s[j:]); print(it, arm, 'off by', ' '.join(f'{x:.0f}' for x in d), '->', ', '.join(f'{x:.1f}' for x in c), flush=True)
        subprocess.run(['cargo', 'build', '--release', '--bin', 'tambook-render'], cwd=ROOT, check=True, stderr=subprocess.DEVNULL)
if __name__ == '__main__':
    if '--fit' in sys.argv:
        i = sys.argv.index('--fit'); fit(int(sys.argv[i+1]), sys.argv[i+2:] or list(ARMS))
    else: table()
