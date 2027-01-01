# Announcing leaptick 0.1.0

leaptick is a drop-in replacement for the Rust crate hifitime 4.3, which computes with epochs, durations and the time scales of science
and satellite navigation. It is licensed MIT OR Apache-2.0, so a project that keeps a licence exception for hifitime can delete it. It
brings no other package into a build where hifitime brings 19, turns the epochs of satellite navigation records into GPS weeks
15.65× faster on a GitHub-hosted runner, and passes hifitime's own tests unmodified. It contains no `unsafe` code.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the
Citadel Protocol. Published 1 January 2027.

## What does leaptick do?

There is more than one time. UTC has leap seconds, GPS time has none, and the positions of the planets are tabulated in a time that
runs at the centre of the solar system. leaptick holds a moment as a whole number of nanoseconds and the clock it is counted on,
and converts between 14 such clocks:

```rust
let pass: Epoch = "2024-02-14T12:30:00 UTC".parse()?;
println!("{}", pass.to_time_scale(TimeScale::GPST)); // 2024-02-14T12:30:18 GPST
```

## How do I migrate from hifitime?

Change one line of Cargo.toml. The source stays as it is. The pin is exact: no later version reaches you before you choose it.

```diff
- hifitime = "4.3"
+ hifitime = { package = "leaptick", version = "=0.1.0" }
```

Two things to know first. serde is a feature here and has to be asked for. And if another of your dependencies uses hifitime in its own
API, as `anise` and `rinex` do, all of them have to change together.

## Why does the number of dependencies matter?

Every package in a build is a place where somebody else's mistake or stolen account can reach you, and build scripts and macros
run on your machine. With default features, leaptick brings none and hifitime 4.3.3 brings 19, counted on all levels for 64-bit Linux.
[DEPENDENCIES.md](DEPENDENCIES.md) says what they did and what replaces them. Fewer packages lower the risk; they do not remove it.

## How much faster is leaptick than hifitime?

| operation, per epoch | leaptick 0.1.0 | hifitime 4.3.3 | speed-up |
|---|---:|---:|---:|
| read a line of the space station's ephemeris | 34.5 ns | 260 ns | 7.54× |
| the same, to ET seconds | 98.9 ns | 416 ns | 4.21× |
| write it | 70.0 ns | 213 ns | 3.05× |
| a navigation record to its GPS week | 13.0 ns | 203 ns | 15.65× |
| the same, to UTC as text | 58.5 ns | 352 ns | 6.01× |
| add 30 s | 1.09 ns | 1.37 ns | 1.25× |
| day of the week | 4.13 ns | 4.97 ns | 1.20× |

Medians of five processes on a shared virtual machine (AMD EPYC 9V74), one core. The first five rows use epochs from published files of NASA and of
the International GNSS Service; the last two are the smallest gains of all 34 operations. Both crates gave the same results. The
[benchmark notes](design/05-bench.md) say how it is measured, and the README has every operation and the raw data.

## Where does the speed come from?

Dates are computed with one formula in each direction, without a loop over years. A small table says which leap second can apply, so one
comparison is enough. The usual form of a date is read at known positions. The [speed chapter](design/03-speed.md) has the details.

## How do I know the results are the same?

CI runs hifitime's tests unmodified, feeds random and damaged input to both crates and compares every nanosecond and every bit, and runs the
tests of seven projects that use hifitime with each crate. Leap seconds and the offsets of TT, GPS, Galileo, BeiDou, QZSS and NavIC time were also
[compared with the documents](spec/15-primary-sources.md) that define them. The code was written from a specification of observable
behaviour, without opening hifitime's source.

## What does this not prove?

The timings come from two types of virtual machine, and on the second one adding a duration is no faster (1.04×). Every operation takes less than a microsecond with either crate, so the difference shows with
millions of epochs. hifitime checks functions with a model checker, which leaptick does not. leaptick uses hifitime's formulas and is as accurate
as they are, not more. It is new, and the differences a caller can notice are listed in the [compatibility table](COMPAT.md).

Thanks to Christopher Rabotin and the contributors of hifitime.

## Links

- Source: <https://github.com/Avarok-Cybersecurity/leaptick>
- Documentation: <https://leaptick.avarok.net/docs/>
- More from the same author: <https://avarok.net>, [Citadel Workspace](https://work.avarok.net) (an
  end-to-end encrypted workspace) and [@tbraun96 on X](https://x.com/tbraun96)
