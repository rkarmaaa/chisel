//! Writes PNG files without compressing them, which keeps this free of dependencies.

#[derive(Clone, Copy)]
pub enum Pixels {
    GrayAlpha = 4,
    Rgba = 6,
}

/// `rows` holds the pixels from the top left, 8 bits for each channel.
#[allow(clippy::same_item_push)]
pub fn encode(width: usize, kind: Pixels, rows: &[u8]) -> Vec<u8> {
    let line = width * if matches!(kind, Pixels::Rgba) { 4 } else { 2 };
    let height = rows.len() / line;
    // Each row begins with the filter it uses: none.
    let raw: Vec<u8> = rows.chunks_exact(line).flat_map(|r| std::iter::once(0).chain(r.iter().copied())).collect();

    let mut z = vec![0x78, 0x01];
    let count = raw.chunks(0xffff).len();
    for (i, block) in raw.chunks(0xffff).enumerate() {
        let n = block.len() as u16;
        z.push((i + 1 == count) as u8);
        z.extend(n.to_le_bytes());
        z.extend((!n).to_le_bytes());
        z.extend(block);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), x| {
        let a = (a + *x as u32) % 65521;
        (a, (b + a) % 65521)
    });
    z.extend((b << 16 | a).to_be_bytes());

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        png.extend((data.len() as u32).to_be_bytes());
        let body = [name, data].concat();
        let crc = !body.iter().fold(!0u32, |c, x| (0..8).fold(c ^ *x as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }));
        png.extend(body);
        png.extend(crc.to_be_bytes());
    };
    let size = [(width as u32).to_be_bytes(), (height as u32).to_be_bytes()].concat();
    chunk(b"IHDR", &[&size[..], &[8, kind as u8, 0, 0, 0]].concat());
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    png
}
