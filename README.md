<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">form_urlencoded-rattle</h1>

<p align="center">
  <strong>The syntax of HTML forms and query strings, read and written, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/servo/rust-url/tree/main/form_urlencoded"><code>form_urlencoded</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <a href="#unsafe-code"><img src="https://img.shields.io/badge/unsafe-2%20blocks%2C%20proved-brightgreen" alt="unsafe: 2 blocks, proved" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20form__urlencoded%201.2.3-721%2C316%20cases-blue" alt="tested against form_urlencoded 1.2.3: 721,316 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-url"><img src="https://img.shields.io/badge/port%20of-form__urlencoded-dea584?logo=rust&amp;logoColor=white" alt="port of: form_urlencoded" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#which-pairs-a-text-has">Which pairs a text has</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

When a browser sends a form, and in most query strings, names and values are in the syntax
`application/x-www-form-urlencoded`. A program that writes it has to escape each character that means something there.
If it misses one, what a user types can add a field or change another one. Here it is proved that whatever names and
values are written, a reader gets just those back, and that both directions do what the URL standard says.

```rust
use form_urlencoded::{Serializer, parse};

let mut form = Serializer::new(String::new());
form.append_pair("foo", "bar & baz").append_pair("saison", "Été+hiver");
let text = form.finish();
assert!(text == "foo=bar+%26+baz&saison=%C3%89t%C3%A9%2Bhiver");
println!("{}", text);

for (name, value) in parse(b"foo=bar+%26+baz&saison=%C3%89t%C3%A9%2Bhiver&&x%zz=%ff") {
    println!("{} is {}", name, value);
}
```

```
foo=bar+%26+baz&saison=%C3%89t%C3%A9%2Bhiver
foo is bar & baz
saison is Été+hiver
x%zz is �
```

| Claim | Basis |
|:--|:--|
| `parse` gives the pairs that the parser of the URL standard gives, for any bytes | **Proved** |
| `Serializer` writes the text that the serializer of the URL standard writes | **Proved** |
| Pairs that are written are read back as they were, whatever text they have | **Proved** |
| It gives the same results as the Rust crate, in 721,316 cases | **Tested** |
| It is 1.1 to 2 times as fast as the Rust crate, and 19 to 75 times on long values with nothing to escape | **Measured**, on one machine |

**Related work.** Others have read and written forms in Rattle too:

- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/blob/37c92ce4199dd8dd0287f99f08d2b57400cc9342/percent_encoding/src/lib.rt)
  encodes and decodes a name or a value. Its contracts give the lengths of the results.
- [grandimam/fang](https://github.com/grandimam/fang/blob/f9f5f65f7492c2f959c35e52077a7a93bf55b251/fang/src/request.rt),
  a web framework, reads query strings, without contracts.
- [KiwiPopLLC/raxum](https://github.com/KiwiPopLLC/raxum/blob/8db23b9b9233a238b927aaa0982f5702bc2ef2d7/src/extract.rt)
  reads them too. Its contract says nothing of the result.
- [percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle), by the same authors, is the layer
  below. Some code and proofs here are from there.

This one adds the interface of the Rust crate, contracts that give the exact result of every function, from a
definition that follows the URL standard, and the proof that what is written is read back.

## Features

- **Proved from the [URL standard](https://url.spec.whatwg.org/#application/x-www-form-urlencoded)**: its parser, its
  serializer, and the UTF-8 decoder that the parser uses.
- **Every input has a result.** `parse` takes any bytes, never panics, and gives only valid UTF-8.
- **Proved laws for callers**: pairs come back, pairs that are added come after the others, and the output is ASCII.
- **Little copying.** A name or a value that stands for itself is borrowed from the input, and it is proved that only
  such ones are.
- **Nearly all of the Rust crate's interface.** [What is missing](#what-is-missing) is short.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/form_urlencoded-rattle.git
cd form_urlencoded-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/form.bin)
bazel run //tests/vector_test -- $PWD/tests/vectors/form.bin
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more. The test cases are a file of 56 MiB.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "form_urlencoded_rattle")
local_path_override(module_name = "form_urlencoded_rattle", path = "../form_urlencoded-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@form_urlencoded_rattle//form_urlencoded",
    ],
)
```

## Which pairs a text has

There is no text that isn't a form, so `parse` has no errors. Some results may surprise you. They are those of the URL
standard and of the Rust crate:

| Text | Pairs |
|:--|:--|
| `a=b&c` | `a` is `b`, and `c` is empty |
| `&&a==&` | `a` is `=`. Nothing is between two `&`, and only the first `=` ends a name |
| `=` | an empty name with an empty value |
| `a;b=c` | `a;b` is `c`, since `;` separates nothing |
| `a+%2b%zz%` | `a +%zz%` has an empty value. A `%` without two digits stays as it is |
| `%E6%9Da` | `�a` has an empty value. Each error in UTF-8 becomes one U+FFFD, as the encoding standard counts errors |
| `%EF%BB%BF` | U+FEFF has an empty value. A byte-order mark isn't removed |

**Not every pair comes from one text, and not every text comes back.** `c` and `c=` are the same pair, and the
serializer writes `c=`. So reading and then writing can change a text, though its pairs stay the same.

**Names without a `=`.** The standard's serializer always writes the `=`, and `append_key_only` leaves it out. An empty
name then writes nothing at all, or only a `&`, and no pair comes back.

**A form within a text.** With `for_suffix` the form starts at a place in a text that is there already, such as after
the `?` of a URL. What is before that place stays, and what is after it has to be a form already: the library doesn't
check it. If the place is in the middle of a character, `clear` panics, as `String::truncate` does. The documentation of
the Rust crate doesn't mention this panic. It does say that each method panics after `finish`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition that follows the steps of the standard. This is the main part of
[`form_urlencoded/specs/Form.antt`](form_urlencoded/specs/Form.antt), where a text is the list of its bytes, 38 is `&`,
61 is `=`, 43 is `+`, and 32 is a space:

```
split [] = [ [] ]
split (c ∷ rest) = cond (eqb c 38) ([] ∷ split rest) (put_first c (split rest))

