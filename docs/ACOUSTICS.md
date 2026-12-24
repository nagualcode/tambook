# How it works, and how we know

The engineering record: what is computed, where each number comes from, how the
result compares with recorded drums, and what was tried and dropped. The
sources are listed in [RESEARCH.md](RESEARCH.md); what is still approximate is
in the [roadmap](../ROADMAP.md).

Every claim carries a label:

| Label | Meaning |
|---|---|
| **[MEASURED]** | Measured by us, on a recording or on the engine |
| **[ART]** | From a paper, a patent or a textbook |
| **[SCORE]** | From the teaching material of the Olodum school or a maker's catalogue |
| **[INFER]** | Deduced from the above |
| **[DESIGN]** | A decision, not a fact |

```text
 key ─► players ─► hand ─► head ⇄ air ⇄ head ─► microphones ─► place ─► glue ─► out
        (who, when, (mass,   │        │          (distance,
         how hard)   felt)   tension  wires       phase)
```

Files: `src/dsp/acoustics.rs` (from a drum you could carry to its modes),
`design.rs` (the eight drums), `solid.rs` (bells, triangle, wood block),
`strike.rs` (what hits them), `bank.rs` (the resonators), `snare.rs`, `drum.rs`
(one instrument and one player), `bloco.rs` (many), `roda.rs` (the group playing
by itself), `space.rs`, `glue.rs`, `engine.rs`.

## 1. The drums as built

| Section | Head | Depth | Heads | Pitch as built | Tension | Label |
|---|---|---|---|---|---|---|
| Fundo II | 24" | 50 cm | polyester, two | 55 Hz | 1.6 kN/m | sizes [SCORE], pitch [INFER] |
| Fundo I | 22" | 50 cm | polyester, two | 69 Hz | 2.0 kN/m | sizes [SCORE], pitch [INFER] |
| Dobra | 20" | 45 cm | polyester, two | 92 Hz | 2.8 kN/m | size [SCORE], pitch [INFER] |
| Virado | 16" ×3 | 40 cm | polyester, two | 98, 122, 158 Hz | 2.9 kN/m (middle) | [DESIGN] |
| Repique | 12" | 30 cm | nylon, two | 305 Hz | 8.0 kN/m | size [SCORE], pitch [MEASURED] on BRID (320 Hz) |
| Bacurinha | 8" | 30 cm | nylon, two | 560 Hz, head alone | 9.3 kN/m | [SCORE], pitch [DESIGN] |
| Caixa | 14" | 12 cm | nylon over film, wires | 270 Hz | 7.4 kN/m | [SCORE], ratio of the heads [ART] |
| Timbau | 14" | 90 cm, open cone | nylon, one | 242 Hz, head alone | 7.0 kN/m | size [SCORE], pitch [DESIGN] |

Air is at 28 °C (ρ = 1.17 kg/m³, c = 348 m/s): Salvador, late afternoon. Heads:
polyester 0.36 kg/m², nylon 0.27, snare film 0.11 [ART, INFER].

And three things that are not drums, which ring through the same resonators
under the same hands [DESIGN]:

| | As built | Modes |
|---|---|---|
| Agogô | Two forged bells a fourth apart, 587 and 784 Hz | A ring that bends, f ∝ n(n²−1)/√(n²+1) [ART], held stiff at the stem; every mode a pair, since nobody forges a round one |
| Triangle | 60 cm of half-inch bar | A free bar, f ∝ (2n+1)² [ART], from 2.6 kHz up: below that a rod this thin slips through the air |
| Bloco | A hollow block of wood | The air in the slot at 905 Hz, then the plank |

## 2. Heads, air, shell

Each head is a membrane under tension, loaded by the air it has to push. The
added mass and the radiation resistance of every mode are integrals over its
Hankel transform [ART]. The two heads are coupled through the air inside,
expanded in the acoustic modes of the shell; a timbau couples one head to the
standing waves of an open cone (a closed form for cones, plus the end
correction of the mouth) [ART]. For each number of nodal diameters this is a
small symmetric eigenproblem, solved once by Jacobi rotations. Its solutions
are the drum's real modes: frequency, how the motion is shared between heads
and air, how much volume each face moves (hence level and decay), and how much
of ω² is owed to tension (hence what the tuning rods and a hard blow do).

Decay is the sum of three parts: the material (α = b₁ + b₂f + b₃f²), sound
leaving, and losses in the air inside.

Checks:

- Published snare drum (heads at 227 and 299 Hz with the other one held,
  182 and 330 Hz when free [ART]): the solver gives 160 and 321 Hz, and the
  first pair with one nodal diameter at 239 and 310 Hz. [MEASURED]
