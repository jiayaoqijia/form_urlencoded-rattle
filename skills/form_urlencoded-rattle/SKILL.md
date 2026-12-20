---
name: form_urlencoded-rattle
description: "Use form_urlencoded-rattle, which reads and writes HTML forms and query strings (application/x-www-form-urlencoded) in Rattle, with proofs. Use when Rattle code (.rt files) handles a query string, URL parameters, a form body or an OAuth token request, when porting Rust code that uses the `form_urlencoded` crate, or when a proof needs that a form is read back as it was written."
license: GPL-3.0-only
---

# form_urlencoded-rattle

It reads names and values from a text such as `q=red+shoes&page=2`, and writes such texts, as the URL standard says. Its
contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `form_urlencoded-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/form_urlencoded-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "form_urlencoded_rattle")
   local_path_override(module_name = "form_urlencoded_rattle", path = "../form_urlencoded-rattle")
   ```

3. Add `"@form_urlencoded_rattle//form_urlencoded"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with three contracts and their proofs. Copy from it, since every build of
the library checks it.

## Call it

```rattle
use form_urlencoded::{Serializer, byte_serialize, parse};

let mut query = Serializer::new(String::new());
query.append_pair("q", words).append_pair("page", "2");
let query: String = query.finish();

for (name, value) in parse(query.as_bytes()) { .. }            // two CowStr, borrowed where possible
let all: Vec<(String, String)> = parse(query.as_bytes()).into_owned().collect();

let value: String = byte_serialize(words.as_bytes()).collect();  // one name or value
```

- **Never join names and values by hand.** A `&`, `=`, `+`, `%` or `#` in one of them would change the form.
- **`parse` takes bytes and has no errors.** What isn't UTF-8 becomes U+FFFD. Give it the part after the `?`, without
  the `#` and what follows.
- **A name can come more than once**, and the order counts. Decide what your program does then: the library gives all.
- **A missing `=` and an empty value are the same** for a reader.
- **To add to a text that is there**, such as a URL with a `?`, use `Serializer::for_suffix(&mut url, place)` with the
  place after the `?`. What follows it has to be a form already. `new` takes the whole text for a form.
- **After `finish` every method panics.** `clear` also does if the form starts in the middle of a character.
- A form isn't a path: there a space is `%20`. Use `percent-encoding-rattle` for other parts of a URL.

## Prove with it

`Rattle.form_urlencoded.specs` has the definitions. A text is the list of its bytes, and a `Pair` is two of them:

| Word | Meaning |
|:--|:--|
| `parse input` | The pairs that the text has |
| `serialize pairs` | The text for these pairs |
| `add_pair form pair`, `add_name form name` | A form with one more |
| `text part`, `serialize_bytes bytes` | One name or value, read and written |
| `with_pair start pair text`, `with_pairs start pairs text` | The text with pairs added to the form that starts there |
| `AreText pair`, `Each AreText pairs` | The names and values are valid UTF-8 |
| `IsFinished s` | `finish` was called |

A `Parse` is the bytes that are left, in contracts. A `Serializer` is `record { target; start }`, with `target` as
`Some it`, or `None` after `finish`.

What the calls say. `.dev` prints the names of the facts, which can be a little different if a function has two such
calls:

| After | The fact is |
|:--|:--|
| `parse(x)`, `byte_serialize(x)` | `known.parse.ensures.value : result ≡ x.now`, the bytes that are left |
| `s.append_pair(a, b)` | `known.append_pair.ensures.adds`, that the text becomes `with_pair start (a.now, b.now)` of it, and `.ensures.are_text : AreText (a.now, b.now)` |
| `s.extend_pairs(it)` | `known.extend_pairs.ensures.adds`, with the items of `it`, the pairs that they stand for, and `Each AreText` of these |
| `s.finish()` | `known.finish.ensures.value`, that the target was there and is the result |

`Rattle.form_urlencoded.specs.Laws` has the laws that callers need:

| Law | Says |
|:--|:--|
| `comes_back pairs are` | `parse (serialize pairs) ≡ pairs`, where `are : Each AreText pairs` |
| `come_after form pairs are` | `parse (foldl add_pair form pairs) ≡ parse form ++ pairs` |
| `name_comes_back form name is some` | The same for `add_name` and a name that isn't empty |
| `owned_in_turn input pairs all` | What `into_owned` gives until it ends is `parse input` |
| `pairs_in_turn input items all` | The same for `parse`, with `contents` of each `Cow` |
| `pieces_in_turn bytes pieces all` | The pieces of `byte_serialize` together are `serialize_bytes bytes` |
| `starts_there start pairs text fits`, `new_form pairs` | What `with_pairs` is, in terms of `add_pair` and `serialize` |
| `is_text part`, `is_ascii bytes are` | What is read is valid UTF-8, and what is written is ASCII |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `comes_back` and `owned_in_turn`. A `str` is known to be
valid UTF-8 only from a call that says so. `append_pair` does, and the example passes that on as a clause of its own.

If your function calls a method of `Serializer`, show that it isn't finished: `new` and each `append` say so in their
contracts. For `String` and `&mut String` there is nothing else to show.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
