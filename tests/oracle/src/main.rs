// Copyright 2026 The form_urlencoded-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `form_urlencoded` 1.2.3.
//!
//! A case is a line `KIND INPUT OUTPUT`, with two numbers of bytes in base 10. The bytes of the input follow the line,
//! then those of the output, and then a line break. The kinds are:
//!
//! - `p`: `parse`. For each name and each value the output has `LEN:B:` if the `Cow` borrows or `LEN:O:` if it doesn't,
//!   and then the LEN bytes.
//! - `b`: `byte_serialize`. The output has `LOW:HIGH ` for `size_hint` before each piece and at the end, and `LEN:` and
//!   the bytes for each piece.
//! - `s`: `Serializer`. The input is a list of steps `STEP A B ` with two texts of A and B bytes after it. The output
//!   is the text at the end. The steps are:
//!   - `n`: `for_suffix` with a target that has the first text, and with the length of the second text as the place.
//!     It's always the first step.
//!   - `p`: `append_pair`, and `k`: `append_key_only` with the first text
//!   - `c`: `clear`
//!   - `x`: the pair goes to the next `extend_pairs`, and `y`: the first text goes to the next `extend_keys_only`
//!   - `X`: `extend_pairs`, and `Y`: `extend_keys_only`

use form_urlencoded::{Serializer, byte_serialize, parse};
use std::borrow::Cow;
use std::io::Write;

struct Random {
    state: u64,
}

