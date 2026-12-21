# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each method of the map does what its contract says.** This holds for every type of key and value, and for every
sequence of calls. A contract sees a map as the list of its pairs, in the order of their keys. The contracts are in
[`rbtree/src/lib.rt`](rbtree/src/lib.rt) and [`rbtree/src/iter.rt`](rbtree/src/iter.rt), and their words are in
[`rbtree/specs/Lib.antt`](rbtree/specs/Lib.antt) and at the end of
[`rbtree/specs/Walks.antt`](rbtree/specs/Walks.antt).

**The nodes always make a red-black tree.** After every method:

- The root is black, and no red node has a red child.
- Every way down passes the same number of black nodes.
- The keys are in order, and no key is there twice.
- Each node of the vector is in the tree exactly once, so there are no lost nodes and no cycles.

This is `Sound` in [`rbtree/specs/Lib.antt`](rbtree/specs/Lib.antt). The type carries it, so a method that broke it
wouldn't build.

**The search counter is bounded.** For `n` pairs, `comparisons` returns a number `k` satisfying
`2 ^ k ≤ (n + 1) * (n + 1)`. The helper `find` bounds its counter by the height of the tree.
The code increments it once per visited node. The contract does not equate the counter with a trace of comparisons.

**The methods never panic, and always end.** The proof assumes the same of your own code that they call: the `cmp` and
`borrow` of your keys, and the destructors of your keys and values. Running out of memory or stack isn't a panic, and
ends the program.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the map needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| How long does a call take? | [Benchmarks](README.md#benchmarks), and a proved bound on the counter |
| How many steps do `insert` and `remove` take? | Nothing. They go down one path and back up, but no contract says so |
| How much memory does it use? No method makes the vector smaller | Nothing |
| Are pairs dropped as soon as they go, and once? | A test counts the drops of `Rc`s |
| Does it behave as `BTreeMap` does? | Replay covers 278,629 operations. The oracle supplies empty results for 11,644 invalid ranges |
| Do `root_place` and `node_at` show the tree as it is? | Their contracts promise nothing. The tests use them |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Your keys.** Rattle asks for a proof that `cmp` is a total order. A derive has it.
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
- Bazel can reuse earlier proof results. Use an empty disk cache and a fresh output base to recheck them.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
