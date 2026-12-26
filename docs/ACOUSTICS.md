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
| Fundo II | 24" | 50 cm | polyester, two | 58 Hz | 1.8 kN/m | sizes [SCORE], pitch [MEASURED] on a show |
| Fundo I | 22" | 50 cm | polyester, two | 66 Hz | 1.9 kN/m | the same |
| Dobra | 20" | 45 cm | polyester, two | 120 Hz | 4.7 kN/m | size [SCORE], pitch [MEASURED] on a lesson |
| Virado | 16" ×3 | 40 cm | polyester, two | 98, 122, 158 Hz | 2.9 kN/m (middle) | [DESIGN] |
| Repique | 12" | 30 cm | nylon, two | 305 Hz | 8.0 kN/m | size [SCORE], pitch [MEASURED] on BRID (320 Hz) and in Bahia (303 to 332) |
| Bacurinha | 8" | 30 cm | nylon, two | 560 Hz, head alone | 9.3 kN/m | [SCORE], pitch [DESIGN] |
| Caixa | 14" | 12 cm | nylon over film, wires | 270 Hz | 7.4 kN/m | [SCORE], ratio of the heads [ART] |
| Timbau | 14" | 74 cm, open cone | nylon, one | 203 Hz, head alone | 5.0 kN/m | size [SCORE], length and pitch fitted to the partials of real ones [MEASURED] |

How low the low drums are is nobody's rule. What the seven recordings of
[RESEARCH.md](RESEARCH.md) had, the strongest partial a twentieth of a second after
every low blow [MEASURED]:

| | The low pair | Higher ones |
|---|---|---|
| A big show | 58 and 65 Hz | 127 to 131 |
| A studio, timbaus in front | 82 and 98 Hz | |
| A lesson in the street | 76 and 90 Hz | 118 to 120, and one that answers at 161 |
| A rehearsal | 76 and 85 Hz | 135 |
| Women's groups, on the march | 81 Hz | 135 |
| A small group | 77 Hz | 111, 133 |
| Under a row of timbaus | 71 to 80 Hz | |

The drums are built as the show's. The presets turn the rods towards the others.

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
- Repiques in three recordings from Salvador: 303 to 332, 377 to 398, 505 to 565,
  730 to 750 Hz. Solver: 305, 399, 523 to 552, 734 to 751 Hz. The second is the
  two heads swelling together against the air between them; the solver had it
  there before we had heard it. [MEASURED]
