# What was read, listened to and measured

What each source gave the instrument. Recordings were measured, never copied:
there is no sample in the repository and none in the plug-in.

## The music and the drums

| Source | What it gave |
|---|---|
| *Tambook*, scores of the Olodum school (PDF supplied by the project's owner) | Which drums there are and what they are called; surdo sizes (20", 22", 24"); strokes of each instrument (open, muted, rim, *rebote*; timbau open, slap, bass); tempi around 80 bpm for samba-reggae, 130 for the twelve-eight |
| Three more texts supplied with it: an essay on the rhythms of Bahia, a history of the group, a book on the visual art of the blocos afro | Context; the plastic whips of the repique; the shapes painted on the drums as a tradition, not as something to copy |
| Makers' catalogues (timbau 14" × 90 cm, bacurinha 6" and 8", repique 12" × 30 cm) | Sizes the scores do not give |
| Naveda, Gouyon, Guedes, Leman, "Microtiming patterns and interactions with musical properties in samba music", *J. New Music Research*, 2011, and later work on Bahian drumming | The third and fourth sixteenths of a beat come early, by 0.02 to 0.05 of a beat. It is in the grooves, not in the engine: your fingers have their own |
| Rasch, "Synchronization in performed ensemble music", *Acustica*, 1979, and studies of drum ensembles | How far apart people who play together play: 10 to 20 ms |

The rhythms in `grooves/` were written for this instrument in the idiom of the
street. No arrangement was transcribed.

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
| Versilian Community Sample Library | CC0 | A tom, for the dobra and the virado |
| circAfrique djembes, Jim Harney (Hydrogen drumkits) | CC BY-SA 3.0 | Open, slap and bass strokes of the hand |
| GeneralUser GS | Free to use | One surdo |

## Looked for and not found

- An open recording of one samba-reggae drum at a time, or of timbau, bacurinha
  or a rack of surdos. What exists is commercial (loops sold by the pack) or
  uploads with no licence. Neither was used.
- Pages that ask not to be read by programs were left alone.

If you have a bacurinha, a microphone and ten minutes: one stroke at a time, a
second apart, soft to loud. Open an issue. It would replace the largest guess in
the instrument.
