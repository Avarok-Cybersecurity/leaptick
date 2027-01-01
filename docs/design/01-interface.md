# Interface

The crate is used in the place of hifitime 4.3, so the interface was not ours to design: the paths, types, fields,
defaults and results are hifitime's, written down in [../spec/](../spec/) from its published documentation and from
runs of the crate. A dependent renames the dependency and changes nothing else, or adds `features = ["serde"]` if it
serialises epochs.

What was left to decide:

- **serde is asked for.** hifitime has it in its default features, which brings the derive macro and its parser into every
  build. Most programs that use serde name it somewhere, and naming it once more costs a word. The price is that a
  program which used it without asking gets a compiler error that names the missing trait.
- **No downloads.** hifitime can fetch the list of leap seconds and the table of UT1. That needs a web client, and a
  library that counts time should not open connections. The functions that read the same files from disk or from
  memory are here.
- **Errors instead of panics for text.** Where hifitime panics on a text, there is no result to be compatible with.
- **One sine.** ET, TDB and TCB need a sine. hifitime takes the platform's with `std` and that of `libm` without, and these
  differ in the last bit for about one argument in 25. leaptick has one of its own, so a result does not depend on where
  the program runs.
- **No clock in a browser.** `Epoch::now()` on `wasm32-unknown-unknown` is an error, because asking the browser needs
  two more packages. The page knows the time and can pass it in with `from_unix_milliseconds`.