const TEXTS: [&str; 24] = [
    "", "a", "q", "page", "red shoes", "a=b", "a&b", "&", "=", "+", "%", "%41", "%zz", " ", "  ", "é", "東京", "😀", "\0",
    "~!'()*-._", "\u{feff}", "\r\n", "0123456789abcdefghijklmnopqrstuvwxyz", "x y&z=%&é+",
];

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn letters(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| b'a' + self.below(26) as u8).collect()
    }

    /// Letters with something else every now and then
    fn words(&mut self, len: usize) -> Vec<u8> {
        let every = 1 + self.below(40);
        (0..len)
            .map(|_| if self.below(every) == 0 { self.next() as u8 } else { b'a' + self.below(26) as u8 })
            .collect()
    }

    /// Pieces that a parser has to tell apart
    fn form(&mut self, pieces: usize) -> Vec<u8> {
        let some = [
            "&", "&", "&", "=", "=", "+", "%", "%%", "%4", "%41", "%zz", "%4g", "%26", "%3D", "%2B", "%25", "%C3%A9",
            "%c3", "%A9", "%e6%9d%b1", "%E6%9D", "%F0%9F%98%80", "%F0%9F", "%EF%BB%BF", "%ff", "é", "東", "a", "name",
        ];
        let mut text = Vec::new();
        for _ in 0..pieces {
            match self.below(8) {
                0 => {
                    let len = self.below(40);
                    text.extend(self.letters(len))
                }
                1 => text.extend(format!("%{:02X}", self.below(256)).bytes()),
                2 => text.push(self.next() as u8),
                _ => text.extend(some[self.below(some.len())].bytes()),
            }
        }
        text
    }

    fn text(&mut self) -> String {
        match self.below(4) {
            0 => String::from_utf8_lossy(&self.form(4)).into_owned(),
            1 => {
                let len = self.below(50);
                String::from_utf8_lossy(&self.words(len)).into_owned()
            }
            _ => TEXTS[self.below(TEXTS.len())].to_string(),
        }
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

impl Cases {
    fn case(&mut self, kind: char, input: &[u8], output: &[u8]) {
        writeln!(self.out, "{kind} {} {}", input.len(), output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn parsing(&mut self, input: &[u8]) {
        let mut output = Vec::new();
        for (name, value) in parse(input) {
            for part in [name, value] {
                let kind = if matches!(part, Cow::Borrowed(_)) { 'B' } else { 'O' };
                output.extend(format!("{}:{kind}:", part.len()).bytes());
                output.extend(part.bytes());
            }
        }
        self.case('p', input, &output);
    }

    fn pieces(&mut self, input: &[u8]) {
        let mut output = String::new();
        let mut pieces = byte_serialize(input);
        loop {
            let (low, high) = pieces.size_hint();
            output.push_str(&format!("{low}:{} ", high.unwrap()));
            match pieces.next() {
                Some(piece) => output.push_str(&format!("{}:{piece}", piece.len())),
                None => break,
            }
        }
        self.case('b', input, output.as_bytes());
    }

    fn steps(&mut self, steps: &[(char, String, String)]) {
        let mut input = Vec::new();
        for (step, a, b) in steps {
            input.extend(format!("{step} {} {} {a}{b}", a.len(), b.len()).bytes());
        }
        let mut form = Serializer::for_suffix(steps[0].1.clone(), steps[0].2.len());
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for (step, a, b) in &steps[1..] {
            match step {
                'p' => _ = form.append_pair(a, b),
                'k' => _ = form.append_key_only(a),
                'c' => _ = form.clear(),
                'x' => pairs.push((a.clone(), b.clone())),
                'y' => names.push(a.clone()),
                'X' => _ = form.extend_pairs::<_, String, String>(std::mem::take(&mut pairs)),
                _ => _ = form.extend_keys_only::<_, String>(std::mem::take(&mut names)),
            }
        }
        let output = form.finish();
        self.case('s', &input, output.as_bytes());
        self.parsing(output.as_bytes());
    }
}

/// What README.md says of the Rust crate, and no case can show
fn claims() {
    let panics = |run: fn()| std::panic::catch_unwind(run).is_err();
    std::panic::set_hook(Box::new(|_| {}));
    assert!(panics(|| {
        let mut form = Serializer::new(String::new());
        form.finish();
        form.finish();
    }));
    assert!(panics(|| {
        let mut form = Serializer::new(String::new());
        form.finish();
        form.append_pair("a", "b");
    }));
    // The form starts in the middle of a character.
    assert!(panics(|| _ = Serializer::for_suffix("é".to_string(), 1).clear()));
    drop(std::panic::take_hook());
    assert_eq!(Serializer::for_suffix("é".to_string(), 1).append_pair("a", "b").finish(), "é&a=b");
    let mut form = Serializer::new(String::new());
    assert_eq!(form.append_key_only("").finish(), "");
    let mut form = Serializer::new("a=b".to_string());
    assert_eq!(form.append_key_only("").finish(), "a=b&");
}

fn main() {
    claims();
    let path = std::env::args().nth(1).expect("the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261220 };

    // Each byte alone, at each place of a short text, and around a `%`
    for c in 0..=255 {
        cases.parsing(&[c]);
        cases.pieces(&[c]);
        for place in 0..36 {
            let mut bytes = random.letters(36);
            bytes[place] = c;
            cases.parsing(&bytes);
            cases.pieces(&bytes);
        }
        let escapes: [&[u8]; 5] = [&[b'%', c, b'7'], &[b'%', b'7', c], &[b'%', b'%', c, b'7', c], &[b'%', c], &[c, c]];
        for text in escapes {
            cases.parsing(text);
            cases.pieces(text);
        }
        cases.parsing(format!("%{c:02x}=%{c:02X}").as_bytes());
    }

    // Bytes at the borders of what UTF-8 allows, as they are and percent-encoded
    let borders = [
        0x00, 0x26, 0x2b, 0x3d, 0x41, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc1, 0xc2, 0xdf, 0xe0, 0xe1,
        0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf3, 0xf4, 0xf5, 0xff,
    ];
    for a in borders {
        for b in borders {
            for c in borders {
                let escaped = format!("%{a:02X}%{b:02X}%{c:02X}");
                cases.parsing(&[a, b, c]);
                cases.parsing(escaped.as_bytes());
                if a >= 0xc0 {
                    for d in borders {
                        cases.parsing(&[a, b, c, d]);
                    }
                }
            }
        }
    }

    for len in (0..=130).chain([1000, 4097, 1 << 16, (1 << 17) + 7]) {
        for text in [random.letters(len), random.words(len), random.words(len), random.bytes(len)] {
            cases.parsing(&text);
            cases.pieces(&text);
            cases.parsing(byte_serialize(&text).collect::<String>().as_bytes());
        }
    }

    // What ends a run, at each place around the groups of 16
    for end in ["%", "%4", "%41", "%zz", "%%41", "&", "=", "+", "é", "%c3%a9"] {
        for len in 0..70 {
            let mut text = random.letters(len);
            text.extend(end.bytes());
            cases.parsing(&text);
            cases.pieces(&text);
            text.extend(random.letters(20));
            cases.parsing(&text);
            cases.pieces(&text);
        }
    }

    for _ in 0..200_000 {
        let pieces = random.below(16);
        let text = random.form(pieces);
        cases.parsing(&text);
    }

    for _ in 0..50_000 {
        let before = random.text();
        let place = match random.below(3) {
            0 => 0,
            1 => before.len(),
            _ => random.below(before.len() + 3),
        };
        let place = if before.is_char_boundary(place) || place > before.len() { place } else { 0 };
        let mut steps = vec![('n', before, "-".repeat(place))];
        for _ in 0..random.below(10) {
            let step = ['p', 'p', 'p', 'k', 'c', 'x', 'x', 'x', 'y', 'y', 'X', 'Y'][random.below(12)];
            steps.push((step, random.text(), if step == 'p' || step == 'x' { random.text() } else { String::new() }));
        }
        cases.steps(&steps);
    }
}