cut [] = ([], [])
cut (c ∷ rest) = cond (eqb c 61) ([], rest) (c ∷ (cut rest).0, (cut rest).1)

text part = utf8_text (decode (spaced part))

parse input = map (λ pair. (text pair.0, text pair.1)) (cut_all (split input))
```

So it splits at each `&`, leaves out the empty parts, cuts each other part at its first `=`, and reads both sides:
`spaced` turns each `+` into a space, `decode` is percent-decoding, and `utf8_text` is the UTF-8 decoder. The other
direction is:

```
serialize_byte c = cond (eqb c 32) [ 43 ] (cond (is_unchanged c) [ c ] (escape c))

add_pair output pair =
    output ++ separator output ++ serialize_bytes pair.0 ++ [ 61 ] ++ serialize_bytes pair.1

serialize pairs = foldl add_pair [] pairs
```

[`Percent.antt`](form_urlencoded/specs/Percent.antt) has `decode` and `escape`, and
[`Utf8.antt`](form_urlencoded/specs/Utf8.antt) has the decoder, with the table of the Unicode standard that says which
bytes are a character.

```mermaid
flowchart LR
    src["<b>form_urlencoded/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>form_urlencoded/specs</b><br/>the standard's steps"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>form_urlencoded/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `parse` | Its iterator gives the pairs of `parse input` in order, and then ends. Each name and value is borrowed exactly if it is the same as in the input |
| `Parse::into_owned` | The same pairs as `String`s |
| `byte_serialize` | Its pieces together are `serialize_bytes input`, and each piece is for one byte that changes or for all bytes up to the next such one |
| `Serializer::append_pair` | The form in the target becomes `add_pair form (name, value)`, and what is before the form stays. It also says that both texts are valid UTF-8, so that the laws below apply |
| `append_key_only` | The same without the `=` |
| `extend_pairs`, `extend_keys_only` | The same for each item that the iterator gives, in order |
| `clear` | The text is cut off where the form starts |
| `finish` | It gives the target back |

With a `String` or a `&mut String`, the methods of `Serializer` panic only after `finish`, and `clear` also if the form
starts in the middle of a character. Otherwise they return, except that nothing is proved about when the two `extend`
methods return or panic, because that depends on the iterator. Nothing else here panics, and each call ends. `Debug`
has no contract.

[`form_urlencoded/specs/Laws.antt`](form_urlencoded/specs/Laws.antt) has laws for callers:

| Law | Says |
|:--|:--|
| `comes_back` | `parse (serialize pairs) ≡ pairs`, if the names and values are valid UTF-8, as each `str` is |
| `come_after` | Pairs that are added to any text come after the pairs that it has |
| `name_comes_back` | So does a name without a `=`, unless it is empty |
| `is_text`, `is_ascii` | What is read is valid UTF-8, and what is written is ASCII |
| `pairs_in_turn`, `owned_in_turn`, `pieces_in_turn` | All that an iterator gives, taken together |
| `starts_there`, `new_form` | What a `Serializer` writes is the standard's `serialize`, after what was there |

[`form_urlencoded/specs/Examples.antt`](form_urlencoded/specs/Examples.antt) has texts that the proof checker computes
from the definition. It also has the standard's own way to say which bytes are escaped, as a chain of sets, and proves
that `is_unchanged` is the rest.

This is from [`example`](example). A browser sends a search, and a server reads it. The proof is that the server gets
the two fields and no others, whatever the user typed:

```rust
#[total]
fn received(words: &str, page: &str) -> Vec<(String, String)>
    ensures { result ≡ [ (specs.ascii "q", words.now), (specs.ascii "page", page.now) ] }
{
    fields(&search(words, page))
}
```

### Unsafe code

`write.rt` has two `unsafe` blocks. Both take bytes as a `str` without a check: the three characters of an escape, and a
run of letters, digits and the like. Rattle asks for a proof that the bytes are valid UTF-8 there, and it is given.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones of the public functions in
  [`src/lib.rt`](form_urlencoded/src/lib.rt) and [`src/serializer.rt`](form_urlencoded/src/serializer.rt), and the
  definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 432 | 449 | 1,914 |

That is between four and five lines of proof for each line of code. The longest parts are
about reading a name or a value, and about text that isn't valid UTF-8. The proof that pairs come back has about 260
lines. The proofs about looking for a byte and about tables are mostly from
[percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle).

## Design

```mermaid
flowchart LR
    text["input"] --> amp["up to the next <b>&amp;</b> or <b>=</b>"]
    amp --> part["a name or a value"]
    part --> any{"a <b>+</b> or <b>%</b><br/>in it?"}
    any -- "no" --> valid{"valid<br/>UTF-8?"}
    any -- "yes" --> decode["decoded into<br/>a new text"]
    decode --> same{"is it<br/>the same?"}
    same -- "yes" --> valid
    same -- "no" --> own["owned, with U+FFFD<br/>for each error"]
    valid -- "yes" --> borrowed["borrowed"]
    valid -- "no" --> own
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class amp,part,decode,own step
    class borrowed good
```

**Runs of bytes.** Both directions mostly look for the next byte that means something, and they look at 16 bytes at a
time. For one of two characters that takes two comparisons. Which bytes stay as they are in a form is looked up with
two shuffles: the low half of a byte picks a row of eight bits, and the high half picks one of them.

**A `Serializer` writes into a `String` directly.** It needs no text in between, and it can go on with a text that is
there already or with one that is lent to it.

**Borrowing.** A value such as `100%` has a `%` and still stands for itself. The code decodes it, sees that nothing
changed, and borrows it. This is as in the Rust crate, and the contract states it.

## API

| Part | Available |
|:--|:--|
| Functions | `parse`, `byte_serialize` |
| `Parse` | `Iterator`, `into_owned`, `Clone`, `Copy` |
| `ParseIntoOwned` | `Iterator` |
| `ByteSerialize` | `Iterator` with `size_hint`, `Debug` |
| `Serializer` | `new`, `for_suffix`, `clear`, `append_pair`, `append_key_only`, `extend_pairs`, `extend_keys_only`, `finish` |
| `Target` | For `String` and `&mut String` |
| `AsPair` | For `(K, V)` with two texts, and references to such. It stands for the Rust crate's bound `Borrow<(K, V)>` |

### What is missing

- **`encoding_override` and the type `EncodingOverride`**, which write a form in another encoding than UTF-8. Only
  pages in such an encoding need that.
- **A build without the standard library.** The Rust crate has a feature for it.
- **A contract for `size_hint`.** Rattle's `Iterator` has none for it, so it is only tested.

`extend_pairs` and `extend_keys_only` need no type arguments here. In Rust some calls do, such as
`extend_keys_only::<_, String>(names)`.

## Use it with an AI model

[`skills/form_urlencoded-rattle`](skills/form_urlencoded-rattle/SKILL.md) is a skill for Claude Code and other tools
that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/form_urlencoded-rattle
/plugin install form_urlencoded-rattle@form_urlencoded-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/form_urlencoded-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that adds a parameter to the query string of a URL, and prove that the others stay.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`form_urlencoded/src`](form_urlencoded/src) | The code, with its contracts |
| [`form_urlencoded/specs`](form_urlencoded/specs) | The definition, laws for callers, and examples |
| [`form_urlencoded/proofs`](form_urlencoded/proofs) | The proofs |
| [`example`](example) | A small program with contracts of its own, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 721,316 cases, and compares each with what the Rust crate 1.2.3 did. They are:

