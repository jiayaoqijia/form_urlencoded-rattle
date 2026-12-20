// Copyright 2026 The form_urlencoded-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the library. This file also compiles against the Rust crate `form_urlencoded`, with which it compares: see
// README.md.

use form_urlencoded::{Serializer, byte_serialize, parse};
use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 20) % end as u64) as usize
    }

    fn one_of<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.below(all.len())]
    }
}

type Pairs = Vec<(String, String)>;

const RUNS: usize = 200;

const NAMES: [&str; 12] =
    ["q", "page", "lang", "sort", "user_id", "utm_source", "utm_medium", "token", "from", "to", "filter", "v"];
const WORDS: [&str; 12] =
    ["1", "42", "en", "new", "newsletter", "desc", "a8f5f167f44f4964", "email", "2026-12-20", "true", "rust", "x86_64"];
const TEXTS: [&str; 12] = [
    "red shoes", "ana@example.com", "https://example.com/a?b=c", "Zoë Müller", "50% off", "C++", "東京", "a, b & c",
    "12:30", "São Paulo", "(555) 010-0199", "what is a form?",
];
const PROSE: &str = "A form is a list of names and values. Each space becomes a plus sign, and each comma, question \
    mark or colon becomes three characters: a percent sign and two digits. ";

// `best` is for all the forms together.
fn report(name: &str, input: &str, count: usize, best: u64) {
    let each = best * 100 / count as u64;
    println!("{:<10} {:<12} {:>6}.{:02} ns", name, input, each / 100, each % 100);
}

fn time(name: &str, input: &str, count: usize, mut run: impl FnMut()) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        run();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, input, count, best);
}

fn all_of(input: &str, forms: &[Pairs]) {
    let mut texts: Vec<String> = Vec::new();
    for pairs in forms {
        let mut form = Serializer::new(String::new());
        for pair in pairs {
            form.append_pair(&pair.0, &pair.1);
        }
        texts.push(form.finish());
    }
    let texts: &[String] = &texts;

    time("parse", input, forms.len(), || {
        for text in black_box(texts) {
            for pair in parse(text.as_bytes()) {
                black_box(pair.0.len() + pair.1.len());
            }
        }
    });
    time("serialize", input, forms.len(), || {
        for pairs in black_box(forms) {
            let mut form = Serializer::new(String::new());
            for pair in pairs {
                form.append_pair(&pair.0, &pair.1);
            }
            black_box(form.finish().len());
        }
    });
    time("pieces", input, forms.len(), || {
        for pairs in black_box(forms) {
            for pair in pairs {
                for piece in byte_serialize(pair.1.as_bytes()) {
                    black_box(piece);
                }
            }
        }
    });
}

pub fn all() {
    let mut random = Random { state: 1 };
    let mut words: Vec<Pairs> = Vec::new();
    let mut texts: Vec<Pairs> = Vec::new();
    let mut prose: Vec<Pairs> = Vec::new();
    let mut tokens: Vec<Pairs> = Vec::new();
    for _ in 0..256 {
        let mut pairs: Pairs = Vec::new();
        let mut others: Pairs = Vec::new();
        for _ in 0..4 {
            pairs.push((random.one_of(&NAMES).to_string(), random.one_of(&WORDS).to_string()));
            others.push((random.one_of(&NAMES).to_string(), random.one_of(&TEXTS).to_string()));
        }
        words.push(pairs);
        texts.push(others);
    }
    for _ in 0..16 {
        let mut long = String::new();
        let mut token = String::new();
        while long.len() < 4000 {
            long.push_str(PROSE);
        }
        for _ in 0..4096 {
            let place = random.below(64);
            let all = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            token.push_str(&all[place..place + 1]);
        }
        prose.push(vec![("text".to_string(), long)]);
        tokens.push(vec![("token".to_string(), token)]);
    }
    all_of("words", &words);
    all_of("texts", &texts);
    all_of("4 KiB prose", &prose);
    all_of("4 KiB token", &tokens);
}
