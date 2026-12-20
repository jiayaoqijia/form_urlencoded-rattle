# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`parse` gives the pairs of the URL standard's parser, for any bytes.** Its iterator gives them in order and then ends,
each as valid UTF-8. A name or a value is borrowed exactly if it stands for itself. The contract is in
[`src/lib.rt`](form_urlencoded/src/lib.rt), and which pairs a text has is in
[`specs/Form.antt`](form_urlencoded/specs/Form.antt).

**`Serializer` writes the text of the URL standard's serializer**, and leaves what is before the form as it is. The
contracts are in [`src/serializer.rt`](form_urlencoded/src/serializer.rt).

**What is written is read back as the same pairs**, for all names and values that are valid UTF-8. Pairs that are added
to any text come after its own. These laws are in [`specs/Laws.antt`](form_urlencoded/specs/Laws.antt).

**Reading never panics, and always ends.** With a `String` or a `&mut String`, a method of `Serializer` panics only
after `finish`, and `clear` also if the form starts in the middle of a character. Nothing is proved about when
`extend_pairs` and `extend_keys_only` return or panic, since that depends on the iterator.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom. The library has
  two `unsafe` blocks, in `write.rt`, and it is proved that they do what `unsafe` asks of them.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time of a call depend on the data? | Yes |
| Does it behave as the Rust crate does? | 721,316 cases give the same results. The contracts say nothing of the crate |
| Does it do all that the URL standard has? | No. It writes forms in UTF-8 only |
| Is the definition the URL standard's? | It follows its steps, for you to compare. The proof checker computes [some examples](form_urlencoded/specs/Examples.antt) from it, and proves that the standard's sets of characters give the same escapes |
| Is `size_hint` right? | The tests compare it with the Rust crate. Rattle's `Iterator` gives `size_hint` no contract, and an impl can't add one, so the build accepted two bugs planted there |
| What does `Debug` print? | It has no contract |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 120 lines, in `Form.antt`, `Percent.antt` and `Utf8.antt` in
  [`specs`](form_urlencoded/specs).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone, without a cache from earlier builds. A later build may use one.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