- each byte alone, at each of 36 places of a text, and as part of an escape
- every three of 28 bytes at the borders of what UTF-8 allows, as they are and percent-encoded, and every four of them
  that start with a byte from `C0` on
- texts of each length up to 130 and of up to 128 KiB, of letters, of random bytes, and of both
- what ends a run, such as `%`, `%4` or `é`, at each of 70 places around the groups of 16 bytes
- 200,000 forms made of random pieces, such as `&`, `=`, `%4g` and parts of characters
- 50,000 random series of calls to a `Serializer`, with each method and from any place, and what their results parse to

For `parse` each case also compares which names and values are borrowed, and that `into_owned` gives the same pairs. For
`byte_serialize` it compares each piece and each `size_hint`. Each series of calls runs with a `String` and with a
`&mut String`.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-five planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- reading: a colon is the digit 10, a value ends at a `;` too, a name ends only at a `&`, what follows a name without a
  `=` is lost, the value comes before the name, a `+` alone isn't noticed, a `+` stays a `+`, the first digit counts 15
  times, the first digit counts twice
- the text: a question mark takes the place of what isn't UTF-8, what isn't UTF-8 is left out of a name with an escape,
  a name that is the same isn't borrowed
- writing: `%7E` and `%7F` are swapped, a space is `%20`, the form starts with a `&`, a `;` separates the pairs, a `:`
  is between name and value, the value is written as the name
