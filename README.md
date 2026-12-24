# Tambook

*Up to ninety-six samba-reggae drums, each modelled from the head down, all of them playing at once: one blow to a key, or a whole rhythm to a key.*

<a class="bmc" href="https://buymeacoffee.com/jardimsonoro" rel="noopener">
    <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" width="217" height="60" loading="lazy">
</a>

AU · VST3 · CLAP · standalone. macOS (Apple Silicon), Windows and Linux (x86_64).

![Tambook by day](docs/screenshot.png)

## What is it, exactly?

A drum kit in which every piece of the kit is a crowd.

You play it like any other drum plug-in: one key, one instrument. The difference is what happens next. Press C1 and four people swing four mallets at four 24-inch surdos. They have practised together, so they land within a few milliseconds of each other. They have not practised *that* much, so they do not land together. Each drum is tuned a little apart from the next, struck a little off the last place, standing somewhere in the street. What you hear is all of them, and the houses.

Or you hold one key and they do the playing: twelve rhythms, each with its parts, its fills, a break and a way of ending, in time with your host.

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

1. Load it. You get **Ladeira**: thirty-five people coming up a steep street. Touch any of them. He plays.
2. Drop `Grooves/Ladeira.mid` on the track and press play. That is what it is for.
3. Or send it a pattern you already have. The map follows General MIDI closely enough that an ordinary beat comes out as a bloco: the kick becomes a fundo, the snare the caixas, the hats the repiques, and the triangle a triangle.
4. Drag somebody across the stage. You now hear him from over there. Drag him towards you. He is now louder.
5. Send everybody home but the repiques (touch the names). Now drag **Players** from one to twelve while you play. That is the whole idea of the instrument.
6. Turn up **Loose**. Sunday. Carnival. Ash Wednesday.
7. Touch the preset's name, choose **Samba-Reggae** on the right, hold E1. Now you are in front of them instead of among them.
8. Push the mod wheel up. The leader has closed a hand, and every head is damped.

## Two ways of playing

A preset is one of two things. The **kits** (most of them) give you the drums: one key, one stroke, one section. The **rhythms** give you the group: one key, one part, everybody in it. The keyboard changes with the preset, and the row of keys under the stage always shows what is on it.

### The keys of a kit

| Key | Note | Plays | | Key | Note | Plays |
|---|---|---|---|---|---|---|
| B0 | 35 | All surdos | | B2 | 59 | Everybody |
| C1 | 36 | **Fundo II** | | C3 | 60 | **Bacurinha** |
| C#1 | 37 | Caixa rim | | C#3 | 61 | Bacurinha accent |
| D1 | 38 | **Caixa** | | D3 | 62 | **Timbau slap** |
| D#1 | 39 | Caixa *rebote* (buzz) | | D#3 | 63 | **Timbau open** |
| E1 | 40 | Caixa accent | | E3 | 64 | **Timbau bass** |
| F1 | 41 | **Fundo I** | | F3 | 65 | Lead repique |
| F#1 | 42 | **Repique** | | F#3 | 66 | Lead repique accent |
| G1 | 43 | **Dobra** | | G3 | 67 | Timbau accent |
| G#1 | 44 | Repique muted | | G#3 | 68 | Timbau fingers |
| A1 | 45 | Dobra accent | | A3 | 69 | Lead timbau open |
| A#1 | 46 | Repique accent | | A#3 | 70 | Lead timbau slap |
| B1 | 47 | Dobra muted | | B3 | 71 | Lead timbau bass |
| C2 | 48 | **Virado low** | | C4 | 72 | **Agogô low** |
| C#2 | 49 | Repique rim | | C#4 | 73 | Agogô low muted |
| D2 | 50 | **Virado mid** | | D4 | 74 | **Agogô high** |
| D#2 | 51 | Repique *rufo* (roll) | | D#4 | 75 | **Bloco** |
| E2 | 52 | **Virado high** | | E4 | 76 | Bloco accent |
| F2 | 53 | Fundo II muted | | F4 | 77 | Agogô high muted |
| F#2 | 54 | Bacurinha rim | | G#4 | 80 | Triangle held |
| G2 | 55 | Fundo I muted | | A4 | 81 | **Triangle open** |
| G#2 | 56 | Dobra rim | | D5 | 86 | Fundo II muted (General MIDI 2's own surdo) |
| A2 | 57 | Fundo rims | | D#5 | 87 | Fundo II (the same) |
| A#2 | 58 | Virado muted | | | | |

Middle C is C3, the way Live counts. Drums ignore note-off.

### The keys of a rhythm

| Left hand: everybody | | | Right hand: one section at a time | |
|---|---|---|---|---|
| C#1 | **Intro**: repiques and caixas call | | C2 | Fundo II |
| C1 | **A**: the bones | | D2 | Fundo I |
| D1 | **B**: with something on them | | E2 | Dobra |
| E1 | **Full** | | F2 | Virado |
| D#1 | **Auto**: parts and fills as they come, four bars at a time | | G2 | Repique |
| F1, G1, A1 | **Fills** 1, 2, 3: one beat, for as long as you insist | | A2 | Bacurinha |
| F#1 | **Break**: hands off; let go and they are back on the beat | | B2 | Caixa |
| B1 | **End**: the last bar, the last blow, silence | | C3 | Timbau |
| | | | D3, E3 | Agogô and triangle, bloco |

A part plays for as long as its key is down, or the sustain pedal. How hard you press is how hard they play; one section on its own also plays more notes for a harder key. From F3 up the drums answer blow by blow, as in a kit, so there is a hand left to play solo over the group.

