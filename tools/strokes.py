#!/usr/bin/env python3
"""Cut isolated strokes out of solo recordings, for tools/ddsp_fit.py.

    strokes.py <out dir> <min gap s> <max strokes> <wav> [<wav> …]

A stroke is kept when nothing is heard just before it (30 dB down) and it
does not clip. Onsets come from the rise of the log energy.
"""
import sys, os
import numpy as np, soundfile as sf
from scipy.signal import find_peaks

def onsets(x, sr, hop=.002, win=.006, rise=6., gap=.07):
    h, w = int(hop*sr), int(win*sr)
    c = np.cumsum(np.concatenate([[0], x*x])); i = np.arange((len(x)-w)//h)*h
    e = 10*np.log10(c[i+w]-c[i]+1e-12); d = np.maximum(0, e[3:]-e[:-3])
    return [(p+2)*h for p in find_peaks(d, height=rise, distance=int(gap/hop))[0]]

def main(out, gap, most, files):
    os.makedirs(out, exist_ok=True); got = []
    for f in files:
        x, sr = sf.read(f, always_2d=True); x = x.mean(1); on = onsets(x, sr)
        for a, b in zip(on, on[1:]+[len(x)]):
            if b-a < gap*sr: continue
            s = x[max(0, a-int(.004*sr)):b-int(.006*sr)]; pk = np.abs(s).max()
            before = np.abs(x[max(0, a-int(.03*sr)):max(1, a-int(.005*sr))]).max()
            if pk < .03 or pk > .98 or before > pk*.035: continue
            first = int(np.argmax(np.abs(s) > .05*pk)); got.append((pk, s[max(0, first-int(.001*sr)):], sr, f))
    got.sort(key=lambda g: -g[0])
    keep = got if len(got) <= most else [got[int(i)] for i in np.linspace(0, len(got)-1, most)]
    for i, (pk, s, sr, f) in enumerate(keep): sf.write(f'{out}/{i:03d}.wav', s, sr)
    print(f'{out}: {len(keep)} of {len(got)} strokes')
if __name__ == '__main__': main(sys.argv[1], float(sys.argv[2]), int(sys.argv[3]), sys.argv[4:])