- looking for a byte, 16 at a time: a `~` stays, a `_` is escaped, some bytes from 128 on stay, a group is looked up by
  the wrong high halves, a group is searched for only one of two characters, a place in a later group is that in the
  group, the last byte always ends a run
- the `Serializer`: `clear` removes the whole text, a form starts at the end of the text, a form may start after the
  end, `append_key_only` writes a `=`, `extend_pairs` takes the whole text for the form, `extend_pairs` swaps name and
  value, `extend_keys_only` writes each name twice
- the iterators: `parse` takes every input for an empty one, `into_owned` swaps name and value, the first piece of
  `byte_serialize` comes again and again

Each refusal counts only if the build showed a goal of a contract that stays open, or a step of a proof that fails for
values that it printed. Some proofs name the steps of the code, so a change that does no harm can be refused too, only
because a name is gone or a step has another shape. Seven such harmless changes were built as a check, such as `0x10`
for `16`, `32` for `b' '` and a table written in decimal. Six built. The seventh, `start < text.len()` for
`text.len() > start`, was refused only because a proof names that step.

Two more bugs were accepted: a `size_hint` that promises at least two pieces, and one that promises at most one.
Rattle's `Iterator` gives `size_hint` no contract, and an impl can't add one. The tests compare each `size_hint` with
the Rust crate's.

</details>

## Benchmarks

Nanoseconds for each form, and the lower the better. `words` and `texts` are 256 forms of four pairs: in `words` nothing
has to be escaped, and in `texts` most values have something. `prose` is one value of 4 KiB with spaces and commas, and
`token` is one of 4 KiB in which nothing is escaped. `byte_serialize` is only for the values. `Rust` is
`form_urlencoded` 1.2.3, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last
column lets rustc assume it too.

| Call | Forms | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `parse` | words | **265** | 304 | 303 |
| | texts | **415** | 717 | 722 |
| | prose | **8,510** | 16,911 | 17,375 |
| | token | **601** | 11,233 | 11,253 |
| `Serializer` | words | **217** | 371 | 367 |
| | texts | **418** | 642 | 630 |
| | prose | **9,328** | 16,016 | 14,007 |
| | token | **534** | 30,184 | 30,967 |
| `byte_serialize` | words | **41** | 76 | 60 |
| | texts | **106** | 174 | 170 |
| | prose | **7,399** | 8,470 | 9,737 |
| | token | **393** | 29,613 | 30,020 |

The gap is so wide for `token` because the Rust crate looks at one byte at a time, and this one at 16. These are the
best of 3,600 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Who uses the Rust crate?

The crates `url` and `serde_urlencoded` do, and through them many web servers and clients in Rust.

### Can I put the output into a page?

Into a URL, yes: it has only ASCII letters, digits and `%+-._*&=`. In HTML each `&` still has to be written as `&amp;`.
The names and values that are read back can have any character, so escape them for wherever you put them.

### Why are there no errors?

Because the standard has none. If your program needs to refuse bad UTF-8, look for U+FFFD in the result, or use
[percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle), whose `decode_utf8` gives an error.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `form_urlencoded` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt` and `src/serializer.rt`, and `Form.antt`, `Percent.antt` and
`Utf8.antt` in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //form_urlencoded:form_urlencoded.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/form_urlencoded-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

form_urlencoded-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`form_urlencoded`](https://github.com/servo/rust-url), copyright (c) 2013-2016 The rust-url
developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
