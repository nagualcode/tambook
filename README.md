# Tambook

*Up to ninety-six samba-reggae drums, each modelled from the head down, all of them playing at once, from an ordinary drum track.*

<a class="bmc" href="https://buymeacoffee.com/jardimsonoro" rel="noopener">
    <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" width="217" height="60" loading="lazy">
</a>

AU · VST3 · CLAP · standalone. macOS (Apple Silicon), Windows and Linux (x86_64).

![Tambook](docs/screenshot.png)

## What is it, exactly?

A drum kit in which every piece of the kit is a crowd.

You play it like any other drum plug-in: one key, one instrument. The difference is what happens next. Press C1 and four people swing four mallets at four 24-inch surdos. They have practised together, so they land within a few milliseconds of each other. They have not practised *that* much, so they do not land together. Each drum is tuned a little apart from the next, struck a little off the last place, standing somewhere in the street. What you hear is all of them, and the houses.

There are no samples in here. Two heads and the air between them are solved for each kind of drum; every blow is a mass with a speed meeting a skin that gives way; the snare drum hisses because eight wires really are being thrown off a head and coming back. Play harder and it gets brighter. Nobody told it to.

The music is samba-reggae, from Salvador, Bahia, and the timbau playing that grew up beside it: worked out in the street, between the seventies and the nineties, by the people who live there. The drums carry their own names.

What is computed, what was measured and what is a guess is written down in [docs/ACOUSTICS.md](docs/ACOUSTICS.md).

## Installing

| System | What to do |
|---|---|
| macOS | Unzip, run `./install.sh` (or copy `Tambook.component` / `.vst3` / `.clap` into `~/Library/Audio/Plug-Ins/…`). If macOS objects to an unsigned stranger: `xattr -cr ~/Library/Audio/Plug-Ins/Components/Tambook.component` |
| Windows | Copy `Tambook.vst3` to `C:\Program Files\Common Files\VST3` and/or `Tambook.clap` to `C:\Program Files\Common Files\CLAP` |
| Linux | Copy `Tambook.vst3` to `~/.vst3` and/or `Tambook.clap` to `~/.clap` |

It is an instrument: put it on a MIDI track. In Ableton Live it appears under Plug-ins → Jardim Sonoro → Tambook. There is also a standalone application, for people whose computer is the instrument.

## First contact (in five minutes)

1. Load it. You get **Ladeira**: thirty-three people and thirty-seven drums, coming up a steep street.
2. Drop `Grooves/Ladeira.mid` on the track and press play. That is what it is for.
3. Or send it a pattern you already have. The map follows General MIDI closely enough that an ordinary beat comes out as a bloco: the kick becomes a fundo, the snare the caixas, the hats the repiques.
4. Press **Keys** to see which note is which. Touch a row, or any drum in the street, to hear it.
5. Take everybody home but the repiques (touch the coloured names). Now drag **Players** from one to twelve while you play. That is the whole idea of the instrument.
6. Raise **Crowd**. Sunday. Carnival. Ash Wednesday.
7. Push the mod wheel up. The leader has closed a hand, and every head is damped.

## The keys

| Key | Note | Plays | | Key | Note | Plays |
|---|---|---|---|---|---|---|
| B0 | 35 | All surdos | | F#2 | 54 | Bacurinha rim |
| C1 | 36 | **Fundo II** | | G2 | 55 | Fundo I muted |
| C#1 | 37 | Caixa rim | | G#2 | 56 | Dobra rim |
| D1 | 38 | **Caixa** | | A2 | 57 | Fundo rims |
| D#1 | 39 | Caixa *rebote* (buzz) | | A#2 | 58 | Virado muted |
| E1 | 40 | Caixa accent | | B2 | 59 | Everybody |
| F1 | 41 | **Fundo I** | | C3 | 60 | **Bacurinha** |
| F#1 | 42 | **Repique** | | C#3 | 61 | Bacurinha accent |
| G1 | 43 | **Dobra** | | D3 | 62 | **Timbau slap** |
| G#1 | 44 | Repique muted | | D#3 | 63 | **Timbau open** |
| A1 | 45 | Dobra accent | | E3 | 64 | **Timbau bass** |
| A#1 | 46 | Repique accent | | F3 | 65 | Lead repique |
| B1 | 47 | Dobra muted | | F#3 | 66 | Lead repique accent |
| C2 | 48 | **Virado low** | | G3 | 67 | Timbau accent |
| C#2 | 49 | Repique rim | | G#3 | 68 | Timbau fingers |
| D2 | 50 | **Virado mid** | | A3 | 69 | Lead timbau open |
| D#2 | 51 | Repique *rufo* (roll) | | A#3 | 70 | Lead timbau slap |
| E2 | 52 | **Virado high** | | B3 | 71 | Lead timbau bass |
| F2 | 53 | Fundo II muted | | D5, D#5 | 86, 87 | Fundo II muted, open (General MIDI 2's own surdos) |

Middle C is C3, the way Live counts. Drums ignore note-off. CC 1 is the leader's fist; CC 120 silences everything at once, like the **Silence** button.

## The sections