- A row of timbaus on a stage, 102 open strokes with nobody else in the way: 71
  to 74 Hz (the cone's own bass), 226 to 250, 307 to 336, a pair about 5% apart
  between 347 and 380, 513 Hz. Solver, once the cone is as long and the head as
  slack as theirs: 75, 229, 353, 364 and 381, 542 to 547 Hz. The head we had
  guessed was three semitones too tight, and its second partial, at 433 Hz, as
  loud as the first: a bongo's idea of a timbau. [MEASURED]

First modes of the drums as built, and how long they take to fall 60 dB: Fundo
II 58 Hz 2.2 s, 106 to 109 Hz 1.9 s, 124 Hz 0.4 s, 157 Hz 1.8 s; Repique 305 Hz
0.40 s, 399 Hz 0.09 s, 523 to 552 Hz 0.34 s; Timbau 75 Hz 0.45 s, 229 Hz 0.21 s,
364 and 381 Hz 0.67 s. [MEASURED on the engine]

## 3. Which modes get a voice

A surdo has thousands of modes below 6 kHz and nobody hears most of them. Each
drum rings with 128 resonators (surdos) or 192 (the rest), a bell with 22, a
block with eight:

- the solved modes from the bottom up, split in two where a head pulled down
  unevenly splits them (0.4 to 2.6%; the first pair of a timbau 5%, as heard)
  [ART, DESIGN, MEASURED];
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
| Fundo mallet | 95 to 105 g | 14 ms | near the middle (0.20 of the radius) |
| Dobra, virado mallet | 55 to 62 g | 9 ms | 0.25 |
| Caixa stick | 20 g | 4.9 ms | 0.30 |
| Repique rod | 4.2 g | 1.7 ms | 0.38, along 16 mm of whip |
| Timbau, open hand | 21 g | 3.9 ms | 0.89, along 100 mm of fingers |
| Timbau, slap | 17 g | 3.7 ms | 0.88, 9 mm of fingertip, and it stays 50 ms |
| Timbau, palm | 260 g | 11 ms | 0.16 |

Durations are [MEASURED] on the engine at 80% force. Masses are effective ones
[INFER]. Positions follow how the drums are played [SCORE, INFER].

The two hands of the timbau were found, not guessed: sixteen numbers (how heavy,
how stiff, how much of it, where, and the drum under it) moved by an evolution
strategy until 102 open strokes and 46 slaps of a real row of timbaus were met
at once. The open hand came out laid across the edge with the whole length of
its fingers on the head, which is what silences everything above the second
partial and leaves the round note; a slap lands in the same place with a tenth
of that, and holds on. On the stage the two are equally loud. Here a slap used to
be 4 to 8 dB louder; now they are within one. [MEASURED]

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
against recorded strokes (`tools/closed_loop.py`, section 11), after a first pass by gradient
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

**When the group plays by itself** (`roda.rs`), the conductor counts in beats, the
host's when the host is counting; a key does not start anything, it lets something
be heard, so whoever comes in is already in the right place of the bar. The blows
he asks for go through the same hands as those of a keyboard, and land on the
exact sample whatever the host's block size (tested).

A rhythm is a page (`roda/score.rs`): who plays what, in three densities, a bar or
two long, written in letters on a grid of 48 to the beat, which holds sixteenths,
sixths, thirty-seconds and flams [SCORE, DESIGN]. What interrupts it is another
(`roda/turns.rs`): seven little turns, seven of two beats, eight of a bar, five
breaks, three calls, three ways in and three ways out.

The first pages came from books, and books leave out what everybody knows. So the
turns come from listening: seven recordings of the street, the stage and a studio
([RESEARCH.md](RESEARCH.md)), taken apart by a program that looks for onsets in
eight bands and lays them on the beat [MEASURED]. The words are the street's; the
sentences are our own, and none was copied down:

| Heard | Became |
|---|---|
| Before any surdo, a timbau on every & with something running into it: two quick ones, sixths, a ruff of five | The way in |
| A bar of sixths that high and low drums hand each other, the last together, half a beat of nothing, and the one | A fill of a bar |
| One repique asks for a bar and two blows of the surdos answer; asks again; asks and nobody answers; everybody | The calls |
| Surdos on the one, an accent right behind them, a roll into the second beat, surdos on 3-3-2, and again | A break |
| The surdos a sixteenth ahead of every beat, for a bar and a half | A break |
| Nobody low at the end of a phrase, and two blows to say they are back | A break |
| Slap and open by turns with a pair of thirty-seconds in them; threes across the four; two slaps and six opens in the time of a beat; flams 45 to 55 ms wide | Turns for the timbau |
| Sixteenths together, and out | The ways out |
| One repique in front that never says the same thing twice: three sixteenths, one of them doubled | The soloists |

Three more things books do not say:

- **The beat leans.** The last three sixteenths come early, by 0.010, 0.032 and
  0.024 of a beat: between the 0.011, 0.039, 0.022 of the studio recording, the
  0.007, 0.029, 0.024 of the show and the 0.012, 0.036, 0.005 of the rehearsal
  [MEASURED].
- **It walks slower.** Samba-Reggae likes 92 beats a minute now and not 112: the
  show goes at 91 when it is not running, at 124, and the rehearsal at 94
  [MEASURED].
- **No bar is the one before it.** Take two bars, add up what one has and the other
  does not, onset by onset and band by band, over what there is in them. A loop,
  played by people who do not land together, gives 0.27 to 0.33. The recordings
  give 0.31 to 0.53. Version 0.2.0 was the loop; now Full gives 0.41 to 0.43 and
  Auto 0.46 to 0.54 [MEASURED].

The last one is not chance. Weak strokes come and go and the soloists talk by an
arithmetic that hangs on the place in the song, so that the same bar is the same
every time it is played (tested), and with Loose at zero there is nothing but the
page (tested).

## 10. The place, the glue, the ceiling

Four shapes [DESIGN]. What reaches the microphones comes in three stretches:

1. **Ten reflections** that can be told apart, each from its own side, blurred by
   the plaster it came off, the later five duller than the first. Each is read in
   two spots less than a millisecond apart that trade places, one hopping on while
   the other is heard.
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
| T60 at 90 Hz, 600 Hz, 4.5 kHz | 0.50, 0.44, 0.37 s | 0.96, 0.90, 0.67 s | 1.23, 1.17, 0.84 s | 1.68, 1.49, 1.15 s | the same |
| Colour of the tail, 0.1.0 | 8.0 dB | 8.1 dB | 8.0 dB | 9.5 dB | |
| Colour of the tail, now | 6.4 dB | 6.1 dB | 5.7 dB | 6.0 dB | 5.3 to 5.5 dB |
| Its peaks, 0.1.0 | +1.1 dB | +2.5 dB | +2.6 dB | +3.4 dB | |
| Its peaks, now | +0.7 dB | +0.5 dB | +0.8 dB | +1.5 dB | -1.1 to 0.0 dB |
| Density of echoes, 120 to 300 ms | 0.98 | 0.99 | 1.00 | 1.00 | 1 |
| Left and right alike | 0.27 | 0.17 | 0.13 | 0.11 | 0.12 to 0.21 |

Colour is how uneven the fine spectrum of the tail is around its own outline; its
peaks, how far the highest half per cent stands above what noise would do. They
are what makes a small reverberator sound like a pipe. The studio keeps more of
both because it is a small room, and small rooms do.

**A reverberation is not an echo.** An echo is a reflection late and strong enough
to be told apart, and there is a measure for it: how fast the centre of gravity of
what has arrived so far runs away [ART, Dietsch and Kraak]. Read as it is read for
speech, the nearest thing to a drum it was made for: at 0.9 one listener in ten
hears one, at 1.0 half of them. The square, with a few far walls of its own, had
1.42 to 1.47 at any setting of Room, which is everybody. Its walls went into the
swell. Over the whole range of Room [MEASURED]:

| | Studio | Street | Square | Court |
|---|---|---|---|---|
| 0.2.0 | 0.70 to 0.82 | 0.84 to 1.09 | 1.42 to 1.47 | 0.86 to 0.94 |
| Now | 0.71 to 0.83 | 0.86 to 1.09 | 0.74 to 0.87 | 0.77 to 0.94 |

The street's figure is made by a wall 17 ms away, which the ear adds to the blow
and does not hear as another one [ART]. The square and the court are also shorter
than they were, and nineteen presets have less of the place in them: a blow by
everybody in one of the rhythms is 25 to 37 dB down after a fifth of a second,
where it was 17 to 34.

**What stands still is heard.** A reflection that always arrives after the same
time combs every blow in the same place, and after a hundred blows the ear knows
the comb. What repeats from blow to blow, drum included, third octave by third
octave: studio 0.51 dB before the spots traded places and 0.18 after, street 0.54
and 0.13, square 0.24 and 0.09, court 0.49 and 0.13 [MEASURED].

A compressor on the whole (RMS over 4 ms, ears closed below 90 Hz), and a ceiling
that is a straight line up to −3 dBFS. On the factory presets, about one sample
in two thousand goes past that knee. The presets are level with one another at
−17 LUFS. [MEASURED]

At 88.2 kHz and above the bloco still plays at 44.1 or 48 kHz and is upsampled:
nothing it does lies above 16 kHz, the sound is the same at every rate, and
nobody pays twice for it.

## 11. Against recordings

First 100 ms of single strokes; level of each band against the whole, dB: median
of the recorded strokes and of 48 of the engine's; the mean error is over the
bands within 36 dB of the whole. Printed by `tools/closed_loop.py`. [MEASURED]

| Stroke | | 60 | 120 | 250 | 500 | 1000 | 1800 | 3000 | 5000 | 8000 | 11000 | mean error |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Repique Open | recorded | -37 | -25 | -8 | -4 | -5 | -11 | -15 | -23 | -25 | -33 | |
| | model | -41 | -30 | -10 | -4 | -5 | -8 | -16 | -24 | -27 | -33 | 1.7 dB |
| Caixa Open | recorded | -48 | -39 | -22 | -4 | -7 | -8 | -11 | -12 | -15 | -21 | |
| | model | -32 | -21 | -11 | -3 | -7 | -10 | -12 | -13 | -17 | -23 | 2.5 dB |
| Timbau Open | recorded | -20 | -20 | -1 | -7 | -17 | -25 | -30 | -35 | -41 | -48 | |
| | model | -20 | -19 | -2 | -6 | -13 | -22 | -28 | -34 | -39 | -47 | 1.7 dB |
| Timbau Slap | recorded | -16 | -16 | -5 | -9 | -4 | -14 | -19 | -24 | -29 | -38 | |
| | model | -22 | -18 | -3 | -7 | -6 | -13 | -20 | -26 | -27 | -34 | 2.2 dB |
| Timbau Bass | recorded | -3 | -9 | -6 | -13 | -16 | -24 | -24 | -26 | -34 | -38 | |
| | model | -2 | -9 | -8 | -17 | -19 | -21 | -18 | -24 | -29 | -36 | 2.7 dB |
| Fundo II Open | recorded | -3 | -6 | -8 | -17 | -24 | -34 | -35 | -43 | -49 | -54 | |
| | model | -2 | -6 | -8 | -17 | -25 | -32 | -34 | -44 | -50 | -57 | 0.7 dB |
| Fundo I Open | recorded | -3 | -6 | -8 | -17 | -24 | -34 | -35 | -43 | -49 | -54 | |
| | model | -3 | -6 | -8 | -18 | -26 | -32 | -37 | -43 | -49 | -57 | 1.0 dB |
| Dobra Open | recorded | -38 | -2 | -5 | -14 | -19 | -28 | -31 | -34 | -40 | -45 | |
| | model | -16 | -2 | -7 | -13 | -21 | -26 | -31 | -37 | -35 | -46 | 1.2 dB |
| Virado Open | recorded | -38 | -2 | -5 | -14 | -19 | -28 | -31 | -34 | -40 | -45 | |
| | model | -20 | -3 | -4 | -15 | -19 | -29 | -30 | -37 | -43 | -46 | 1.3 dB |

The recorded strokes are 218 lone blows, with nothing before them and nothing after
for a tenth of a second at least, found in the seven recordings: nine fundos (a
lesson; the break of a show), seven dobras (the same lesson), 53 repiques (lesson,
show, march), 102 open strokes, 46 slaps and one bass of a row of timbaus on a
stage. The right drums in the right hands, through the wrong microphone: most of it
is telephones, which hear the stick of a surdo and not its floor. So below 250 Hz
the surdos still follow a SoundFont and a tom, resampled to size, and the caixa,
which is never alone, the one from BRID.

Against the same strokes, version 0.2.0 was 5.8 dB off for the open timbau, 4.9 for
the slap, 4.1 for the repique and about 3 for the surdos, whose mallets clicked by
7 to 15 dB too much around 2 kHz. That timbau had been learned from a djembe, and
those mallets from a tom.

Whole ensembles, long-term level per octave, dB against the whole [MEASURED]:

| | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k | 16k | Crest |
|---|---|---|---|---|---|---|---|---|---|---|
| Six recordings, lowest | -29 | -14 | -11 | -11 | -13 | -18 | -23 | -29 | -40 | 9 dB |
| Six recordings, highest | -4 | -4 | -4 | -6 | -7 | -11 | -11 | -15 | -24 | 21 dB |
| Samba-Reggae, playing by itself | -6 | -4 | -8 | -10 | -11 | -16 | -22 | -28 | -42 | 18 dB |
| Marcha-Afro 2/4, playing by itself | -8 | -4 | -6 | -9 | -11 | -16 | -20 | -26 | -41 | 18 dB |
| Pixote, playing by itself | -9 | -4 | -7 | -9 | -10 | -15 | -22 | -29 | -44 | 19 dB |

## 12. What it costs

Percentage of one core, 48 kHz, blocks of 64 samples, the best of seven runs of
the same music, both versions on the same server on the same day [MEASURED]:

| Preset | Instruments | 0.2.0 | Now | Worst block, of its time |
|---|---|---|---|---|
| Um de Cada | 14 | 0.45 | 0.47 | 2% → 2% |
| Ladeira | 41 | 3.4 | 2.9 | 12% → 12% |
| Arrastão | 108 | 6.8 | 5.4 | 28% → 25% |
| Candeal | 39 | 2.7 | 2.2 | 9% → 8% |
| Samba-Reggae, playing by itself | 28 | 4.2 | 3.5 | 11% → 10% |
| Marcha-Afro 2/4, playing by itself | 42 | 5.7 | 5.0 | 14% → 14% |
| Ijexá, playing by itself | 24 | 2.2 | 2.0 | 6% → 6% |

The groups play more notes than they did, and cost less all the same.

And on the machines that build the releases, 0.2.0 and now, one right after the
other, the first three presets playing `grooves/Ladeira.mid`; in brackets, the
worst block [MEASURED]:

| Preset | Linux | Windows | Mac (M1) |
|---|---|---|---|
| Um de Cada | 1.1 → 1.1 (9%) | 0.8 → 0.8 (6%) | 1.4 → 1.3 (11%) |
| Ladeira | 3.3 → 3.3 (12%) | 2.6 → 2.4 (9%) | 4.6 → 4.2 (16%) |
| Arrastão | 7.5 → 7.1 (23%) | 6.0 → 5.3 (18%) | 10.3 → 9.3 (30%) |
| Samba-Reggae | 4.1 → 3.8 (10%) | 3.2 → 2.9 (8%) | 5.7 → 5.1 (13%) |
| Marcha-Afro 2/4 | 5.6 → 5.5 (14%) | 4.4 → 4.1 (10%) | 7.8 → 7.2 (18%) |

All three are virtual, with noisy neighbours: on the visit before, the Windows one
took 3.2% for Ladeira instead of 2.4. Read the columns as the least a machine like
that will do, and the arrows as what changed. Anybody can run the race: the build
takes a version to run against.

Memory: 1.8 MB for each engine (2.0 in 0.2.0). Solving every drum when the
plug-in is first loaded: 70 ms on two cores (150 before). A frame of the
interface: 0.15 ms and 24 thousand triangles (0.38 and 46 thousand in 0.2.0).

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

Then, for 0.3.0, on the sound of 0.3.0:

| Step | What is left after taking one from the other |
|---|---|
| The voices nobody is touching step over one, two or four samples at a time: each of four trains minds its own, and an exact recurrence of order two carries it | −124 to −127 dB |
| The memory of the place cut to what its shapes can reach | bit for bit |
| The wires' push on the head added where it is needed instead of passed through a list | bit for bit |
| The place worked out eight numbers at a time by hand; on ARM the compiler had left most of it one by one | bit for bit |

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
- **Walls of its own for the square.** Late reflections one could count. They were
  the echo.
- **Learning a timbau from a djembe.** Same hands, other drum.
- **Writing down whole phrases of the recordings.** They have authors. What a drum
  says between two bars of the clave is a language; what somebody said with it on
  a given night is theirs.
- **Taking voices back sooner, at −100 dBFS.** A twenty-fifth, and one more thing to
  explain.
- **A matrix that stands still.** The first place had one. Cheaper by nothing worth
  having, and its tail was a chord.
