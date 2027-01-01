# Should you replace hifitime with leaptick?

Probably not, unless your project only accepts permissive licences, you want fewer packages in your build, or you convert
millions of epochs.

hifitime is a very good crate. It knows more about time than most of us ever will, it has been downloaded more than 1.7 million
times, and its licence, MPL-2.0, asks something only about hifitime's own files. Most projects can use it and never think about
it again.

Some projects check every dependency's licence automatically and accept permissive ones only. For hifitime they have to write an
exception. [Graphcal](https://github.com/graphcal-lang/graphcal/blob/f81d1cb96e9aadfe66ff7454b9ef6044187ce816/deny.toml) has one,
with a comment that says why it is fine.
[Repeater](https://github.com/takkt-ag/repeater/blob/d2f13e27b8de2348a0d672de541fd0643c35e7ac/deny.toml) has one with four lines
that list what has to be done to meet the licence. It is fine. It is also a comment somebody had to write.

leaptick is for projects like those. It is MIT or Apache-2.0, and it takes hifitime's place with one line:

```diff
- hifitime = "4.3"
+ hifitime = { package = "leaptick", version = "=0.1.0" }
```

Then the exception can go. The pin is exact, so no later version reaches you before you choose it. If you serialise epochs, add
`features = ["serde"]`.

There is a second reason, for everyone. With default features, hifitime 4.3.3 brings 19 other packages into a build. leaptick
brings [none](DEPENDENCIES.md). Each one is a place where a mistake or a stolen account somewhere else can reach you. Having none
lowers that risk. It doesn't remove it: you still depend on leaptick.

## The case against, as strong as I can make it

**"MPL-2.0 is not a problem."** For most, it isn't. You can use hifitime in a closed product today. If no tool and no person ever
asks you about it, this reason is not yours.

**"It's version 0.1, and hifitime has nine years behind it."** This is the best objection, and my word is no answer to it. Tests
are. hifitime's own 131 tests for its default features pass against leaptick unmodified. Random and damaged input goes through both, and every nanosecond and
every bit of every number has to match. Seven projects that use hifitime run their tests with leaptick on every change, with the
same outcome. The few known differences are [listed](COMPAT.md). If something is still wrong, undoing the change is the same one line.

**"hifitime is formally verified. Yours is not."** True. hifitime checks many functions with a model checker, which proves that they
don't panic for any input. leaptick has tests, comparison and fuzzing instead. That is evidence, and less than a proof. If you need the
proof, stay.

**"Nobody waits for 200 nanoseconds."** Right, if you have a hundred dates. Turning the clock time of a satellite's navigation record into
a GPS week takes 13.0 ns instead of 203 ns. A day of observations has millions of epochs, and there you might see it. Measure before you
believe me.

**"You ran the benchmark yourself."** I did, on GitHub's machines, with a script and raw data that are public. The real inputs are an
ephemeris of the space station and files of the International GNSS Service. The weak spots are public too: finding the day
of the week is only 1.20× as fast, and adding a duration 1.25×. On a second machine, adding was no faster at all.

**"My other crates use hifitime."** Then this is harder. If `anise`, `nyx-space` or `rinex` is in your build, their epochs and leaptick's
are different types. All of them have to change together, which Cargo's `[patch]` can do. It is more than one line, and you
may not want it.

**"Another crate from a stranger is a supply-chain risk."** A fair worry, and the reason for the exact pin and for no dependencies at
all. It has no `unsafe` code, and crates.io accepts new versions only from the public release workflow. You still have to trust
someone. This leaves fewer of them.

**"Why not just contribute to hifitime?"** For a bug or one faster function, that's the right thing to do. This didn't fit in a pull
request, for two reasons.

The first is the licence. A pull request can't change it. GitHub lists 50 contributors to hifitime, and the ones whose code is in it would
have to agree.

The second is size. Going from 19 dependencies to none, moving serde out of the default features and computing dates in another way
means replacing most of the crate. As a pull request, that's months of review for people who never asked for it, and a risk for
everyone who already depends on hifitime. Saying no to that would be the right answer.

A separate crate asks nothing of anyone. hifitime stays as it is, and whoever tries leaptick can go back with one line.

## So, should you?

- You have a licence exception for hifitime: try it, and keep it only if your own tests agree.
- You want fewer packages in your build: compare `cargo tree` before and after.
- You convert millions of epochs, or need the same bits on every platform or on a small device: measure it with your own data.
- None of these: stay with hifitime. It is good software.

Thanks to Christopher Rabotin and hifitime's contributors, for the crate that set the standard leaptick is tested against, and to the
International GNSS Service and NASA for data that anyone can use.
