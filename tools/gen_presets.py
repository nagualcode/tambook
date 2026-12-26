#!/usr/bin/env python3
"""Write factory/<Category>/<Name>.preset and src/preset_files.rs.

Most presets are kits: one key, one blow, one section. The ones called
Rhythm are the group itself: one key, one whole part. A preset here is only
what differs from the plug-in as it opens (the defaults in
tools/gen_params.py); the files carry every value."""
import os, shutil, unicodedata, uuid
from gen_params import SEC, RHYTHMS
SPACE = uuid.UUID('5b0c7d1e-3a52-4c9e-9f0e-0b10c0b10c00')
BASE = {}
for f, n, sh, most, pl, si in SEC: BASE |= {f'{f}_on': 1, f'{f}_players': pl, f'{f}_level': 0, f'{f}_tune': 0, f'{f}_ring': 1.0, f'{f}_attack': 1.0, f'{f}_side': si}
BASE |= dict(rhythm=0, tempo=59, place=1, room=0.27, distance=0.42, loose=1.0, glue=0.30, output=0.0)
MOST = {s[0]: s[3] for s in SEC}
SURDOS = ['fundo2', 'fundo1', 'dobra', 'virado']; HIGH = ['repique', 'bacurinha', 'caixa', 'timbau']; DRUMS = SURDOS+HIGH; ALL = [s[0] for s in SEC]
def each(names, **kw): return {f'{n}_{k}': v for n in names for k, v in kw.items()}
def people(n, *names, **some):
    """So many to a section, racks as many as there are."""
    return {f'{s}_players': min(n, MOST[s]) for s in (names or DRUMS)} | {f'{s}_players': v for s, v in some.items()}
def out(*names): return {f'{n}_on': 0 for n in names}
def tuned(fundo2, fundo1, dobra=0.0):
    """The low drums, in semitones from the big show's (58, 66 and 120 Hz)."""
    return dict(fundo2_tune=fundo2, fundo1_tune=fundo1, dobra_tune=dobra)
# What other groups had theirs at, from the recordings in docs/RESEARCH.md.
HANDS = tuned(6.0, 6.8)          # 82 and 98 Hz: a studio, timbaus in front
LESSON = tuned(4.7, 5.4)         # 76, 90 and 120: a lesson in the street
REHEARSAL = tuned(4.7, 4.4, 2.0) # 76, 85 and 135: a rehearsal
PARADE = tuned(4.9, 7.0, 1.8)    # 77, 99 and 133: a small group on the march
NIGHT = tuned(3.7, 3.3)          # 72 and 80: under a row of timbaus

