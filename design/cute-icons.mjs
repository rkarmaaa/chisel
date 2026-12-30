// Trial icons for Chisel, drawn with the cute-icon skill.
export default ({ A, B, C, DL, H, L, P, R, T, box, clip, face, flat, k, own, pinks, shine, spark }) => {
  const pale = '#EEF2FC';
  const tile = (x, y, c, s = 10) => R(x, y, s, s, 3, c);
  // A block with a slot cut in from the right by a 45° blade: it reads as a C.
  const block = 'M18 6H46Q58 6 58 18V21Q58 24 55 24H40Q38 24 36.500 25.500L25.500 36.500Q22 40 27 40H55Q58 40 58 43V46Q58 58 46 58H18Q6 58 6 46V18Q6 6 18 6Z';
  return {
    cute: {
      // The chisel lifts, strikes the bar, and a chip pops off.
      scalpello: [1.8, { tool: '0|14 y-9 ~i|26 y3 ~o|36 y-6 ~i|48 y3 ~o|62 y-2|76|100', bar: '0|26 h.86 w1.03|34|48 h.82 w1.04|58|100', chipa: '0|26 ~s|27 o1|44 o1 x-13 y-13 r-120 ~i|58 x-17 y-2 r-200|100 x-17 y-2 r-200', chipb: '0|48 ~s|49 o1|66 o1 x14 y-14 r130 ~i|80 x18 y-1 r210|100 x18 y-1 r210', blink: '0|14 h1.2|26 h.3|34 h1.1|48 h.3|58 h.5|82 h.5|92|100' }, [
        A('bar', 32, 60, R(5, 48, 54, 12, 6, k.blue), tile(12, 51.500, '#BFD0FF', 5), tile(47, 51.500, '#BFD0FF', 5)),
        H('chipa', 27, 48, P('M23 45L30 46L26 51Z', own(k.blue))), H('chipb', 37, 48, P('M34 46L41 45L38 51Z', own(k.blue))),
        A('tool', 32, 50,
          P('M25.500 32H38.500V42Q38.500 44 37 45.500L30 50.800Q25.500 53.500 25.500 49Z', k.fogD),
          R(21.500, 28, 21, 7, 3.500, k.sun),
          P('M24 4H40Q46 4 46 11L43.500 27Q43 30 40 30H24Q21 30 20.500 27L18 11Q18 4 24 4Z', k.orange),
          shine('M23.500 10V16', 2.6), face(32, 17, { gap: 6, bx: 2.5 })),
      ]],
      // The taskbar's apps hop one after another, and the middle one lands in a new shape.
      barra: [1.9, { a: '0|10 y2|24 y-13 r-14 ~i|36 y1|44|100', b: '0|20 y2|36 y-15 r180 ~i|50 y1 r360|100 r360', c: '0|32 y2|46 y-13 r14 ~i|58 y1|66|100', old: '0|35 ~s|36 o0|92 o0 ~s|93|100', now: '0|35 ~s|36 o1|92 o1 ~s|93|100', bar: '0|36 h.93|44 h1.03|50 h.9|60 h1.02|70|100', blink: '0|22 h1.2|46 h1.2|54 h.5|86 h.5|94|100' }, [
        A('a', 15, 30, tile(9, 17, k.coral, 13)),
        A('b', 32, 23, A('old', 32, 23, tile(25.500, 17, k.sun, 13)), H('now', 32, 23, C(32, 23, 7.200, k.mint))),
        A('c', 49, 30, tile(42, 17, k.grape, 13)),
        A('bar', 32, 58, R(3, 28, 58, 30, 14, k.blue), shine('M11 42V38', 2.600), face(32, 41, { ...pinks, gap: 9 })),
      ]],
      // The C-shaped block takes a bite of a passing chip and smiles about it.
      blocco: [1.9, { bite: '0 x22 s.4|8 o1 x18 s1|26 o1 x3 ~i|38 o1 x-12 s.7|40 x-14 s.2|100', body: '0|14 r-7|30 r-10|40 r3 w1.05 h.95|50 w.96 h1.05|62 w1.03 h.97|74|100', crumba: '0|42 ~s|43 o1|60 o1 x8 y-9 ~i|74 x12 y4|100', crumbb: '0|46 ~s|47 o1|64 o1 x10 y6|78 x13 y14|100' }, [
        P(block, k.grape), shine('M13 24V19', 2.800),
        C(29, 15.500, 2.700, k.ink), C(43, 15.500, 2.700, k.ink), C(29.900, 14.600, 1, '#fff'), C(43.900, 14.600, 1, '#fff'), C(22, 19.500, 2.600, '#FF9CE0'), C(50, 19.500, 2.400, '#FF9CE0'),
        H('bite', 46, 32, R(40, 26.500, 11, 11, 3.500, k.sun)),
        H('crumba', 50, 30, C(50, 30, 2.300, k.sun)), H('crumbb', 50, 35, C(50, 35, 1.900, k.sunD)),
      ]],
      // A woodpecker: the animal whose beak is a chisel.
      picchio: [1.9, { head: '0|8 r-14 ~i|16 r9 ~o|24 r-10 ~i|32 r9 ~o|40 r-10 ~i|48 r9 ~o|60 r-3|72|100', crest: '0|16 r10|24 r-8|32 r10|40 r-8|48 r12|62 r-4|76|100', chipa: '0|16 ~s|17 o1|32 o1 x-8 y-9 r-100 ~i|44 x-9 y9 r-170|100', chipb: '0|48 ~s|49 o1|64 o1 x-9 y-7 r-100 ~i|78 x-9 y12 r-180|100' }, [
        R(48, 4, 12, 56, 6, k.blue), tile(51, 12, '#BFD0FF', 6), tile(51, 46, '#BFD0FF', 6),
        P('M9 60Q3 60 4 53Q6 38 17 33H33Q38 44 33 53Q29 60 21 60Z', k.slate), P('M20 60Q31 56 31 36H34.200Q38 55 25 60Z', pale),
        H('chipa', 46, 30, P('M43 27L49 29L45 33Z', own(k.blue))), H('chipb', 46, 30, P('M43 27L49 29L45 33Z', own(k.blue))),
        A('head', 20, 42,
          A('crest', 18, 18, P('M34 14Q30 3 16 4Q19 7 16 9Q9 8 5 12Q10 14 8 18Q4 20 4 25Q12 22 18 28Z', k.berry)),
          P('M33 24.500L47 28.500Q50 30.500 47 32L32 35Z', k.sunD),
          P('M23 10Q37 10 37 25Q37 38 31 44H12Q8 38 9 26Q10 10 23 10Z', k.slate),
          P('M36 27Q34 40 27 42Q20 41 20 34Q21 27 29 27Z', pale),
          C(28, 22, 4.600, pale), C(29, 22, 2.700, k.ink), C(24, 33, 2.800, k.pink)),
      ]],
    },
    simple: {
      // Pushed along the bar, the chisel lifts a curl.
      scalpello: [1.5, { tool: '0|12 x4 y-4 ~i|50 x-13 y9 ~o|66 x-13 y9|90|100', curl: '0|14 ~s|15 o1 d100|50 o1 d0|64 o1 y-4 ~i|78 y-12|100', cut: '0|12 d0 o0 ~s|14 o1 d100|50 o1 d0|78 o1|92|100' }, [
        R(4, 50, 56, 9, 4.500, k.blueD), H('cut', 32, 52, DL('M44 52H22', '#BFD0FF', 4)),
        H('curl', 24, 40, DL('M30 48Q14 48 14 38T23 30T29 37T23 41', k.sun, 4)),
        A('tool', 34, 48, T('rotate(45 34 48)', P('M28 21H40V42L30.500 49.500Q28 51 28 48Z', k.fogD), R(26.500, 17, 15, 6, 3, k.blueD), R(27, -7, 14, 26, 6.500, k.blue), shine('M31.500 -1V8', 2.600))),
      ]],
      // The bar itself: a tile is cut out, and drops in as something rounder.
      barra: [1.5, { a: '0|14 h1.25 ~o|28|100', b: '0|14|28 h1.25 ~o|42|100', c: '0|30 y0 ~i|44 y18 r40 o0 ~s|45 y-20 o0 r-60|50 y-20 r-60|68 y1 ~b|80|100', bar: '0|68 y3|80|100' }, [
        A('bar', 32, 32, R(3, 16, 58, 32, 13, k.blue), A('a', 17, 37, R(11, 26, 12, 12, 3.500, pale)), A('b', 32, 37, R(26, 26, 12, 12, 3.500, pale))),
        A('c', 47, 32, P('M53 29.500V35Q53 38 50 38H44.500Q40 38 43 35L50 27.500Q53 25 53 29.500Z', k.sun)),
      ]],
      // A plain block; one stroke makes it a C.
      blocco: [1.6, { plug: '0|14 x0 o0 ~s|15 o1|30 o1|52 o1 x20 r14 ~i|62 x28 y8 r40|100', all: '0|30 x-2|52 x1|64|100', glint: '0|56 ~s|57 o1 d100|72 o1 d0|86|100' }, [
        A('all', 32, 32, P(block, k.blue), H('glint', 12, 32, DL('M14 42V20Q14 14 20 14H30', '#BFD0FF', 3.600))),
        H('plug', 44, 32, P('M58 24H40Q38 24 36.500 25.500L25.500 36.500Q22 40 27 40H58Z', k.sun)),
      ]],
    },
  };
};
