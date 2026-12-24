#!/usr/bin/env python3
"""Fit what the physics cannot know, by gradient descent through the drum.

The modes, their shapes and how much air each one moves come from the solver
(`tambook-render dump …`). What a data sheet does not say is how fast the
material eats each frequency and how a microphone in a room colours the
rest. Here the same bank of resonators is written in PyTorch, driven by
contact pulses of unknown length, and its sound is pushed towards real
strokes through a multi-resolution spectral loss (Engel et al., DDSP, 2020;
Shier et al., 2023, for drums). What moves:

    b1 b2 b3   loss of the head, α = b1 + b2 f + b3 f²
    out        how much of the computed radiation damping is real
    eq         colour, dB at 10 frequencies
    τ, g       length of each blow and its level (thrown away)
    noise      with NOISE=1: level and decay of what no mode explains, per band

    ddsp_fit.py <modes.json> <stroke dir> [steps] [b1 b2 b3 as dumped]
"""
import sys, json, glob
import numpy as np, soundfile as sf, torch
torch.set_num_threads(2); torch.manual_seed(1)
import os
NOISE = os.environ.get('NOISE', '0') == '1'
SR, DUR = 44100, .42
N = int(SR*DUR); T = torch.arange(N)/SR
NODES = torch.tensor([60., 120, 250, 500, 1000, 1800, 3000, 5000, 8000, 11000])

