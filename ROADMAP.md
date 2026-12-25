# Roadmap

## How exact it is

| Part | State | What is missing |
|---|---|---|
| Low modes of two-headed drums | Solved; within 4% of recorded partials | Heads of uneven thickness; shells that are not round |
| Timbau: head and cone | Solved in closed form | The bend of a real cone's staves; the player's legs |
| High modes | A statistical draw, levels fitted to recordings | Following them one by one would need thousands |
| Losses | Nylon fitted on a real repique; polyester from the literature | A recorded stroke of a Bahian fundo |
| Contact | Hunt and Crossley, every sample, both hands | The bending of the rods (*vareta*) as they whip |
| Wires | Eight colliding masses | Their own vibration along the length |
| Tension | Follows the energy, one value per head | Coupling between modes when a head is struck very hard |
| Radiation | Per mode, over the head and at one metre | Direction; the other drums in the way |
| Colour | Ten fitted numbers per family | The timbau's come from a djembe |
| Bells, triangle, block | Right families of modes, sizes by design | A recording of each to hold them against |
| The group | Twelve rhythms, three parts, three fills | Variations somebody would actually think of; writing your own |
| Players | Lateness, drift, reach, force, a drum each | Listening to one another; tiring |
| Place | Four shapes by design, tail close to ideal | A real street, measured |

## Next

- [ ] Strokes recorded in Bahia, one drum at a time, and a new fit
- [ ] Separate outputs per section. The framework announces every output bus as
      a main one, which some hosts would take badly
- [ ] The rest of the family: tantã, atabaques
- [ ] Rhythms of your own: a page to write one on, and MIDI out, so that what the
      group plays can be dragged into the host and argued with
- [ ] Reading the velocity curve of electronic drum pads; choke by aftertouch
- [ ] A "follow the leader" control: sections that lean on the caixa's time
- [ ] Editor on tablets

## Done

- After 0.2.0: Ring of the caixa can be turned while it sounds. The wires were put back
  to rest under a head that was not, and flung off it at up to 28 dB above the stroke;
  now they stay where they are. The other drums no longer tick when they are tuned
  while they ring. No preset sounds any different
- 0.2.0: the group plays by itself (twelve rhythms, one key a part); agogô,
  triangle and bloco; a new place, with a swell and a tail that never stands
  still; a new page, where the people are the controls and seventy-three knobs
  became twelve; the same sound for a third less processor and nearly half the memory.
  Songs made with 0.1.0 will open, but the controls have changed: Width went
  into Distance, Crowd into Loose, Wires into the drum, Fist into the mod wheel
- 0.1.0: eight sections, up to 96 drums and two soloists, eight wires, four
  places, twelve presets, five grooves, three lights, five plans for the window