- A real 12" repique (BRID): 320, 595, 861, 1114, 1357 Hz. Solver: 320, 546 to
  576, 832, 1079, 1320 Hz. Within about 4%. [MEASURED]
- A real 20" surdo with leather heads (BRID): 63, 112, 155 to 170, 190, 217,
  249, 287 Hz. Solver: 63, 114 to 121, 162 to 171, 188 to 206, 226, 249, 282 to
  289 Hz. Its fundamental falls 60 dB in 2.8 s; so does the model's. [MEASURED]

First modes of the drums as built, and how long they take to fall 60 dB: Fundo
II 55 Hz 2.3 s, 100 to 104 Hz 1.9 s, 120 Hz 0.4 s, 149 Hz 1.9 s; Repique 305 Hz
0.40 s, 523 to 552 Hz 0.34 s, 787 Hz 0.44 s; Timbau 67 Hz (the cone's own bass)
0.44 s, 227 Hz 0.24 s, 433 Hz 0.45 s. [MEASURED on the engine]

## 3. Which modes get a voice

A surdo has thousands of modes below 6 kHz and nobody hears most of them. Each
drum rings with 128 resonators (surdos) or 192 (the rest), a bell with 22, a
block with eight:

- the solved modes from the bottom up, split in two where a head pulled down
  unevenly splits them (0.4 to 2.6%) [ART, DESIGN];
- above those, a sparse draw from the modes that do radiate, each standing for
  its neighbours in energy [DESIGN];
- on the caixa, 64 of the lower head's own, for the wires to stir;
- the shell and hoops, 8 to 16 of them [DESIGN].

Every drum in a section is then a little off the design: each solved mode by
0.7% (standard deviation), each drawn one by 5%, the shell by 3%, with its own
levels and phases. Two drums of a section never share a spectrum.

## 4. The resonator

`a = −(ℓ·v + κ·q) + b·F`, then `v += a`, `q += v`. With ℓ = 1 − e^(−2α/fs) and κ chosen
to match, it rings at exactly the frequency and decay asked for, keeps its
precision at 50 Hz in single precision, and gives the acceleration, which is
what air pressure follows, for nothing. κ is split into the part owed to
tension and the part owed to air, so the head can be tightened while it rings.
Stable for κ < 4 − 2ℓ; the tightest settings are held just inside that.

## 5. The blow

What lands on the head is a mass with a speed, pushing through a spring that
hardens as it is squeezed: `F = K δ^β (1 + λ δ̇)` [ART, Hunt and Crossley]. The
head gives way underneath, so the length and the colour of a blow come out of
the two of them meeting. Solved by Newton's method every sample.

| | Mass | Lasts | Where |
|---|---|---|---|
| Fundo mallet | 95 to 105 g | 11 ms | near the middle (0.20 of the radius) |
| Dobra, virado mallet | 55 to 62 g | 9 ms | 0.25 |
| Caixa stick | 20 g | 4.4 ms | 0.30 |
| Repique rod | 4.2 g | 1.7 ms | 0.38, along 16 mm of whip |
| Timbau, fingers | 40 g | 3.7 ms | 0.74 |
| Timbau, slap | 11 g | 2.2 ms | 0.66 |
| Timbau, palm | 260 g | 6.7 ms | 0.16 |

Durations are [MEASURED] on the engine at 80% force. Masses are effective ones
[INFER]. Positions follow how the drums are played [SCORE, INFER].

Two details matter more than expected:

- **The head beyond the voices.** A membrane pushed at a point sinks as the
  logarithm of time while the wave travels from the edge of the mallet to the
  rim. Three relaxation steps (30 µs, 0.14 ms, 0.65 ms) stand for the modes that
  have no voice; without them every contact is too hard.
- **The grain.** Felt, skin and four fingers land as a scatter of small
  contacts, felt only by the high modes: a hiss of force 1 to 4 ms long, at a
  few thousandths of the momentum [INFER, level fitted]. The first version used
  one short pulse instead, and every drum clicked.

A soft stroke is a slow one all the way: the arm that brings the mallet down
gently does not snatch it back. With a fixed lift, soft surdo strokes had no
fundamental at all.

## 6. Tension

A head that is swinging is longer than one at rest, and tighter. The energy in
the skin raises the tension of the whole head every 32 samples; a hard fundo
starts a few per cent sharp and settles [ART]. The grid is the engine's own, so
the sound does not depend on the host's block size (tested: below −90 dB).

## 7. The wires under the caixa

Eight wires, 0.85 g each, held against the lower head by their own tension,
thrown off by it and coming back when they please [ART, after Bilbao]. The noise
of the snare drum is those returns; no noise generator is involved. Their
stiffness against the head differs from wire to wire (3 to 11 kHz) [DESIGN]:
with equal ones the drum whistled at 2 kHz. Each wire allows for what the other
seven are doing to the same head, which is what makes the eight of them together
lose energy instead of finding it.

## 8. What reaches the microphones

Level of each mode over the head and at one metre in front comes from the same
Hankel transforms. **Distance** goes from one to the other. Each mode arrives
with a phase of its own: far away, a quarter turn per nodal diameter; closer to,
the difference between the paths from the two edges of the head [INFER]. Without
it every mode starts at the same instant and the attack is a single spike that
no recording shows.

What the physics leaves out (a microphone, the bodies of the players, a street)
is ten numbers per drum family, dB at ten frequencies, fitted in a closed loop
against recorded strokes (`tools/closed_loop.py`), after a first pass by gradient
descent through a differentiable copy of the drum (`tools/ddsp_fit.py`), which
also gave the losses of the nylon heads. The machine learning ends there: what
runs in the plug-in is the drum.

## 9. The players

One key sets a whole section going. Each player has an instrument of their own,
tuned 16 to 60 cents from the next (standard deviation), a habitual lateness, a
drift on top of it, and strikes a slightly different place each time. The spread
in time is **Loose**; the defaults (4 to 7 ms) are tighter than ensembles measured
in performance (10 to 20 ms [ART]), because the hands on the keyboard add their
own.

Whoever is first is on time, and is somebody near: the first sound of a section
comes out within 1.5 ms of the note, however loose it is. How far back a section
stands is told by level, dullness and the place, not by delay.

Drums add up as drums: eight repiques are 3 to 13 dB stronger than one, not 18.

**When the group plays by itself** (`roda.rs`), a rhythm is a page: who plays
what on each of sixteen sixteenths, in three densities [SCORE, DESIGN]. The
conductor counts in beats, the host's when the host is counting; a key does not
start anything, it lets something be heard, so whoever comes in is already in
the right place of the bar. The third and fourth sixteenths of each beat come
0.030 and 0.024 of a beat early, as in the grooves [ART]. The blows it asks for
go through the same hands as those of a keyboard, and land on the exact sample
whatever the host's block size (tested).

## 10. The place, the glue, the ceiling

Four shapes [DESIGN]. What reaches the microphones comes in three stretches:

1. **Ten reflections** that can be told apart, each from its own side, blurred by
   the plaster it came off, the later five duller than the first.
2. **A swell.** A real tail does not start with a blow; it arrives after it. The
   sound goes through four diffusers and is then read all along one line per side,
   rising and falling over 14 to 85 ms.
3. **The tail**: sixteen lines feeding one another, with bass, middle and treble
   dying at rates of their own.

Nothing in the tail stands still, and nothing in it is stretched. The matrix that
mixes the lines keeps turning, a little and at random; however it turns it loses
nothing, so no resonance stays in one place long enough to be heard as a pitch.
About a third of what is heard is read from other places along the lines, which
take turns to fade out, move while nobody is listening, and fade back. The usual
trick, delays that slowly lengthen and shorten, detunes everything a little; a
surdo is a poor thing to detune.

How far the tail is from the best there is, which is noise that only fades.
`tools/place.py`, mean of fourteen claps in each place [MEASURED]:

| | Studio | Street | Square | Court | Noise |
|---|---|---|---|---|---|
| T60 at 90 Hz, 600 Hz, 4.5 kHz | 0.43, 0.42, 0.36 s | 1.05, 1.11, 0.83 s | 1.47, 1.82, 1.22 s | 2.34, 2.10, 1.50 s | the same |
| Colour of the tail, before (0.1.0) | 8.0 dB | 8.1 dB | 8.0 dB | 9.5 dB | |
| Colour of the tail, now | 6.6 dB | 5.9 dB | 6.0 dB | 5.9 dB | 5.2 to 5.5 dB |
| Its peaks, before | +1.1 dB | +2.5 dB | +2.6 dB | +3.4 dB | |
| Its peaks, now | +0.6 dB | +0.8 dB | +1.1 dB | +1.6 dB | -1.1 to +0.3 dB |
| Density of echoes, 120 to 300 ms | 0.97 | 1.01 | 0.88 | 0.99 | 1 |
| Left and right alike | 0.27 | 0.15 | 0.11 | 0.09 | 0.10 to 0.21 |

Colour is how uneven the fine spectrum of the tail is around its own outline; its
peaks, how far the highest half per cent stands above what noise would do. They
are what makes a small reverberator sound like a pipe. The studio keeps more of
both because it is a small room, and small rooms do.

A compressor on the whole (RMS over 4 ms, ears closed below 90 Hz), and a ceiling
that is a straight line up to −3 dBFS. On the factory presets, about one sample
in two thousand goes past that knee. The presets are level with one another at
−17 LUFS. [MEASURED]

At 88.2 kHz and above the bloco still plays at 44.1 or 48 kHz and is upsampled:
nothing it does lies above 16 kHz, the sound is the same at every rate, and
nobody pays twice for it.

## 11. Against recordings

First 120 ms of single strokes; level of each band against the whole, dB: median
of 5 to 14 recorded strokes (the fundos: a single one) and of 48 of the
engine's. Printed by `tools/closed_loop.py`. [MEASURED]

| Stroke | | 60 | 120 | 250 | 500 | 1000 | 1800 | 3000 | 5000 | 8000 | 11000 | mean error |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Repique Open | recorded | -59 | -39 | -19 | -3 | -6 | -10 | -11 | -15 | -29 | -36 | |
| | model | -42 | -32 | -15 | -4 | -6 | -6 | -13 | -17 | -31 | -37 | 2.5 dB |
| Caixa Open | recorded | -48 | -39 | -22 | -4 | -6 | -8 | -11 | -12 | -15 | -21 | |
| | model | -32 | -21 | -11 | -3 | -7 | -10 | -12 | -13 | -17 | -23 | 4.1 dB |
| Timbau Open | recorded | -21 | -23 | -6 | -2 | -11 | -17 | -22 | -24 | -33 | -35 | |
| | model | -15 | -17 | -4 | -4 | -10 | -18 | -21 | -26 | -33 | -38 | 2.4 dB |
| Timbau Slap | recorded | -23 | -23 | -15 | -2 | -7 | -12 | -18 | -23 | -32 | -35 | |
| | model | -27 | -24 | -9 | -3 | -8 | -9 | -19 | -23 | -29 | -32 | 2.4 dB |
| Timbau Bass | recorded | -5 | -7 | -12 | -8 | -7 | -13 | -19 | -20 | -26 | -30 | |
| | model | -5 | -7 | -8 | -6 | -14 | -20 | -15 | -20 | -28 | -32 | 2.7 dB |
| Fundo II Open | recorded | -2 | -7 | -9 | -15 | -16 | -24 | -31 | -40 | -49 | -57 | |
| | model | -2 | -7 | -11 | -14 | -21 | -26 | -29 | -42 | -47 | -53 | 2.0 dB |
| Fundo I Open | recorded | -3 | -6 | -8 | -17 | -16 | -21 | -29 | -36 | -46 | -53 | |
| | model | -2 | -7 | -10 | -17 | -23 | -19 | -33 | -40 | -46 | -55 | 2.6 dB |
| Dobra Open | recorded | -22 | -2 | -6 | -9 | -17 | -27 | -27 | -34 | -42 | -54 | |
| | model | -13 | -2 | -12 | -8 | -17 | -26 | -31 | -36 | -40 | -54 | 2.8 dB |
| Virado Open | recorded | -39 | -3 | -7 | -7 | -14 | -25 | -27 | -30 | -38 | -46 | |
| | model | -21 | -4 | -3 | -10 | -18 | -29 | -26 | -37 | -43 | -50 | 5.4 dB |

The recorded strokes are a 12" repique and a caixa from BRID, a djembe standing
in for the timbau (same hands, different skin), a surdo from a SoundFont and a
tom, the last two resampled to the size of our drums. **None of them is a drum
from Bahia in a street in Bahia**: there is no open recording of one drum at a
time. That is the largest thing we do not know.

Whole ensembles, long-term level per octave, dB against the whole [MEASURED]:

| | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k | 16k | Crest |
|---|---|---|---|---|---|---|---|---|---|---|
| Recorded samba ensemble (BRID 0014) | -2 | -8 | -11 | -9 | -13 | -17 | -20 | -26 | -36 | 17 dB |
| Ladeira, factory preset | -3 | -7 | -11 | -8 | -11 | -14 | -20 | -27 | -41 | 20 dB |

## 12. What it costs

Percentage of one core, 48 kHz, blocks of 64 samples, the best of nine runs of
the same music, on a 2.8 GHz server. Before is the engine as it stood when the
sound was finished; now is the same sound, see below [MEASURED]:

| Preset | Instruments | Before | Now | Worst block, of its time |
|---|---|---|---|---|
| Um de Cada | 14 | 0.74 | 0.66 | 4% → 2% |
| Ladeira | 41 | 6.9 | 4.8 | 32% → 18% |
| Arrastão | 108 | 14.9 | 9.2 | 66% → 39% |
| Candeal | 39 | 5.8 | 3.8 | 25% → 13% |
| Samba-Reggae, playing by itself | 28 | 7.9 | 5.4 | 24% → 13% |
| Marcha-Afro 2/4, playing by itself | 42 | 11.0 | 7.6 | 31% → 19% |
| Ijexá, playing by itself | 24 | 4.6 | 2.9 | 17% → 9% |

And on the machines that build the releases, the first three playing
`grooves/Ladeira.mid`; in brackets, the worst block [MEASURED]:

| Preset | Linux | Windows | Mac (M1) |
|---|---|---|---|
| Um de Cada | 1.0 (8%) | 0.8 (7%) | 1.4 (11%) |
| Ladeira | 3.1 (11%) | 2.6 (10%) | 4.5 (17%) |
| Arrastão | 7.4 (23%) | 5.8 (18%) | 10.3 (31%) |
| Samba-Reggae | 3.5 (8%) | 3.0 (7%) | 5.0 (12%) |
| Marcha-Afro 2/4 | 4.8 (12%) | 3.9 (10%) | 6.7 (16%) |

All three are virtual, with noisy neighbours: on another visit the Windows one
took 4.1% for Ladeira instead of 2.6. Read the columns as the least a machine
like that will do. Version 0.1.0 took 9% on the Mac for Ladeira, in blocks of 256.

Memory: 2.3 MB for the whole engine (4.3 before). Solving every drum when the
plug-in is first loaded: 70 ms on two cores (150 before). A frame of the
interface: about half a millisecond.

Where the time goes: one drum left to ring costs 0.9 to 1.4 µs for every 667 µs of
sound (a caixa 3, for its wires; a bell or a block a third of one), and five to
eight while something touches it. With nothing sounding, nothing is computed and
the output is exact zeros. The audio thread allocates nothing, which is tested.

## 13. The same sound for less work

An optimisation that changes the sound is a different sound. Every step was
accepted only when the engine before it and the engine after it, given the same
music, cancelled; or, where the wires make every run its own, when the difference
was smaller than that between two performances of the old one.

| Step | What is left after taking one from the other |
|---|---|
| A drum nobody is touching goes 32 samples in one stride instead of 32 steps: the stride is worked out once, and is exact | −86 to −92 dB |
| Voices in blocks of 32, wires for four caixas side by side, written once and compiled for AVX2, SSE2 and NEON | with and without AVX2, −109 dB |
| The slow things (tension, damping, how loud a drum still is) looked at less often | −57 to −66 dB |
| One air for the whole bloco instead of one per section, one filter where every voice had its own | −46 to −59 dB |
| Voices that have died given back sooner, at −106 dBFS | −114 dBFS, median |
| The place remembers only what it will read | bit for bit |
| The high voices of the caixa hear the wires after the fact, from what they did to the low ones | over 64 strokes, every band of the attack within 0.6 dB; chance alone gives 0.5 |

All together, taking the finished engine from the one we started with
[MEASURED]:

| | Left over | Third octaves differ by |
|---|---|---|
| Everybody but the caixas, four pieces | −41 to −54 dB | 0.01 to 0.10 dB on average |
| Everybody, five pieces, 50 Hz to 12.7 kHz | not a fair question: no two rattles are alike | 0.32 dB rms; two performances of the old engine, 0.69 dB |

## 14. Tried and dropped

- **One short pulse for the crack of cloth and skin.** Right spectrum, wrong
  sound: all the brightness in one third of a millisecond.
- **Choosing the loudest modes up to 5 kHz.** Left holes between 1 and 3 kHz.
  Now every mode is kept from the bottom up, and the draw starts where they end.
- **128 voices for the bright drums.** The tails were a row of separate whistles.
- **Eight wires each minding its own business.** Two caixas in the square never
  stopped rattling.
- **A power function by polynomial in the contact solver.** No faster.
- **Room ambience as latency.** Real distance is milliseconds of delay; on a
  keyboard it feels like a bad cable.
- **Fewer voices for the players at the back.** Saved a fortieth, and the treble
  of a full section became a little more peaked.
- **A matrix that stands still.** The first place had one. Cheaper by nothing worth
  having, and its tail was a chord.
