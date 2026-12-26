#!/usr/bin/env python3
"""Write the grooves in grooves/ (standard MIDI files, one track).

Patterns of our own in the idiom of the street: fundos in conversation,
dobra talking between them, caixa on every sixteenth with the rebote on the
third, repique spelling the clave, timbau answering. Sixteenths are not
even: the third and fourth of each beat come early by a few hundredths of a
beat, as measured in Bahian and samba percussion (docs/ACOUSTICS.md).
"""
import struct, random, os
PPQ = 960
FII, CXR, CX, BUZ, CXA, FI, RP, DB, RPM, DBA, RPA, DBM = 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47
VL, RPR, VM, RUF, VH, F2M, BCR, F1M, DBR, FRM, VMU, ALL = 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59
BC, BCA, TS, TO, TB, LR, LRA, TA, TF, LTO, LTS, LTB, SUR = 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 35
AL, ALM, AH, BL, BLA, AHM, TRH, TRO = 72, 73, 74, 75, 76, 77, 80, 81
random.seed(1979)

class Song:
    def __init__(self, bpm, swing=1.0, steps=16, beat=4):
        self.bpm, self.swing, self.ev, self.bar, self.steps, self.beat, self.held = bpm, swing, [], 0, steps, beat, []
    def early(self, s):
        if self.beat == 3: return (0, -.012, -.020)[s % 3]*self.swing
        return (0, -.010, -.032, -.024)[s % 4]*self.swing
    def hit(self, bar, step, note, vel):
        beats = (bar*self.steps+step)/self.beat+self.early(int(step)) if step == int(step) else (bar*self.steps+step)/self.beat
        t = max(0, beats*PPQ+random.gauss(0, .0016*self.bpm/60*PPQ)); self.ev.append((int(t), note, max(1, min(127, int(vel+random.gauss(0, 3))))))
    def hold(self, bar, bars, note, vel=100):
        """A key of the group, down for so many bars."""
        self.held.append((int(bar*4*PPQ), int((bar+bars)*4*PPQ)-10, note, vel))
    def row(self, bar, note, pattern, loud=100, soft=52, accent=None):
        """x loud, o middling, . soft, - nothing; X accent on another key"""
        p = pattern.replace(' ', '')
        assert len(p) == self.steps, (pattern, len(p))
        for s, c in enumerate(p):
            if c == '-': continue
            n, v = note, {'x': loud, 'X': loud+14, 'o': (loud+soft)/2, '.': soft}[c]
            if c == 'X' and accent: n = accent
            self.hit(bar, s, n, v)
    def save(self, path, name):
        ev = sorted(self.ev); out = b''; last = 0
        def var(n):
            b = [n & 127]; n >>= 7
            while n: b.append(n & 127 | 128); n >>= 7
            return bytes(reversed(b))
        msgs = [(t, 1, bytes([0x99, n, v])) for t, n, v in ev]+[(t+PPQ//8, 0, bytes([0x89, n, 0])) for t, n, v in ev]
        msgs += [(a, 1, bytes([0x99, n, v])) for a, z, n, v in self.held]+[(z, 0, bytes([0x89, n, 0])) for a, z, n, v in self.held]
        out += b'\0\xff\x03'+var(len(name))+name.encode()+b'\0\xff\x51\x03'+struct.pack('>I', int(60e6/self.bpm))[1:]
        out += b'\0\xff\x58\x04'+bytes([12, 3, 24, 8] if self.beat == 3 else [4, 2, 24, 8])
        for t, _, m in sorted(msgs): out += var(t-last)+m; last = t
        out += var(PPQ)+b'\xff\x2f\0'
        open(path, 'wb').write(b'MThd'+struct.pack('>IHHH', 6, 0, 1, PPQ)+b'MTrk'+struct.pack('>I', len(out))+out)

def ladeira():
    s = Song(88)
    # the lead repique calls, everybody answers
    for st, n, v in [(0, LRA, 118), (3, LR, 84), (4, LR, 92), (6, LRA, 116), (8, LR, 80), (9, LR, 88), (10, LRA, 118), (12, LRA, 120), (13.5, LR, 70), (14, LR, 86), (14.5, LR, 78), (15, LRA, 116)]: s.hit(0, st, n, v)
    for st in (12, 14, 15): s.hit(0, st, SUR, 104)
    for b in range(1, 9):
        s.row(b, FI, 'x--- ---- x--- ----', 104); s.row(b, FII, '---- x--- ---- x---', 108)
        s.row(b, DB, ['---- --x- ---- xoxx', 'x--- --x- --xo x-x-'][b % 2], 98, 70)
        s.row(b, CX, '..-. ..-. ..-. ..-.', 96, 44); s.row(b, BUZ, '--x- ---- --x- ----', 92); s.row(b, CXA, '---- --x- ---- --x-', 98)
        s.row(b, RP, 'X..X ..X. ..X. X...', 92, 50, RPA)
        if b >= 3:
            s.row(b, TB, 'x--- -x-- x--- -x--', 100); s.row(b, TS, '--xo ---- --x- --xo', 96, 76); s.row(b, TO, '---- --xx ---x ----', 92)
    b = 9
    for st, v in [(0, 116), (3, 110), (6, 116), (10, 112), (12, 122)]: s.hit(b, st, ALL, v)
    for st in (13, 14, 15): s.hit(b, st, RP, 84+8*(st-13)); s.hit(b, st, CX, 78+8*(st-13))
    s.hit(10, 0, ALL, 126); return s, 'Ladeira', 'samba-reggae, 88 bpm'

def rua():
    s = Song(124, .8)
    for b in range(8):
        s.row(b, FI, '---- x--- ---- x---', 108); s.row(b, FII, 'x--- ---- x--- ---x', 108, 80)
        s.row(b, DB, ['--x- -xx- --x- x-x-', '--x- -xx- x-x- xxxx'][b % 2], 98, 74)
        s.row(b, CX, '.-.. ..-. .-.. ..-.', 92, 46); s.row(b, CXA, '-x-- --x- -x-- --x-', 94)
        s.row(b, RP, 'X.X. .X.X .X.. X.X.', 90, 52, RPA)
        if b % 4 == 3:
            for st in (12, 12.5, 13, 13.5, 14, 14.5, 15, 15.5): s.hit(b, st, LR, 72+6*(st-12))
    s.hit(8, 0, ALL, 122); return s, 'Rua', 'fast street samba-reggae, 124 bpm'

def candeal():
    s = Song(104)
    for b in range(10):
        s.row(b, TB, ['x--x --x- x--- --x-', 'x--x --x- x-x- ----'][b % 2], 106); s.row(b, TS, ['--x- -x-- --xo -x--', '--x- -x-- ---x -xox'][b % 2], 102, 80)
        s.row(b, TO, ['-x-- x--x -x-- x--x', '-x-- x--x -x-- x---'][b % 2], 94)
        if b >= 2: s.row(b, BC, 'X.X. X..X .X.. X.X.', 90, 56, BCA)
        if b >= 4:
            s.row(b, VL, 'x--- --x- ---- ----', 104); s.row(b, VM, '---- ---- x--x ----', 98); s.row(b, VH, '---- ---- ---- x-xo', 96, 80)
            s.row(b, FII, 'x--- ---- --x- ----', 106); s.row(b, CX, '.-.- .-.- .-.- .-.-', 80, 50)
        if b == 9:
            for st, n in [(8, LTS), (9, LTO), (10, LTS), (11, LTS), (12, LTB), (13, LTS), (14, LTO), (15, LTS)]: s.hit(b, st, n, 112)
    s.hit(10, 0, TB, 120); s.hit(10, 0, BCA, 116); s.hit(10, 0, FII, 118); return s, 'Candeal', 'timbaus in front, 104 bpm'

def doze():
    s = Song(116, 1.0, 12, 3)
    for b in range(8):
        s.row(b, FI, 'x-- --- x-- ---', 106); s.row(b, FII, '--- x-- --- x--', 108); s.row(b, DB, ['--- --x x-x ---', '--- --x x-x x-x'][b % 2], 98)
        s.row(b, RP, 'X.X .X. X.X .X.', 90, 52, RPA); s.row(b, CX, '.x. .x. .x. .x.', 84, 46)
        if b >= 2: s.row(b, TB, 'x-- --- x-- ---', 102); s.row(b, TO, '-x- x-- -x- x--', 92); s.row(b, TS, '--x -xx --x -xx', 98)
    s.hit(8, 0, ALL, 122); return s, 'Doze por Oito', 'twelve-eight, dotted quarter = 116'

def virada():
    s = Song(92)
    call = [(0, 116), (1, 70), (2, 82), (3, 112), (5, 78), (6, 114), (8, 90), (8.5, 74), (9, 86), (10, 116)]
    for b in range(0, 6, 2):
        for st, v in call: s.hit(b, st, LRA if v > 105 else LR, v)
        for st in (12, 14): s.hit(b, st, SUR, 106); s.hit(b, st, CXA, 104)
        for st, v in [(0, 118), (3, 112), (6, 118)]: s.hit(b+1, st, ALL, v)
        for i in range(8): s.hit(b+1, 8+i*.5, DB, 62+7*i); s.hit(b+1, 12+i*.5, CX, 60+8*i)
        for i in range(4): s.hit(b+1, 12+i, RP, 82+9*i)
    for i, st in enumerate((0, 2, 3, 4, 6, 7, 8, 10, 12, 13, 14, 15)): s.hit(6, st, ALL, 92+2.6*i)
    s.hit(7, 0, ALL, 127); return s, 'Virada', 'call and response, 92 bpm'

def um_a_um():
    """Every key once or twice, section by section."""
    s = Song(100, 0); t = 0.0
    def go(note, vels, gap): 
        nonlocal t
        for v in vels: s.hit(0, t, note, v); t += gap
    for n, g in [(FII, 6), (F2M, 4), (FI, 6), (F1M, 4), (DB, 4), (DBA, 4), (DBM, 3), (DBR, 3), (VL, 4), (VM, 4), (VH, 4), (RP, 3), (RPA, 3), (RPM, 3), (RPR, 3), (RUF, 3), (BC, 3), (BCA, 3), (CX, 3), (CXA, 3), (CXR, 3), (BUZ, 3), (TO, 3), (TS, 3), (TB, 4), (TF, 3), (AL, 4), (AH, 4), (ALM, 3), (AHM, 3), (TRO, 6), (TRH, 3), (BL, 3), (BLA, 3)]: go(n, (62, 104), g)
    return s, 'Um a Um', 'every key, softly and then not'

def roda():
    """For the presets called Rhythm: whole parts, one key each."""
    s = Song(92)
    s.hold(0, 4, 37)                                       # four bars that lead in
    s.hold(4, 4, 36); s.hold(7, 1, 41)                     # A, and a little turn into every beat
    s.hold(8, 4, 38); s.hold(11, 1, 43)                    # B, and two beats of something else, twice
    s.hold(12, 12, 40); s.hold(15, 1, 45)                  # Full, and a whole bar that leads on
    s.hold(16, 2, 42); s.hold(23.5, .5, 44)                # the break; later, hands off
    s.hold(24, 4, 46)                                      # one asks, the group answers
    for i, n in enumerate((59, 52, 55, 60)): s.hold(28+i, 4-i, n)  # one section at a time
    s.hold(32, 8, 39)                                      # left alone
    s.hold(40, 2, 47)
    return s, 'Roda', 'the keys of a rhythm: intro, parts, fills, break, stop, call, sections, auto, end'

if __name__ == '__main__':
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'grooves')
    for f in (ladeira, rua, candeal, doze, virada, um_a_um, roda):
        s, name, what = f(); s.save(os.path.join(here, name+'.mid'), name); print(f'{name}: {what}, {len(s.ev)+len(s.held)} notes')