| Section | What it is |
|---|---|
| Fundo II | 24-inch surdos. The floor. |
| Fundo I | 22-inch surdos, answering. |
| Dobra | 20-inch surdos with two mallets and something to add. |
| Virado | Racks of three 16-inch surdos turned towards the player. Each key is one drum of the three, on every rack. |
| Repique | Twelve inches of nylon and two whips of plastic. |
| Bacurinha | The little one on the shoulder. |
| Caixa | Snare drums. They never stop. |
| Timbau | A tall cone and bare hands. |

The repiques and the timbaus also have a soloist, who has keys of their own and stands in front.

## The panel, explained

The picture is the street seen from above. Every drum in it is a drum being computed, and lights up with the energy in its head. Under it, one column per section, in the section's colour:

| Control | What it does |
|---|---|
| (the name) | Touch to send the section home; touch again to call it back. Sections at home cost nothing. |
| Players | One to twelve. (Virado: one to four racks.) Touch the fifth dot and there are five. |
| Level | How loud the section is. |
| Tune | All its tuning rods at once, seven semitones either way. The tension changes, so the attack does too. |
| Ring | How long the heads sing, 15% to 300% of the drum as built. |
| Attack | What hits them, from felt to wood. In the middle, what usually does. |
| Loose | How far either side of the beat the players land. The first is always on time. |
| Side | Which side of the street they are on. |

And what everybody shares:

| Control | What it does |
|---|---|
| Studio / Street / Square / Court | The place. |
| Room | How much of it answers back. |
| Distance | Microphones on the head, close, overhead, at the kerb, on a balcony. |
| Width | How far apart everybody stands. |
| Crowd | Every section's Loose at once. At zero they are one very large person. |
| Wires | Tension of the snares under the caixas. |
| Fist | The leader's closed hand: damps every head. The mod wheel does the same. |
| Glue | A compressor that leans on everybody together. |
| Output | The last fader. |

Drag a bar to move it, Shift for fine, double click to send it home. The three circles at the top change the light: paper, lamp, night. The window can be any size and any shape; the plan rearranges itself.

![At night](docs/screenshot-night.png)

## The presets

They live inside the plug-in (the selector at the top), not in your DAW's browser.

| Where | Presets |
|---|---|
| Street | Ladeira, Terça-feira, Arrastão, Praça |
| Court | Candeal, Quadra |
| Studio | Estúdio, Fita, Abafado |
| Kit | Um de Cada, Fundão, Lata |

Changing preset stops the bloco that is playing. Another one turns the corner.

## The grooves

Five MIDI files in `grooves/`, written for this map: **Ladeira** (samba-reggae, 88 bpm, with the call at the start), **Rua** (faster, 124), **Candeal** (timbaus in front, 104), **Doze por Oito** (twelve-eight), **Virada** (call and response). A sixth, **Um a Um**, plays every key once softly and once not. The sixteenths are not even: the third and fourth of each beat come a little early, the way they are played.

## Observations (recipes)

- **One drum kit, unusual drums:** Um de Cada. One player each, nobody late.
- **Behind a band:** Estúdio, send the timbaus and bacurinhas home, Room at 15%.
- **A kick drum with a biography:** Fundão, only Fundo II, Ring at 200%.
- **Carnival, from the first floor:** Arrastão. Ninety-six drums. Check your fan.
- **Electronic pads:** give the caixas and repiques one or two players and Loose near zero, so that what you feel is what you hear. Let the surdos be a crowd.
- **The break where everybody stops:** mod wheel up on the last beat.

## Questions occasionally asked

**Is it a sample library?** No. Every drum is computed while you play, including the ones you cannot pick out.

**Is there AI in it?** Not while it plays. A little gradient descent was used beforehand, to find out how quickly a nylon head forgets.

**Does it sound like the real thing?** Averaged over ten bands, most strokes are two to three decibels away from the recordings they were measured against; the caixa and the virado are further, and the table says by how much. Some of those recordings are of Brazilian drums. None is of *those* drums in *that* street. [The record](docs/ACOUSTICS.md) says exactly what was compared with what. If you can record one stroke at a time in Salvador, we would like to hear from you.

**It is using a lot of processor.** You have hired ninety-six drummers. Thirty-seven drums take an eighteenth of one core of a slow server; ten, a sixtieth. Send somebody home.

**Can I have each section on its own output?** Not yet. It is on the [roadmap](ROADMAP.md). For now, one instance per section works, and the players do not mind.

**Is this affiliated with any bloco?** No. It is not affiliated with, endorsed by or connected to Olodum, its school, Timbalada or any other group. It exists because of what they, and the people who taught them, did with these drums. Go and hear them.

## Building from source

```
cargo test --release --lib
cargo truce build --vst3 --clap --target-cpu baseline     # or: cargo truce install --au2 --user
cargo run --release --bin tambook-render -- midi out.wav grooves/Ladeira.mid Ladeira
```

Rust, [truce](https://crates.io/crates/truce) and egui. The engineering record is in [docs/ACOUSTICS.md](docs/ACOUSTICS.md), the reading list in [docs/RESEARCH.md](docs/RESEARCH.md), what comes next in [ROADMAP.md](ROADMAP.md).

Found something that sounds wrong? Open an issue with the preset, the key and how hard you played. Pull requests are welcome, recordings more so.

## Licence

MIT, Jardim Sonoro. The interface is set in Barlow Semi Condensed, by Jeremy Tribby, under the SIL Open Font License ([text](assets/font/OFL.txt)).
