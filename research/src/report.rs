//! Only compare matching raw series. Never trust precomputed summaries or render raw HTML.
use super::{Fallible, Run, fresh};
use serde::Serialize;
use serde_json::json;
use std::{collections::BTreeMap, fs, io::Read, path::Path};

fn store(out: &Path, raw: &impl Serialize, stats: &impl Serialize) -> Fallible<()> {
    let data = json!({"raw":raw, "summary":stats})
        .to_string()
        .replace('&', "\\u0026")
        .replace('<', "\\u003c");
    let html = include_str!("report.html").replace("@@DATA@@", &data);
    let bytes = serde_json::to_vec_pretty(raw).map_err(|e| e.to_string())?;
    let json = serde_json::to_vec_pretty(stats).map_err(|e| e.to_string())?;
    for (name, contents) in [
        ("raw.json", bytes),
        ("summary.json", json),
        ("index.html", html.into_bytes()),
    ] {
        fs::write(out.join(name), contents).map_err(|e| e.to_string())?;
    }
    println!("Open {}", out.join("index.html").display());
    Ok(())
}

pub fn write(out: &Path, run: &Run) -> Fallible<()> {
    store(out, run, &run.summary()?)
}

fn read(directory: &str) -> Fallible<Run> {
    let mut bytes = Vec::new();
    const LIMIT: u64 = 32 * 1024 * 1024;
    fs::File::open(Path::new(directory).join("raw.json"))
        .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("Raw report exceeds 32 MiB".into());
    }
    let run: Run = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let hex = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit());
    if run.version != 1
        || run.working_tree.as_deref() != Some("")
        || !run
            .revision
            .as_deref()
            .is_some_and(|s| matches!(s.len(), 40 | 64) && hex(s))
        || run.fixture.len() != 64
        || !hex(&run.fixture)
        || run.samples.is_empty()
        || run.warmups == 0
        || !run.environment.identified()
    {
        return Err("Need clean, identified v1 runs with warm-ups".into());
    }
    let mut series = BTreeMap::new();
    for item in &run.samples {
        let (state, artifact, ops, round) =
            series
                .entry(&item.name)
                .or_insert((&item.state, &item.artifact, item.operations, 0));
        if item.ns == 0
            || *ops == 0
            || item.operations != *ops
            || *round != item.round
            || item.state.len() != 64
            || !hex(&item.state)
            || *state != &item.state
            || *artifact != &item.artifact
            || item.name.is_empty()
        {
            return Err(format!(
                "Inconsistent sample in {} round {}",
                item.name, item.round
            ));
        }
        *round += 1;
    }
    Ok(run)
}

pub fn compare(before: &str, after: &str, dest: &str) -> Fallible<()> {
    let a = read(before)?;
    let b = read(after)?;
    if a.environment != b.environment
        || a.warmups != b.warmups
        || a.fixture != b.fixture
        || a.unavailable != b.unavailable
        || a.samples.len() != b.samples.len()
    {
        return Err("Environments, sample counts or inputs differ".into());
    }
    for (x, y) in a.samples.iter().zip(&b.samples) {
        if x.name != y.name
            || x.round != y.round
            || x.operations != y.operations
            || x.state != y.state
            || x.artifact != y.artifact
        {
            return Err(format!(
                "Mismatched workload or result at {} round {}",
                x.name, x.round
            ));
        }
    }
    let baseline = a.summary()?;
    let candidate = b.summary()?;
    let change_percent: BTreeMap<_, _> = baseline
        .iter()
        .map(|(key, old)| (key, 100. * (candidate[key].median / old.median - 1.)))
        .collect();
    let stats = json!({"baseline":baseline,"candidate":candidate,"change_percent":change_percent});
    store(fresh(dest)?, &[a, b], &stats)
}
