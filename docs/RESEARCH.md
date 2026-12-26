# What was read, listened to and measured

What each source gave the instrument. Recordings were measured, never copied:
there is no sample in the repository and none in the plug-in.

## The music and the drums

| Source | What it gave |
|---|---|
| *Tambook*, the score book of the Olodum school | Which drums there are and what they are called; surdo sizes (20", 22", 24"); strokes of each instrument (open, muted, rim, *rebote*; timbau open, slap, bass); tempi around 80 bpm for samba-reggae, 130 for the twelve-eight |
| Three more texts: an essay on the rhythms of Bahia, a history of the group, a book on the visual art of the blocos afro | Context; the plastic whips of the repique; the shapes painted on the drums as a tradition, not as something to copy |
| Makers' catalogues (timbau 14" × 90 cm, bacurinha 6" and 8", repique 12" × 30 cm) | Sizes the scores do not give |
| Naveda, Gouyon, Guedes, Leman, "Microtiming patterns and interactions with musical properties in samba music", *J. New Music Research*, 2011, and later work on Bahian drumming | The third and fourth sixteenths of a beat come early, by 0.02 to 0.05 of a beat; our own count on the recordings agrees. It is in the grooves and in the group, not in the drums: your fingers have their own |
| Rasch, "Synchronization in performed ensemble music", *Acustica*, 1979, and studies of drum ensembles | How far apart people who play together play: 10 to 20 ms |
| Seven recordings, listed at the end | What the books take for granted: how a song begins, what a repique asks and who answers, what goes on at the end of a phrase, how the beat leans, what the drums are tuned to |

The rhythms in `grooves/` were written for this instrument in the idiom of the
street. No arrangement was transcribed. The twelve that the group plays by itself
started in an earlier study of the author's, a page in a browser, made from the
same books: who carries the clave in each, which part the dobra adds, where the
fundos answer. Their turns, calls and breaks are in words heard on the
recordings, in sentences of our own.

## The physics

| Source | What it gave |
|---|---|
| Fletcher and Rossing, *The Physics of Musical Instruments* | Membranes, air loading, two-headed drums |
| Christian et al., "Effects of air loading on timpani membrane vibrations", *JASA*, 1984 | Added mass and radiation of each mode |
| Rossing, Bork, Zhao, Fystrom, "Acoustics of snare drums", *JASA*, 1992 | Coupling of two heads through the air: 227 and 299 Hz become 182 and 330 Hz. The check in [ACOUSTICS.md](ACOUSTICS.md) |
| Hunt and Crossley, "Coefficient of restitution interpreted as damping in vibroimpact", *J. Applied Mechanics*, 1975 | The contact law |
| Avanzini and Marogna, "A modular physically based approach to the sound synthesis of membrane percussion instruments", *IEEE TASLP*, 2010 | Modal membranes with a mallet and tension modulation, in real time |
| Bilbao, "Time domain simulation and sound synthesis for the snare drum", *JASA*, 2012; Torin and Bilbao, 2013 | Wires as masses that collide with the head; double-membrane drums |
| Studies of the djembe | An open-bottomed drum has a bass of its own, near 75 Hz, below its head |

## The place

| Source | What it gave |
|---|---|
| Schroeder, "Natural sounding artificial reverberation", *JAES*, 1962; Jot and Chaigne, "Digital delay networks for designing artificial reverberators", AES 90th Convention, 1991 | Lines feeding one another through a matrix that loses nothing; decay set by frequency inside the loop |
| Schlecht and Habets, "Time-varying feedback matrices in feedback delay networks and their application in artificial reverberation", *JASA*, 2015 | The matrix may turn while it plays, as long as it stays lossless |
| Griesinger, "Improving room acoustics through time-variant synthetic reverberation", AES 90th Convention, 1991 | Reverberators that change all the time, so that the colour of the loop is never heard |
| Abel and Huang, "A simple, robust measure of reverberation echo density", AES 121st Convention, 2006 | How to tell when echoes have become a tail |
| Dietsch and Kraak, "Ein objektives Kriterium zur Erfassung von Echostörungen bei Musik- und Sprachdarbietungen", *Acustica*, 1986 | When a reflection is an echo: how fast the centre of gravity of what has arrived so far runs away |
| Our own earlier work on reverberators | What matters: the swell before the tail, listening from several places that change while nobody is listening, a bass that dies at its own rate |

## The page

The people came from the same study in a browser, and lost their faces on the
way: each is now a handful of strokes of one brush, after the painters who could
draw somebody dancing with a single line. The first page around them was a
festival of flat shapes, from cut paper and the posters of street festivals. It
was a lot of festival for a window one works in: what is left is one field of
colour, one ink, one more colour for whatever is sounding, and a line for them to
stand on. Nothing on the page is anybody's mark.

## The learning

| Source | What it gave |
|---|---|
| Engel et al., "DDSP: Differentiable Digital Signal Processing", ICLR 2020 | Fitting a synthesiser by gradient descent through a spectral loss |
| Differentiable modal synthesis of drums (Shier et al., 2023) | The same, for struck things |

DDSP was used to find numbers, not to make the sound. Fitting the losses of a
nylon head gave b₁ = 3.3, b₂ = 0.0012, b₃ = 1.9e-7 (used rounded); the leather
surdo, b₁ = 0.45, b₃ = 1.9e-5.

## Patents

| Patent | What it covers |
|---|---|
| US 5,466,884 | Simulating a felt-covered hammer striking a digital waveguide |
| US 5,471,007 and US 5,614,686 | Waveguide meshes: membranes as grids of delay lines |

A mesh was considered and not used: modes are cheaper for many drums at once,
exact in tune, and can be fitted.

## The recordings

| Recording | Licence | Used for |
|---|---|---|
| BRID, *Brazilian Rhythmic Instruments Dataset* (Maia, Tomaz Jr., Fuentes, Rocamora, Biscainho, Costa, Cohen, 2018), [doi:10.5281/zenodo.14051323](https://doi.org/10.5281/zenodo.14051323) | CC BY 4.0 | Repique, caixa and surdo strokes; partials and decays; long-term spectra of whole ensembles |
| Versilian Community Sample Library | CC0 | A tom, for the dobra and the virado below 250 Hz |
| GeneralUser GS | Free to use | One surdo, for the fundos below 250 Hz |
| circAfrique djembes, Jim Harney (Hydrogen drumkits) | CC BY-SA 3.0 | Strokes of the hand, for the first timbau; no longer needed |

And seven that are other people's work, all rights theirs. They were listened to
and measured on a private copy: onsets, partials, levels. Nothing of them is in
the repository or in the plug-in, neither sound nor score.

| Recording | What it gave |
|---|---|
| Timbalada, "Beija-Flor", a studio recording | How a song begins; sixths; timing; two fundos at 82 and 98 Hz |
| Timbalada, timbaus on a stage (video) | 149 lone strokes of a real timbau; the turns of the hands |
| Olodum, a show (video) | Calls, breaks, an ending; timing; the pitch of the low drums; four lone fundos and 35 repiques |
| Olodum, a lesson in the street (video) | Every part by itself: five lone fundos, seven dobras, three repiques; who answers whom |
| Olodum, a rehearsal in the Pelourinho (video) | The dobra against the walking; tempo and timing |
| Olodum Feminino, Didá and A Mulherada at the opening of a festival (video) | A march, and fifteen lone repiques |
| A small group, unnamed | One more tuning, one more way of walking |

## Looked for and not found

- An open recording of one samba-reggae drum at a time, or of a bacurinha or a
  rack of surdos by themselves. What exists is commercial (loops sold by the pack)
  or uploads with no licence. The lone strokes we did find are on telephones.
- Pages that ask not to be read by programs were left alone.

If you have a bacurinha or a fundo, a microphone that is not a telephone and ten
minutes: one stroke at a time, a second apart, soft to loud. Open an issue. It would
replace the largest guess left in the instrument.