def mel(sr, n, bands, lo=45, hi=11500):
    m = lambda f: 2595*np.log10(1+f/700); im = lambda z: 700*(10**(z/2595)-1)
    e = im(np.linspace(m(lo), m(hi), bands+2)); f = np.arange(n//2+1)*sr/n
    W = np.maximum(0, np.minimum((f[None]-e[:-2, None])/(e[1:-1]-e[:-2])[:, None], (e[2:, None]-f[None])/(e[2:]-e[1:-1])[:, None]))
    keep = W.sum(1) > 0; return torch.tensor(W[keep], dtype=torch.float32)
RES = [(4096, 512, 40), (1024, 256, 36), (256, 64, 18)]
WIN = [torch.hann_window(n) for n, _, _ in RES]; MEL = [mel(SR, n, b) for n, _, b in RES]
def views(x):
    out = []
    for (n, h, _), w, M in zip(RES, WIN, MEL):
        S = torch.stft(x, n, h, window=w, center=True, pad_mode='constant', return_complex=True).abs()**2
        out.append(torch.log(M @ S/n + 1e-9))
    return out

def load(d):
    X = []
    for p in sorted(glob.glob(d+'/*.wav')):
        x, sr = sf.read(p); assert sr == SR
        x = x[:N]; live = len(x); y = np.zeros(N, np.float32); y[:live] = x/np.abs(x).max(); X.append((y, live))
    return torch.tensor(np.array([x for x, _ in X])), [l for _, l in X]

def main(modes, strokes, steps=400, b=(2., .004, .8e-6)):
    J = json.load(open(modes)); X, live = load(strokes); S = len(X)
    t = lambda k: torch.tensor(J[k], dtype=torch.float32)
    f, far, near, out, air, part, al = t('f'), t('far'), t('near'), t('alpha_out'), t('alpha_air'), t('part'), t('alpha')
    blows = torch.tensor(J['blows'], dtype=torch.float32); blows = blows[torch.arange(S) % len(blows)]
    ok = (f < 11500) & (part < 2); f, far, near, out, air, al, blows = f[ok], far[ok], near[ok], out[ok], air[ok], al[ok], blows[:, ok]
    was = b[0]+b[1]*f+b[2]*f*f; share = ((al-out-air)/was).clamp(0, 1.2)
    w = 2*np.pi*f; ph = torch.rand(S, len(f))*2*np.pi
    C = torch.cos(w[None, :, None]*T[None, None, :]+ph[:, :, None])
    P = dict(b=torch.log(torch.tensor(b, dtype=torch.float32)), out=torch.zeros(()), eq=torch.zeros(len(NODES)), tau=torch.full((S,), np.log(4e-4)), g=torch.zeros(S), mic=torch.zeros(()),
             ng=torch.full((6,), -5. if NOISE else -14.), nd=torch.full((6,), np.log(30.)))
    P = {k: v.clone().requires_grad_(True) for k, v in P.items()}
    edges = [0, 400, 1000, 2200, 4500, 8000, 11500]; F = torch.fft.rfftfreq(N, 1/SR); noise = []
    for lo, hi in zip(edges[:-1], edges[1:]): noise.append(torch.fft.irfft(torch.fft.rfft(torch.randn(S, N))*((F >= lo) & (F < hi)), N))
    noise = torch.stack([z/z.std() for z in noise])
    Y = views(X); mask = []
    for (n, h, _), y in zip(RES, Y):
        m = torch.zeros(S, 1, y.shape[-1])
        for s, l in enumerate(live): m[s, 0, :max(1, (l-n//4)//h)] = 1
        mask.append(m)
    lf = torch.log(f); ln = torch.log(NODES)
    def eq_at(e):
        i = torch.clamp(torch.searchsorted(ln, lf)-1, 0, len(ln)-2); u = ((lf-ln[i])/(ln[i+1]-ln[i])).clamp(0, 1); return 10**((e[i]*(1-u)+e[i+1]*u)/20)
    def synth():
        bb = torch.exp(P['b']); a = share*(bb[0]+bb[1]*f+bb[2]*f*f)+torch.exp(P['out'])*out+air
        m = torch.sigmoid(P['mic']); c = (m*far+(1-m)*near)*eq_at(P['eq'])
        H = 1/(1+(f[None]*torch.exp(P['tau'])[:, None]/.55)**2)
        A = c[None]*w[None]*blows*H; A = A/(A.pow(2).sum(1, keepdim=True).sqrt()+1e-9)
        y = torch.einsum('si,it,sit->st', A, torch.exp(-a[:, None]*T[None]), C)
        nz = (torch.exp(P['ng'])[:, None, None]*torch.exp(-torch.exp(P['nd'])[:, None]*T[None])[:, None, :]*noise).sum(0)
        return torch.exp(P['g'])[:, None]*(y+nz), a
    opt = torch.optim.Adam([dict(params=[P[k]], lr=r) for k, r in dict(b=.03, out=.03, eq=.25, tau=.05, g=.04, mic=.05, ng=.06 if NOISE else 0., nd=.04 if NOISE else 0.).items()])
    for it in range(steps):
        y, a = synth(); L = 0
        for v, y0, m in zip(views(y), Y, mask):
            # compare smoothed in time: phases and beats are nobody's business
            L = L+((v-y0).abs()*m).sum()/(m.sum()*v.shape[1])
        loss = L+.0015*P['eq'].diff().pow(2).mean()+.15*P['out']**2
        opt.zero_grad(); loss.backward(); opt.step()
        if it % 50 == 0 or it == steps-1: print(f'  {it:4d}  loss {L.item():.3f}', flush=True)
    bb = torch.exp(P['b']).tolist(); e = P['eq']-P['eq'].mean()
    print(f'  b1 {bb[0]:.2f}  b2 {bb[1]:.5f}  b3 {bb[2]:.2e}   radiation x{torch.exp(P["out"]).item():.2f}   far {torch.sigmoid(P["mic"]).item():.2f}')
    print('  T60 of the material: '+'  '.join(f'{int(q)}:{6.91/(bb[0]+bb[1]*q+bb[2]*q*q):.2f}' for q in (100, 300, 1000, 2000, 4000, 8000)))
    print('  eq dB: '+'  '.join(f'{int(n)}:{v:+.1f}' for n, v in zip(NODES.tolist(), e.tolist())))
    print('  blow ms: '+' '.join(f'{1e3*np.exp(q):.2f}' for q in sorted(P['tau'].tolist())))
    print('  noise dB|T60: '+'  '.join(f'{lo}:{20*g/np.log(10):.0f}|{6.91/np.exp(d):.2f}' for lo, g, d in zip(edges, P['ng'].tolist(), P['nd'].tolist())))
if __name__ == '__main__':
    a = sys.argv; main(a[1], a[2], int(a[3]) if len(a) > 3 else 400, tuple(map(float, a[4:7])) if len(a) > 6 else (2., .004, .8e-6))
