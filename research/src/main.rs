mod build;
mod host;
#[cfg(feature = "sync")]
mod sync;
const SYNC: &[&str] = if cfg!(feature = "sync") {
    &["sync"]
} else {
    &[]
};
mod report;
#[cfg(feature = "studio")]
mod studio;
#[cfg(feature = "studio")]
use studio::NAMES as STUDIO;
#[cfg(not(feature = "studio"))]
const STUDIO: &[&str] = &[];
mod workloads;
use host::{Counters, Environment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sitterlight_research::{Statistics, summarize};
use std::{collections::BTreeMap, env, fs, path::Path, time::Instant};

type Fallible<T> = Result<T, String>;
type Summary = BTreeMap<String, Statistics>;
const STUDY: &[u8] = include_bytes!("../../fixtures/rowan.sitterlight");

#[derive(Debug, Serialize, Deserialize)]
struct Sample {
    name: String,
    round: usize,
    ns: u64,
    operations: usize,
    state: String,
    counters: Counters,
    bytes: Option<u64>,
    ui_instance_bytes: Option<u64>,
    glyph_bytes: Option<u64>,
    artifact: Option<String>,
}

impl Sample {
    fn new(name: &str, round: usize) -> Self {
        Self {
            name: name.into(),
            round,
            ns: 0,
            operations: 1,
            state: String::new(),
            bytes: None,
            ui_instance_bytes: None,
            glyph_bytes: None,
            artifact: None,
            counters: Counters::default(),
        }
    }
    fn time<T>(&mut self, op: impl FnOnce() -> Fallible<T>) -> Fallible<T> {
        let before = Counters::capture();
        let start = Instant::now();
        let result = op()?;
        self.ns = start.elapsed().as_nanos() as u64;
        self.counters = before.elapsed();
        Ok(result)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Run {
    version: u16,
    revision: Option<String>,
    working_tree: Option<String>,
    environment: Environment,
    project: build::Inventory,
    fixture: String,
    server_binary: Option<String>,
    warmups: usize,
    unavailable: BTreeMap<String, String>,
    samples: Vec<Sample>,
}

fn hash(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut hex = String::new();
    for b in Sha256::digest(bytes) {
        write!(hex, "{b:02x}").unwrap();
    }
    hex
}

impl Run {
    fn summary(&self) -> Fallible<Summary> {
        let mut groups = BTreeMap::<String, Vec<f64>>::new();
        for sample in &self.samples {
            groups
                .entry(sample.name.clone())
                .or_default()
                .push(sample.ns as f64 / sample.operations as f64);
        }
        groups
            .into_iter()
            .map(|(name, data)| Ok((name, summarize(&data)?)))
            .collect()
    }
}

struct Plan {
    dest: String,
    names: Vec<&'static str>,
    count: usize,
    smoke: bool,
    build: bool,
}
impl Plan {
    fn parse(args: &[String]) -> Fallible<Self> {
        let (dest, flags) = args
            .split_first()
            .ok_or("Choose a fresh output directory")?;
        let mut smoke = false;
        let mut count = None;
        let mut only = None;
        let mut rest = flags.iter();
        while let Some(flag) = rest.next() {
            match flag.as_str() {
                "--smoke" if !smoke => smoke = true,
                "--samples" if count.is_none() => {
                    count = Some(
                        rest.next()
                            .ok_or("Expected count")?
                            .parse::<usize>()
                            .map_err(|_| "Invalid count")?,
                    )
                }
                "--only" if only.is_none() => only = Some(rest.next().ok_or("Expected workload")?),
                _ => return Err(format!("Unexpected option {flag}")),
            }
        }
        if smoke && count.is_some() {
            return Err("Smoke runs always use three samples".into());
        }
        let count = count.unwrap_or(if smoke { 3 } else { 20 });
        if !(2..=1000).contains(&count) {
            return Err("Use 2 to 1000 samples".into());
        }
        let names: Vec<_> = workloads::CORE
            .iter()
            .chain(STUDIO)
            .chain(SYNC)
            .copied()
            .filter(|name| only.is_none_or(|key| key == name))
            .collect();
        let build = !smoke && only.is_none_or(|k| k == "build");
        if names.is_empty() && !build {
            return Err("Unknown workload".into());
        }
        Ok(Self {
            dest: dest.clone(),
            names,
            count,
            smoke,
            build,
        })
    }
}

fn fresh(dest: &str) -> Fallible<&Path> {
    let out = Path::new(dest);
    fs::create_dir_all(out.parent().ok_or("Expected an output directory")?)
        .map_err(|e| e.to_string())?;
    fs::create_dir(out).map_err(|e| format!("Need an unused output directory: {e}"))?;
    Ok(out)
}
fn run(mut plan: Plan) -> Fallible<()> {
    let (revision, working_tree) = host::revisions();
    let out = fresh(&plan.dest)?;
    let study = storage::decode(STUDY)?;
    let mut run = Run {
        version: 1,
        revision,
        working_tree,
        environment: host::environment(plan.smoke),
        project: build::inventory(),
        fixture: hash(STUDY),
        server_binary: None,
        warmups: if plan.smoke { 1 } else { 2 },
        samples: Vec::new(),
        unavailable: BTreeMap::new(),
    };
    #[cfg(feature = "studio")]
    let mut studio =
        studio::Studio::start(&mut plan.names, &mut run.environment, &mut run.unavailable)?;
    #[cfg(feature = "sync")]
    if plan.names.len() > 1 && env::var_os("SITTERLIGHT_BENCH_SERVER").is_none() {
        plan.names.retain(|name| *name != "sync");
        run.unavailable
            .insert("sync".into(), "No service binary configured".into());
    }
    #[cfg(feature = "sync")]
    let binary = if plan.names.contains(&"sync") {
        let path = env::var_os("SITTERLIGHT_BENCH_SERVER")
            .ok_or("Use scripts/measure.sh for the local service")?;
        let path = fs::canonicalize(path).map_err(|e| e.to_string())?;
        run.server_binary = Some(hash(&fs::read(&path).map_err(|e| e.to_string())?));
        Some(path)
    } else {
        None
    };
    let mut expected = BTreeMap::new();
    for pass in 0..plan.count + run.warmups {
        if plan.names.is_empty() {
            break;
        }
        let round = pass.saturating_sub(run.warmups);
        for &name in &plan.names {
            let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
            let row = match name {
                #[cfg(feature = "sync")]
                "sync" => sync::measure(
                    binary.as_deref().ok_or("Missing server binary")?,
                    scratch.path(),
                    round,
                    &study.fingerprint(),
                )?,
                #[cfg(feature = "studio")]
                n if STUDIO.contains(&n) => studio.measure(name, round)?,
                _ => workloads::measure(name, &study, scratch.path(), round)?,
            };
            let key = match name {
                "command" => "edit",
                "load" | "save" | "startup" | "encode" | "render" | "resize" | "first-frame"
                | "mesh" | "export" | "sync" => "replay",
                "full" => "input",
                _ => name,
            };
            let prior = expected.entry(key).or_insert_with(|| row.state.clone());
            if prior != &row.state {
                return Err(format!("Outcome mismatch for {name} at pass {pass}"));
            }
            if pass >= run.warmups {
                run.samples.push(row);
            }
        }
        plan.names.rotate_left(1);
    }
    if plan.build {
        run.samples.extend(build::measure(
            plan.count.min(3),
            run.warmups,
            &study.fingerprint(),
        )?);
    }
    report::write(out, &run)
}

fn main() -> Fallible<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--probe"] {
        println!("{}", storage::decode(STUDY)?.fingerprint());
        return Ok(());
    }
    if args.first().is_some_and(|s| s == "compare") {
        let [_, a, b, out] = args.as_slice() else {
            return Err("Use compare BASELINE CANDIDATE DEST".into());
        };
        return report::compare(a, b, out);
    }
    run(Plan::parse(&args)?)
}
