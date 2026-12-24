#!/usr/bin/env python3
"""How far is a tail from the best there is: noise that only fades?

Sixty seconds of a place, one clap every four, by tambook-render, and next to
them noise that dies at the same rate, which has no colour, no flutter and no
sides in common. Prints the table in docs/ACOUSTICS.md.

colour   how uneven the fine spectrum of the tail is, dB (deviation around its
         own outline); noise has 5 to 5.5 by nature
peaks    how far its highest half per cent stands above what noise would do, dB
flutter  how much the envelope repeats itself, 12 to 250 ms
echoes   density 120 to 300 ms after the clap, 1 being noise (Abel and Huang)
sides    how alike left and right are, 0 to 1"""
import os, subprocess, tempfile
import numpy as np, soundfile as sf
from scipy import signal
from scipy.special import erfc
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); RENDER = os.path.join(ROOT, 'target/release/tambook-render')
FS = 48000; HITS = 14
BANDS = [(200, 400), (400, 800), (800, 1600), (1600, 3200), (3200, 6400)]
SOS = {b: signal.butter(4, b, 'bandpass', fs=FS, output='sos') for b in BANDS+[(60, 120)]}
def t60(x):
    e = np.cumsum((x[::-1]**2).sum(1))[::-1]; d = 10*np.log10(e/e[0]+1e-15); t = np.arange(len(d))/FS; k = (d < -5) & (d > -35)
    return -60/np.polyfit(t[k], d[k], 1)[0]
def echoes(x, w=960):
    h = np.hanning(w+1)[:-1]; h /= h.sum(); out = []
    for c in range(int(.12*FS)-w//2, int(.30*FS)-w//2, 240):
        s = x[c:c+w]; out.append(h[np.abs(s) > np.sqrt((h*s*s).sum())].sum()/erfc(1/np.sqrt(2)))
    return np.mean(out)
def study(y):
    T, colour, peaks, flutter, sides = [], [], [], [], []
    for b in BANDS:
        z = signal.sosfiltfilt(SOS[b], y, axis=0); T.append(t60(z)); a, c = int((.12+.10*T[-1])*FS), int((.12+.62*T[-1])*FS)
        w = z[a:c]*np.exp(6.9078*np.arange(c-a)/FS/T[-1])[:, None]; w /= w.std(0)  # as if it did not fade
        P = np.abs(np.fft.rfft(w*np.hanning(len(w))[:, None], axis=0))**2; f = np.fft.rfftfreq(len(w), 1/FS); k = (f > b[0]*1.12) & (f < b[1]/1.12)
        for p in P[k].T:
            n = max(9, int(.12*len(p))) | 1; ones = np.ones(n); q = p/(np.convolve(p, ones, 'same')/np.convolve(np.ones(len(p)), ones, 'same'))
            colour.append(np.std(10*np.log10(q+1e-9))); peaks.append(10*np.log10(np.sort(q)[-max(1, len(q)//200):].mean()/np.log(200)))
        e = signal.decimate(np.abs(signal.hilbert(w[:, 0]))**2, 48, ftype='fir'); e -= e.mean(); r = np.correlate(e, e, 'full')[len(e)-1:]; flutter.append(np.abs(r[12:250]/r[0]).max())
        X, Y = [signal.stft(w[:, m], FS, nperseg=1024)[2] for m in (0, 1)]; g = np.fft.rfftfreq(1024, 1/FS); g = (g > b[0]) & (g < b[1])
        sides.append(np.mean(np.abs((X[g]*np.conj(Y[g])).mean(1))/np.sqrt((np.abs(X[g])**2).mean(1)*(np.abs(Y[g])**2).mean(1))))
    return T, [t60(signal.sosfiltfilt(SOS[(60, 120)], y, axis=0)), T[1], T[4], np.mean(colour), np.mean(peaks), np.mean(flutter), echoes(y[:, 0]), np.mean(sides)]
if __name__ == '__main__':
    print('| Place | | T60 at 90 Hz | 600 Hz | 4.5 kHz | Colour | Peaks | Flutter | Echoes | Sides |\n'+'|---'*10+'|'); rng = np.random.default_rng(5); t = np.arange(4*FS)/FS
    for place in ('Studio', 'Street', 'Square', 'Court'):
        with tempfile.TemporaryDirectory() as d:
            subprocess.run([RENDER, 'place', d+'/x.wav', place], check=True); x, _ = sf.read(d+'/x.wav')
        hits = [study(x[64+k*4*FS:64+(k+1)*4*FS]) for k in range(HITS)]; T = np.mean([h[0] for h in hits], 0); best = []
        for _ in range(HITS): best.append(study(sum(signal.sosfilt(SOS[b], rng.standard_normal((4*FS, 2)), axis=0)*np.exp(-6.9078*t/Tb)[:, None] for b, Tb in zip(BANDS, T))))
        for who, h in (('Tambook', hits), ('noise', best)):
            m = np.mean([q[1] for q in h], 0); print(f'| {place if h is hits else ""} | {who} | '+(' | '.join(f'{v:.2f} s' if h is hits else 'the same' for v in m[:3]))+f' | {m[3]:.1f} dB | {m[4]:+.1f} dB | {m[5]:.2f} | {m[6]:.2f} | {m[7]:.2f} |')
