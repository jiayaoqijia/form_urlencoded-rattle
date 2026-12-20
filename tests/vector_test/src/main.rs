// Copyright 2026 The form_urlencoded-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle/src/main.rs say how to read it.

use form_urlencoded::{Serializer, byte_serialize, parse};
use std::borrow::{Cow, CowStr};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn part(output: &mut String, part: &CowStr<'_>) {
    let kind = if matches!(part, Cow::Borrowed(_)) { 'B' } else { 'O' };
    output.push_str(&format!("{}:{}:", part.len(), kind));
    output.push_str(part);
}

// Nothing if `into_owned` gives other pairs.
fn pairs(input: &[u8]) -> Option<String> {
    let mut output = String::new();
    let mut owned = parse(input).into_owned();
    for (name, value) in parse(input) {
        part(&mut output, &name);
        part(&mut output, &value);
        match owned.next() {
            Some(pair) => {
                if pair.0.as_str() != &*name || pair.1.as_str() != &*value {
                    return None;
                }
            }
            None => return None,
        }
    }
    if owned.next().is_some() { None } else { Some(output) }
}

fn pieces(input: &[u8]) -> Option<String> {
    let mut output = String::new();
    let mut pieces = byte_serialize(input);
    loop {
        let (low, high) = pieces.size_hint();
        output.push_str(&format!("{}:{} ", low, high.unwrap_or(usize::MAX)));
        match pieces.next() {
            Some(piece) => {
                output.push_str(&format!("{}:", piece.len()));
                output.push_str(piece);
            }
            None => return Some(output),
        }
    }
}

struct Step {
    kind: u8,
    a: String,
    b: String,
}

fn steps(input: &[u8]) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut from = 0;
    while from < input.len() {
        let kind = input[from];
        let (a, next) = number(input, from + 2);
        let (b, start) = number(input, next);
        let text = |from: usize, to: usize| std::str::from_utf8(&input[from..to]).unwrap().to_string();
        steps.push(Step { kind, a: text(start, start + a), b: text(start + a, start + a + b) });
        from = start + a + b;
    }
    steps
}

// The same with a `String` and with one that is lent, or nothing if they differ.
fn written(steps: &[Step]) -> Option<String> {
    let mut lent = steps[0].a.clone();
    let mut form = Serializer::for_suffix(steps[0].a.clone(), steps[0].b.len());
    {
        let mut other = Serializer::for_suffix(&mut lent, steps[0].b.len());
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for step in &steps[1..] {
            match step.kind {
                b'p' => {
                    form.append_pair(&step.a, &step.b);
                    other.append_pair(&step.a, &step.b);
                }
                b'k' => {
                    form.append_key_only(&step.a);
                    other.append_key_only(&step.a);
                }
                b'c' => {
                    form.clear();
                    other.clear();
                }
                b'x' => pairs.push((step.a.clone(), step.b.clone())),
                b'y' => names.push(step.a.clone()),
                b'X' => {
                    form.extend_pairs(&pairs);
                    other.extend_pairs(std::mem::take(&mut pairs));
                }
                _ => {
                    form.extend_keys_only(&names);
                    other.extend_keys_only(std::mem::take(&mut names));
                }
            }
        }
        other.finish();
    }
    let output = form.finish();
    if output == lent { Some(output) } else { None }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (input, next) = number(&data, from + 2);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let input = &data[start..middle];
        let answer = match data[from] {
            b'p' => pairs(input),
            b'b' => pieces(input),
            _ => written(&steps(input)),
        };
        let is_right = match answer {
            Some(answer) => answer.as_bytes() == &data[middle..end],
            None => false,
        };
        if is_right {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