KITS = [
 ('Street', 'Ladeira', 'Thirty-five people coming up a steep street between two rows of old houses.', {}),
 ('Street', 'Terça-feira', 'Tuesday night. Everybody came, and brought a cousin.',
  people(8, agogo=2, bloco=2) | dict(loose=1.35, room=0.34, distance=0.60, glue=0.40, output=-0.3)),
 ('Street', 'Arrastão', 'Twelve of everything, heard from a first-floor window. Ninety people do not land together.',
  people(12, agogo=3, bloco=3) | dict(loose=1.8, room=0.38, distance=0.92, glue=0.45, place=2, output=2.0)),
 ('Street', 'Praça', 'The bloco has stopped in the square and the square has stopped with it.',
  people(6, virado=3) | dict(place=2, room=0.42, distance=0.70, loose=1.1, output=1.9)),
 ('Street', 'Cortejo', 'A slow procession: bells in front, bare hands behind them, the fundos walking.',
  people(3, agogo=4, bloco=2, timbau=7, caixa=2, repique=2) | each(SURDOS, attack=0.5, ring=1.2) | dict(agogo_level=2.0, timbau_level=1.0, repique_attack=0.6, caixa_attack=0.6, caixa_level=-3.0, room=0.34, distance=0.52, glue=0.22, output=2.5)),
 ('Court', 'Candeal', 'Timbaus in front, bacurinhas on their shoulders, a rack of surdos behind.',
  HANDS | dict(place=3, room=0.24, distance=0.34, timbau_players=9, timbau_level=2.0, bacurinha_players=5, bacurinha_level=2.0, repique_players=3, repique_level=-3.0, virado_players=3, virado_level=1.5, fundo2_players=2, fundo1_players=2, dobra_players=2, dobra_level=-1.0, caixa_players=3, caixa_level=-3.0, output=0.8)),
 ('Court', 'Quadra', 'Rehearsal under a tin roof. The neighbours have opinions.',
  REHEARSAL | dict(place=3, room=0.36, distance=0.55, loose=0.8, glue=0.42, output=-0.8) | people(5, *SURDOS[:3]) | dict(repique_players=8, caixa_players=6)),
 ('Court', 'Terreiro', 'Beaten earth, a few drums, and room for whoever is dancing.',
  NIGHT | people(2, virado=1, timbau=6, agogo=2, bloco=2) | dict(place=3, room=0.28, distance=0.28, loose=0.9, timbau_tune=-1.0, timbau_ring=1.2, repique_level=-2.0, glue=0.2, output=1.0)),
 ('Studio', 'Estúdio', 'Three of each, close microphones, and somebody with headphones being strict.',
  people(3, virado=1) | dict(place=0, room=0.22, distance=0.16, loose=0.55, glue=0.25, output=-2.0)),
 ('Studio', 'Fita', 'The same room through a tired compressor on the way to tape.',
  people(4, virado=1) | dict(place=0, room=0.30, distance=0.24, loose=0.75, glue=0.85, repique_attack=0.55, caixa_attack=0.6, bacurinha_attack=0.6, output=-0.6)),
 ('Studio', 'Abafado', 'Towels on the heads. Short, dark, polite after ten at night.',
  each(SURDOS, ring=0.32, attack=0.45) | each(HIGH, ring=0.45, attack=0.5) | each(['agogo', 'bloco'], ring=0.4, attack=0.5) | people(3, virado=1) | dict(place=0, room=0.12, distance=0.20, loose=0.6, output=2.5)),
 ('Studio', 'Couro', 'Slack heads and soft hands. Older than the studio it is recorded in.',
  each(SURDOS, tune=-2.0, ring=0.75, attack=0.35) | each(HIGH, tune=-2.5, ring=0.8, attack=0.4) | people(3, virado=1, timbau=5) | dict(place=0, room=0.28, distance=0.26, loose=0.9, glue=0.35, output=1.2)),
 ('Kit', 'Um de Cada', 'One of each, one player each: an ordinary kit made of extraordinary drums.',
  people(1) | dict(fundo2_side=-0.05, fundo1_side=0.08, dobra_side=-0.30, caixa_side=0.12, virado_side=-0.45, repique_side=0.30, bacurinha_side=0.50, timbau_side=-0.18, agogo_side=-0.60, bloco_side=0.62, place=0, room=0.20, distance=0.14, loose=0.0, glue=0.15, output=2.5)),
 ('Kit', 'Fundão', 'Fundos tuned to the pavement, for speakers with something to prove.',
  dict(fundo2_players=3, fundo2_tune=-6.0, fundo2_ring=1.9, fundo2_level=2.0, fundo1_players=3, fundo1_tune=-3.2, fundo1_ring=1.7, fundo1_level=1.0, dobra_tune=-7.0, dobra_ring=1.3, repique_players=2, caixa_players=2, bacurinha_players=2, timbau_players=2, virado_players=1, place=0, room=0.18, distance=0.30, loose=0.4, glue=0.6, output=-1.4)),
 ('Kit', 'Lata', 'Everything small, tight and cross. Drums the size of the cans they came from.',
  each(SURDOS, tune=7.0, ring=0.35, attack=3.0) | each(HIGH, tune=5.0, ring=0.6, attack=2.5) | people(2, virado=1) | dict(place=0, room=0.25, distance=0.10, loose=0.7, glue=0.5, output=0.3)),
 ('Kit', 'Trovão', 'Six slow surdos in a tin-roofed court, and the rest of the weather.',
  each(SURDOS, tune=-3.0, ring=1.6, attack=0.7) | people(4, *SURDOS, fundo2=6, fundo1=6) | people(2, *HIGH) | each(HIGH, level=-2.0) | dict(dobra_tune=-6.0, place=3, room=0.40, distance=0.62, loose=1.3, glue=0.5, output=1.5)),
]
# Who is in the circle comes from the rhythms themselves.
GROUPS = [
 ('Samba-Reggae', 'The one that walks. Two fundos in conversation, and everybody on the clave.',
  out('virado', 'bacurinha', 'agogo', 'bloco') | dict(output=-1.3, room=0.28)),
 ('Pixote', 'Hands in front, a rack of surdos singing underneath.',
  HANDS | out('agogo', 'bloco') | people(3, fundo2=2, fundo1=2, dobra=2, timbau=8, bacurinha=4) | dict(place=3, distance=0.34, room=0.22, timbau_level=1.5, repique_level=-2.0, caixa_level=-2.0, output=-0.9)),
 ('Tamanquinho', 'Three voices of timbau and a wooden clog keeping them honest.',
  HANDS | out('agogo') | people(3, fundo2=2, fundo1=2, dobra=2, timbau=9, bacurinha=4, bloco=2) | dict(place=3, distance=0.32, room=0.24, timbau_level=2.0, repique_level=-2.0, caixa_level=-3.0, output=-1.7)),
 ('Samba Afro', 'Down the hill from the oldest of the blocos afro. The dobra never sits down.',
  LESSON | out('virado', 'bacurinha', 'agogo') | people(5, dobra=6, bloco=2) | dict(place=2, distance=0.55, room=0.32, output=-1.0)),
 ('Ijexá', 'Bells first. The rest is a walk with the arms swinging.',
  out('virado', 'bacurinha', 'bloco') | people(2, agogo=3, timbau=5) | each(['fundo2', 'fundo1', 'dobra'], attack=0.55) | dict(agogo_level=2.0, repique_level=-4.0, repique_attack=0.6, caixa_level=-5.0, caixa_attack=0.6, room=0.32, distance=0.45, glue=0.2, output=1.9)),
 ('Samba de Roda', 'A circle, somebody in the middle, and clapping you will have to imagine.',
  NIGHT | out('virado', 'bacurinha') | people(2, timbau=4, agogo=2, bloco=2) | dict(place=0, distance=0.30, room=0.34, repique_level=-2.0, caixa_level=-3.0, output=-0.2)),
 ('Pagodão', 'Drags its feet on purpose, and hits harder for it.',
  PARADE | out('virado', 'bacurinha', 'agogo', 'bloco') | people(4) | each(['fundo2', 'fundo1', 'dobra'], attack=1.4) | dict(distance=0.28, room=0.26, glue=0.55, output=-3.3)),
 ('Samba Duro', 'All corners. Bring something wooden.',
  LESSON | out('virado', 'bacurinha', 'agogo') | people(3, repique=5, bloco=2) | dict(distance=0.36, room=0.27, loose=0.8, output=-1.9)),
 ('Reggae-Samba', 'Slow and deep, with a triangle in it to say how slow.',
  out('virado', 'bacurinha', 'bloco') | people(4) | dict(place=3, room=0.36, distance=0.48, fundo2_level=1.5, fundo2_ring=1.25, fundo1_level=1.0, fundo1_ring=1.2, repique_level=-2.0, output=-0.3)),
 ('Fricote', 'The fast one. Nobody has time to be loose.',
  REHEARSAL | out('virado', 'bacurinha', 'agogo', 'bloco') | people(3, repique=5, caixa=4) | dict(place=0, distance=0.24, room=0.28, loose=0.6, glue=0.5, output=-3.1)),
 ('Marcha-Afro 2/4', 'The whole avenue, in step.',
  out('virado', 'bacurinha', 'agogo', 'bloco') | people(7) | dict(place=2, distance=0.66, room=0.36, loose=1.2, glue=0.4, output=-0.4)),
 ('Samba de Caboclo', 'Late at night, close to the ground, all hands.',
  NIGHT | out('virado', 'bacurinha', 'agogo') | people(2, timbau=7, bloco=2) | dict(place=3, distance=0.30, room=0.26, timbau_level=1.5, timbau_tune=-1.0, repique_level=-3.0, caixa_level=-4.0, output=-0.9)),
]
assert [g[0] for g in GROUPS] == RHYTHMS
PRESETS = KITS+[('Rhythm', n, c, d | dict(rhythm=i+1)) for i, (n, c, d) in enumerate(GROUPS)]
def plain(s): return unicodedata.normalize('NFKD', s).encode('ascii', 'ignore').decode().replace('/', '-')  # file names travel better without accents

if __name__ == '__main__':
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
    shutil.rmtree(os.path.join(root, 'factory'), ignore_errors=True)
    lines = ['// Generated by tools/gen_presets.py: do not edit.', 'const FILES: &[&str] = &[']
    for cat, name, comment, diff in PRESETS:
        assert not set(diff)-set(BASE), set(diff)-set(BASE)
        v = BASE | diff; os.makedirs(os.path.join(root, 'factory', cat), exist_ok=True)
        with open(os.path.join(root, 'factory', cat, plain(name)+'.preset'), 'w', encoding='utf-8') as f:
            f.write(f'uuid = "{uuid.uuid5(SPACE, name)}"\nname = "{name}"\ncategory = "{cat}"\nauthor = "Jardim Sonoro"\ncomment = "{comment}"\n\n[params]\n' + ''.join(f'{k} = {x}\n' for k, x in v.items()))
        lines.append(f'    include_str!("../factory/{cat}/{plain(name)}.preset"),')
    open(os.path.join(root, 'src', 'preset_files.rs'), 'w', encoding='utf-8').write('\n'.join(lines+['];'])+'\n'); print(len(PRESETS), 'presets')