They keep the host's time, and come in where the bar is, not where your finger was. With the host stopped, the first key is the first beat. Touch the tempo at the top and they walk at the pace the rhythm likes instead; drag it for any other.

In both: CC 1 is the leader's fist; CC 120, like the square in the corner, silences everything at once.

## Who is on the stage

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
| Agogô | Two forged bells on one stem, and a triangle in the other pocket. |
| Bloco | A hollow piece of wood that keeps everybody honest. |

The repiques and the timbaus also have a soloist, who has keys of their own and stands in front.

## The page, explained

**The people are the controls.** Touch one and that section plays (in a rhythm it comes in, until you touch it again). Across is where you hear them from, down is louder. Double click puts them back. Touch the name and they go home; touch it again and they come back. Sections at home cost nothing.

Under them, the keys. Under the keys, twelve discs that fill up. Six belong to whoever you touched last:

| Disc | What it does |
|---|---|
| Players | One to twelve. (Racks of virado and agogôs: one to four.) Everybody has an instrument of their own. |
| Level, Side | The same as dragging the figure. |
| Tune | All the tuning rods at once, seven semitones either way. The tension changes, so the attack does too. |
| Ring | How long it sings, 15% to 300% of the instrument as built. |
| Attack | What hits it, from felt to wood. In the middle, what usually does. |

And six to everybody:

| Disc | What it does |
|---|---|
| Studio, Street, Square, Court | The place. |
| Room | How much of it answers back. |
| Distance | From over the heads to a balcony across the street. The further, the wider everybody stands. |
| Loose | How far either side of the beat the players land. At zero they are one very large person. Halfway is a good Sunday. |
| Glue | A compressor that leans on everybody together. |
| Output | The last fader, with the level going round it. |

Drag a disc, Shift for fine, double click to send it home. The circle at the top changes the light: day, dusk, night. The window can be any size and any shape; the page rearranges itself.

| Dusk | Night |
|---|---|
| ![At dusk](docs/screenshot-dusk.png) | ![At night](docs/screenshot-night.png) |

## The presets

They live inside the plug-in (touch the name at the top), not in your DAW's browser.

| Where | Presets |
|---|---|
| Street | Ladeira, Terça-feira, Arrastão, Praça, Cortejo |
| Court | Candeal, Quadra, Terreiro |
| Studio | Estúdio, Fita, Abafado, Couro |
| Kit | Um de Cada, Fundão, Lata, Trovão |
| **Rhythm** | Samba-Reggae (likes 112 bpm), Pixote (104), Tamanquinho (98), Samba Afro (96), Ijexá (82), Samba de Roda (94), Pagodão (116), Samba Duro (108), Reggae-Samba (84), Fricote (126), Marcha-Afro 2/4 (93), Samba de Caboclo (110) |

Changing preset stops the bloco that is playing. Another one turns the corner. Move anything and the name gets a star; the list remembers where you started, for when you have gone too far.

## The grooves

MIDI files in `grooves/`, written for this map. For the kits: **Ladeira** (samba-reggae, 88 bpm, with the call at the start), **Rua** (faster, 124), **Candeal** (timbaus in front, 104), **Doze por Oito** (twelve-eight), **Virada** (call and response), and **Um a Um**, which plays every key once softly and once not. For the rhythms: **Roda**, which holds down one key after another so that you can see what each is for.

The sixteenths are not even: the third and fourth of each beat come a little early, the way they are played. The group does the same without being asked.

## Observations (recipes)

- **One drum kit, unusual drums:** Um de Cada. One player each, nobody late.
- **Behind a band:** Estúdio, send the timbaus and bacurinhas home, Room at 15%.
- **A kick drum with a biography:** Fundão, only Fundo II, Ring at 200%.
- **Carnival, from the first floor:** Arrastão. More than ninety people.
- **A percussion section for a finished song:** any rhythm, D#1 held from beginning to end, everybody home but caixa, timbau and agogô.
- **A build-up:** Samba-Reggae: B2, add G2, add C2 and D2, F#1 for a beat, E1.
- **Electronic pads:** give the caixas and repiques one or two players and Loose near zero, so that what you feel is what you hear.
- **The break where everybody stops:** mod wheel up on the last beat.

## Questions occasionally asked

**Is it a sample library?** No. Every drum is computed while you play, including the ones you cannot pick out.

**Is there AI in it?** Not while it plays. A little gradient descent was used beforehand, to find out how quickly a nylon head forgets.

**Does it sound like the real thing?** Averaged over ten bands, most strokes are two to three decibels away from the recordings they were measured against; the caixa and the virado are four and five, and the table shows where. Some of those recordings are of Brazilian drums. None is of *those* drums in *that* street. [The record](docs/ACOUSTICS.md) says exactly what was compared with what. If you can record one stroke at a time in Salvador, we would like to hear from you.

**It is using a lot of processor.** You have hired ninety drummers. Thirty-five of them take about a twentieth of one core; one of each, about a hundredth. Send somebody home.

**Can I have each section on its own output?** Not yet. It is on the [roadmap](ROADMAP.md). For now, one instance per section works, and the players do not mind.

**Can I write my own rhythms?** In your DAW, with a kit. In the plug-in, only by asking the [source](src/dsp/roda.rs) nicely: a rhythm is a dozen lines of letters.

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

MIT, Jardim Sonoro. The names are set in Syne, by the Syne Project Authors ([text](assets/font/Syne-OFL.txt)), and everything else in Space Grotesk, by the Space Grotesk Project Authors ([text](assets/font/SpaceGrotesk-OFL.txt)), both under the SIL Open Font License.
