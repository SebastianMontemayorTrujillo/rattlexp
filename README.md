# rattlexp

Experiments with [Rattle](https://github.com/anthropics/rattle), Anthropic's research language released on 17 December 2026. Rattle looks like Rust, but it proves programs correct all the way down to the x86 bytes that run.

> Rattle is a research preview. Upstream says it is not maintained, not security audited, and has known holes. Don't use it in production.

## What Rattle is, in one page

- **Rust with proofs.** Rattle uses Rust's syntax, types, MIR and standard library. Wherever the type system can't show code is safe, Rattle asks for a proof. You use the same machinery to prove that the code is correct.
- **Contracts are written in AnTT.** AnTT is a cubical type theory and proof assistant that ships with Rattle, similar to Agda or Lean. Functions get `requires { P }` and `ensures { Q }` clauses. The clauses never run.
- **Proved down to machine code.** MIR has formal semantics. The verified backends prove that they preserve those semantics into an x86-64 Linux executable. The parts you have to trust are the front end (source to MIR), AnTT, and a formal model of x86 and Linux.
- **Built for agents.** The design assumes models write most of the code and proofs, and a checker decides whether they hold. The repo ships two Agent Skills for this. They're linked into [`.claude/skills`](.claude/skills), so Claude Code picks them up in this repo.
- **The demos are serious.** They include a verified zlib about 1.5x faster than libdeflate, a verified compiler, and a ray tracer proved from real-number physics down to SIMD. AnTT also checks nearly all of Mathlib and a 1.4 GB proof of the Generalized Riemann Hypothesis.

## Cheat sheet

These notes are condensed from [`upstream/rattle/docs/GUIDE.md`](upstream/rattle/docs/GUIDE.md).

**A crate has 4 parts.** `src/*.rt` holds the code and its contracts. `specs/*.antt` holds the definitions that contracts use. `proofs/*.antt` holds the proofs. `BUILD.bazel` holds a `rattle_library` or `rattle_binary` rule. A build verifies the crate and fails unless every proof checks.

**Two dialects.** `#![dialect(Rust)]` or a `.rs` file gives you ordinary Rust semantics: overflow panics and out-of-bounds indices panic. Rattle proves this code memory safe without any proofs from you. Plain Rattle has no run-time checks, so every `+`, `/`, `<<`, `a[i]` or `as` cast creates a goal you must prove.

**Contract clauses**

| Syntax | Meaning |
|---|---|
| no contract | No undefined behavior and no IO except through arguments or statics. The function may panic or loop. |
| `requires { P }` | Each caller proves `P`. Nothing checks it at run time. |
| `ensures { Q }` | `Q` holds if the function returns. `result` is the return value. |
| `#[never_panics]` | The function doesn't panic. |
| `#[total]` | The function doesn't panic and terminates. Total code does no IO. |
| `#[unconfined]` | The function may do any IO, such as `println!`. |

**Inside a clause** you are writing AnTT:
- Functions are applied without parentheses: `specs.larger x y`.
- The logic symbols are `≡` (equals), `×` (and), `⊎` (or), `→` (implies) and `ℕ`/`ℤ` (natural numbers and integers).
- For a `&x`, `x.now` is the value it points to. For a `&mut x`, `x.old` and `x.new` are its values before the call and when the borrow ends.

**Types are linear by default.** A value must be used exactly once. `#[derive(Drop)]` makes a type behave like normal Rust (affine), and `Copy` works as usual.

**Ghost state.** `ghost` fields exist only in proofs, for example `ghost even: { n % 2 ≡ 0 }`. Code that creates or changes the value has to prove the invariant. `impl Model` says what mathematical value a type stands for in contracts.

**Proofs** are records that you fill in. The compiler generates `needs.<fn>-needs` with one field per goal. Write `?` for a hole and the build prints what that spot needs. You can also add `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic` to `proofs/Lib.antt` and let a tactic try every goal. Loop invariants and termination measures go in `proofs/Invariants.antt`.

**Differences from Rust:**
- Panics abort with `SIGILL`. Nothing unwinds.
- Monomorphization is optional, as in Swift.
- `str`, `[T]` and `dyn` are not types: `&[T]` is a library struct.
- `Mutex<T, Leveled>` proves deadlock freedom.
- Pinning is built into the language (`&pin mut`).

**Not there yet:** `union`, `static mut`, `asm!`, proc macros, build scripts, a package manager, most library functional contracts, verified FFI, and any target other than x86-64 Linux.

## This repo

| Path | What |
|---|---|
| `upstream/` | `anthropics/rattle` as a git submodule, pinned to `3237c14` (17 Dec 2026) |
| `crates/hello/` | Step 1: a Rust-dialect binary with no contracts, proved memory safe |
| `crates/segtree/` | A range-sum segment tree in the Rust dialect, with `#[test]`s. It is plain Rust too: `rustc --test` passes |
| `crates/segtree_proved/` | The same segment tree in plain Rattle, with a functional-correctness contract, specs, loop invariants and lemmas. Its specs and all 20 lemmas pass AnTT on a Mac (`crates/segtree_proved/check-lemmas.sh`). The Rattle side (contracts, invariants, generated goals) is not yet checked: see `proofs/Lib.antt` for what is left |
| `crates/max/` | Step 2: plain Rattle with `ensures` contracts on `max` and `min`, specs and hand proofs |
| `MODULE.bazel`, `.bazelrc` | Use Rattle from an outside Bazel module, following `upstream/rattle/tests/outside` |
| `.claude/skills/` | Symlinks to the upstream `rattle` and `antt` agent skills |

**Status:** nothing here has been built with Rattle yet. `segtree`'s tests pass under plain `rustc`. The crates follow upstream's examples closely, but they are untested.

## Building it

Rattle only runs on **x86-64 Linux with AVX2**. Bootstrapping the compiler needs **32 GiB of RAM**, about 10 GB of disk, and 4 to 6 hours on 12 cores. An Apple-silicon Mac can't do this, so use a cloud x86 box.

```sh
git clone --recurse-submodules https://github.com/SebastianMontemayorTrujillo/rattlexp
cd rattlexp/upstream/rattle
# Needs gcc, rustup, Bazelisk installed as `bazel`, Bash 4.4+ and GNU coreutils.
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh                     # builds build/rattle

cd ../..                           # back to rattlexp
bazel run //crates/hello           # prove and run
bazel build //crates/max           # build fails unless the proofs check
bazel test //crates/segtree:segtree_test
bazel run //crates/max:max.dev     # fast incremental re-check while editing
```

To skip proofs while you iterate, use `rattle build --unproved`. It gives no guarantees. See `upstream/rattle/README.md`.

## Next experiments

1. Ask Claude to delete the hand proofs in `crates/max/proofs/Lib.antt` and use `default_tactic` instead. Does `auto` close the goals?
2. Add `clamp(x, lo, hi)` with `requires { lo ≤ hi }`, and see what goals the compiler prints.
3. Write a loop, such as summing a `&[u8]` into a `u64`, and give it an invariant in `proofs/Invariants.antt`.
4. Port one of the `upstream/rattle/tests/first_programs` from the Rust dialect to plain Rattle, and add contracts.
5. Read [`THREAT_MODEL.md`](upstream/rattle/docs/THREAT_MODEL.md) to see what a proof actually covers.

## Sources

- [anthropics/rattle](https://github.com/anthropics/rattle): the README, `rattle/docs/GUIDE.md` and `skills/`
- [OfficeChai coverage](https://officechai.com/ai/anthropic-releases-rattle-a-rust-like-language-built-to-prove-ai-written-code-is-correct/)
- [AI Weekly coverage](https://aiweekly.co/alerts/anthropic-releases-rattle-verified-rust-like-systems-language)

The code adapted from upstream is Apache-2.0, © 2026 Anthropic PBC.
