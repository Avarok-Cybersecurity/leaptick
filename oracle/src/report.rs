//! Counts what was compared and keeps the first differences of each kind.
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Default)]
pub struct Report {
    compared: BTreeMap<String, u64>,
    differs: BTreeMap<String, (u64, Vec<String>)>,
    named: BTreeMap<&'static str, (u64, String)>,
}

impl Report {
    /// Runs both and compares the results; panics are results too, with their texts.
    pub fn same<T: PartialEq + Debug>(
        &mut self,
        what: &str,
        input: &dyn Debug,
        ours: impl FnOnce() -> T,
        theirs: impl FnOnce() -> T,
    ) {
        let (ours, theirs) = (caught(ours), caught(theirs));
        *self.compared.entry(what.into()).or_default() += 1;
        if ours != theirs {
            let (count, examples) = self.differs.entry(what.into()).or_default();
            *count += 1;
            if examples.len() < 4 {
                examples.push(format!("{input:?}\n      ours   {ours:?}\n      theirs {theirs:?}"));
            }
        }
    }

    /// [`Report::same`] for reading text. That hifitime panics where leaptick has an error is the
    /// one difference that is named.
    pub fn same_reading<T: PartialEq + Debug>(
        &mut self,
        what: &str,
        input: &dyn Debug,
        ours: impl FnOnce() -> Result<T, String>,
        theirs: impl FnOnce() -> Result<T, String>,
    ) {
        match (caught(ours), caught(theirs)) {
            (Ok(Err(_)), Err(_)) => {
                self.named("a text that makes hifitime panic: an error here", || {
                    format!("{what}: {input:?}")
                });
            }
            (ours, theirs) => self.same(what, input, || ours, || theirs),
        }
    }

    /// Counts one of the differences that docs/COMPAT.md names.
    pub fn named(&mut self, which: &'static str, example: impl FnOnce() -> String) {
        let (count, _) = self.named.entry(which).or_insert_with(|| (0, example()));
        *count += 1;
    }

    pub fn compared(&mut self, what: &str) {
        *self.compared.entry(what.into()).or_default() += 1;
    }

    /// Prints everything; true if nothing differed but what is named.
    pub fn finish(&self) -> bool {
        let total: u64 = self.compared.values().sum();
        for (what, count) in &self.compared {
            let wrong = self.differs.get(what).map_or(0, |(count, _)| *count);
            println!("{count:>10} compared {wrong:>8} differ  {what}");
        }
        for (which, (count, example)) in &self.named {
            println!("named difference, {count} times: {which}\n      e.g. {example}");
        }
        for (what, (_, examples)) in &self.differs {
            println!("\n{what}");
            examples.iter().for_each(|example| println!("   {example}"));
        }
        let wrong: u64 = self.differs.values().map(|(count, _)| count).sum();
        println!("\n{total} comparisons, {wrong} differences");
        wrong == 0
    }
}

fn caught<T>(run: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|payload| {
        payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(ToString::to_string))
            .unwrap_or_else(|| "a panic without text".into())
    })
}
