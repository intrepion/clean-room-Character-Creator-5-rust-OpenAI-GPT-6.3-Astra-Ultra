use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, process::Command};

pub fn command(exe: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(exe)
        .current_dir(root())
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (label, value) = line.split_once(':')?;
        (key == label.trim()).then(|| value.trim().to_owned())
    })
}

fn power() -> Option<String> {
    let ac = fs::read_dir("/sys/class/power_supply")
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let ty = fs::read_to_string(entry.path().join("type")).ok()?;
            if ty.trim() != "Mains" {
                return None;
            }
            Some(fs::read_to_string(entry.path().join("online")).ok()?.trim() == "1")
        })
        .max()?;
    let governor =
        fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor").ok()?;
    Some(format!("governor={} mains={ac}", governor.trim()))
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Environment {
    os: String,
    architecture: String,
    cpu: Option<String>,
    parallelism: Option<usize>,
    pub gpu: Option<String>,
    pub resolution: Option<[u32; 2]>,
    pub vsync: Option<bool>,
    profile: String,
    flags: BTreeMap<String, String>,
    rustc: Option<String>,
    cargo: Option<String>,
    power: Option<String>,
    ticks_per_second: Option<u64>,
    pub class: String,
}
pub fn environment(smoke: bool) -> Environment {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| field(&text, "model name"))
        .or_else(|| command("sysctl", &["-n", "machdep.cpu.brand_string"]))
        .or_else(|| env::var("PROCESSOR_IDENTIFIER").ok());
    let class = match (smoke, env::var_os("GITHUB_ACTIONS").is_some()) {
        (true, true) => "hosted-smoke",
        (true, false) => "local-smoke",
        (false, true) => "hosted",
        (false, false) => "local",
    };
    let mut flags = BTreeMap::new();
    for var in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_TARGET",
        "CARGO_BUILD_JOBS",
        "CARGO_INCREMENTAL",
        "CARGO_PROFILE_RELEASE_LTO",
        "CARGO_PROFILE_RELEASE_OPT_LEVEL",
        "WGPU_BACKEND",
    ] {
        if let Ok(value) = env::var(var) {
            flags.insert(var.to_owned(), value);
        }
    }
    Environment {
        os: command("uname", &["-sr"]).unwrap_or_else(|| env::consts::OS.to_owned()),
        architecture: env::consts::ARCH.to_owned(),
        cpu,
        parallelism: std::thread::available_parallelism().ok().map(usize::from),
        gpu: None,
        resolution: None,
        vsync: None,
        profile: if cfg!(debug_assertions) {
            "development"
        } else {
            "release"
        }
        .into(),
        flags,
        rustc: command("rustc", &["-Vv"]),
        cargo: command("cargo", &["-V"]),
        power: power(),
        ticks_per_second: command("getconf", &["CLK_TCK"]).and_then(|n| n.parse().ok()),
        class: class.into(),
    }
}

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Counters {
    cpu_ticks: Option<u64>,
    rss_kib: Option<u64>,
    read_bytes: Option<u64>,
    written_bytes: Option<u64>,
}

impl Counters {
    pub fn capture() -> Self {
        let stat = fs::read_to_string("/proc/self/stat").unwrap_or_default();
        let cpu_ticks = stat.rsplit_once(") ").and_then(|(_, rest)| {
            let mut fields = rest.split_whitespace().skip(11);
            Some(fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?)
        });
        let rss_kib = field(
            &fs::read_to_string("/proc/self/status").unwrap_or_default(),
            "VmRSS",
        )
        .and_then(|s| s.split_whitespace().next()?.parse().ok());
        let io = fs::read_to_string("/proc/self/io").unwrap_or_default();
        Self {
            cpu_ticks,
            rss_kib,
            read_bytes: field(&io, "read_bytes").and_then(|s| s.parse().ok()),
            written_bytes: field(&io, "write_bytes").and_then(|s| s.parse().ok()),
        }
    }
    pub fn elapsed(&self) -> Self {
        let now = Self::capture();
        let difference = |finish: Option<u64>, start: Option<u64>| finish?.checked_sub(start?);
        Self {
            cpu_ticks: difference(now.cpu_ticks, self.cpu_ticks),
            read_bytes: difference(now.read_bytes, self.read_bytes),
            written_bytes: difference(now.written_bytes, self.written_bytes),
            rss_kib: now.rss_kib,
        }
    }
}

pub fn revisions() -> (Option<String>, Option<String>) {
    let rev = command("git", &["rev-parse", "HEAD"]);
    let dirty = command(
        "git",
        &[
            "status",
            "--porcelain",
            "--untracked-files=normal",
            "--",
            ".",
            ":(exclude)results",
        ],
    );
    (rev, dirty)
}

pub fn root() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
}

impl Environment {
    pub fn identified(&self) -> bool {
        self.cpu.is_some() && self.rustc.is_some() && self.cargo.is_some()
    }
}
