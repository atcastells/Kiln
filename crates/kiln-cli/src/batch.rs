//! A batch: several assets built, verified and published in one run. Builds
//! and verifications run side by side; publishing imports into Godot once.

use kiln_core::Spec;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The ids that `patterns` name: exact ids or globs with `*`, sorted and
/// without repeats. A pattern that names nothing, or a recipe asset, is an
/// error and nothing is done.
pub fn select(specs: &[Spec], patterns: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for p in patterns.iter().map(|p| p.trim()) {
        let found: Vec<&Spec> = specs.iter().filter(|s| glob(p, &s.asset.id)).collect();
        if p.is_empty() || found.is_empty() {
            return Err(format!("«{p}» no nombra ninguna ficha"));
        }
        if let Some(s) = found.iter().find(|s| s.generator.is_some()) {
            return Err(format!(
                "«{}» es una receta: se genera con `kiln generate`, no en una tanda",
                s.asset.id
            ));
        }
        out.extend(found.iter().map(|s| s.asset.id.clone()));
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Whether `id` matches `pattern`, where `*` stands for any run of characters.
fn glob(pattern: &str, id: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == id;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !id.starts_with(first) || id.len() < first.len() + last.len() || !id.ends_with(last) {
        return false;
    }
    let mut rest = &id[first.len()..id.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

/// How many assets run at once: `[tools] jobs`, or half the cores.
pub fn default_jobs(cfg: &kiln_core::Config) -> usize {
    cfg.tools.jobs.unwrap_or_else(|| {
        std::thread::available_parallelism().map_or(2, |n| n.get() / 2)
    }).max(1)
}

/// Runs `f` on every item, at most `jobs` at a time; the answers keep the
/// order of `items`. One that fails does not stop the others.
pub fn run_pool<T: Sync, R: Send>(items: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let answers: Mutex<Vec<Option<R>>> = Mutex::new(items.iter().map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..jobs.clamp(1, items.len().max(1)) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(item) = items.get(i) else { break };
                    let r = f(item);
                    answers.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(r);
                }
            });
        }
    });
    answers
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .map(|r| r.expect("every item is run"))
        .collect()
}

/// What became of one asset of the batch.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Outcome {
    pub asset: String,
    /// The last step it reached: build, verify or publish.
    pub step: String,
    pub error: Option<String>,
}

/// Which steps a batch takes, in this order.
#[derive(Debug, Clone, Copy)]
pub struct Steps {
    pub build: bool,
    pub verify: bool,
    pub publish: bool,
}

impl Steps {
    pub fn parse(text: &str) -> Result<Steps, String> {
        let mut s = Steps { build: false, verify: false, publish: false };
        for w in text.split(',').map(str::trim) {
            match w {
                "build" => s.build = true,
                "verify" => s.verify = true,
                "publish" => s.publish = true,
                _ => return Err(format!("paso desconocido «{w}»: build, verify o publish")),
            }
        }
        Ok(s)
    }
}

/// Builds, verifies and publishes the assets `patterns` name. An error is
/// returned only when the batch cannot start or a piece shared by several
/// of them cannot be built; otherwise each asset has its outcome.
pub fn run(
    project: &Path,
    config_file: Option<&Path>,
    patterns: &[String],
    steps: Steps,
    jobs: Option<usize>,
    say: &(dyn Fn(String) + Sync),
) -> Result<Vec<Outcome>, String> {
    let cfg = crate::production::config(project, config_file)?;
    let cat = crate::load(project, config_file)?;
    let ids = select(&cat.specs, patterns)?;
    let jobs = jobs.unwrap_or_else(|| default_jobs(&cfg)).max(1);
    say(format!("Tanda de {} piezas, {jobs} a la vez", ids.len()));
    let mut out: Vec<Outcome> = ids
        .iter()
        .map(|id| Outcome { asset: id.clone(), step: String::new(), error: None })
        .collect();
    let step = |out: &mut Vec<Outcome>, name: &str, answers: Vec<(String, Result<(), String>)>| {
        for (id, r) in answers {
            if let Some(o) = out.iter_mut().find(|o| o.asset == id) {
                o.step = name.into();
                o.error = r.err();
            }
        }
    };
    let pending = |out: &[Outcome]| -> Vec<String> {
        out.iter().filter(|o| o.error.is_none()).map(|o| o.asset.clone()).collect()
    };
    // the ones others are made of are built first, one by one; the rest
    // are built and verified side by side, each verified as soon as it is built
    let alone = if steps.build { build_shared(project, config_file, &ids, jobs, say)? } else { Vec::new() };
    let answers = run_pool(&ids, jobs, |id| {
        let tell = |l: String| say(format!("{id}: {l}"));
        let mut reached = "";
        if alone.contains(id) {
            reached = "build";
            if let Err(e) = crate::production::build_one(project, config_file, id, tell) {
                return (id.clone(), reached, Err(e));
            }
        } else if steps.build {
            reached = "build";
        }
        if steps.verify {
            reached = "verify";
            if let Err(e) = crate::verify::verify_asset(project, config_file, id, tell) {
                return (id.clone(), reached, Err(e));
            }
        }
        (id.clone(), reached, Ok(()))
    });
    for (id, reached, r) in answers.into_iter().filter(|(_, reached, _)| !reached.is_empty()) {
        step(&mut out, reached, vec![(id, r)]);
    }
    if steps.publish {
        let mut said = |l: String| say(l);
        let answers = crate::ops::publish::publish_many(project, config_file, &pending(&out), &mut said)?;
        step(&mut out, "publish", answers.into_iter().map(|(id, r)| (id, r.map(|_| ()))).collect());
    }
    Ok(out)
}

/// Before the batch builds side by side: the `.blend` sources it uses are
/// exported once, and the assets several of `ids` are made of are built
/// one by one when they need it. Answers the ids left to build, which share
/// nothing that is still to be written.
fn build_shared(
    project: &Path,
    config_file: Option<&Path>,
    ids: &[String],
    jobs: usize,
    say: &(dyn Fn(String) + Sync),
) -> Result<Vec<String>, String> {
    let cfg = crate::production::config(project, config_file)?;
    let cat = crate::load(project, config_file)?;
    let mut shared: Vec<String> = Vec::new();
    for id in ids {
        for c in kiln_core::spec::order(&cat.specs, id)?.into_iter().rev().skip(1).rev() {
            if !shared.contains(&c) {
                shared.push(c);
            }
        }
    }
    // a body the batch also builds is ready before its pieces are verified on it
    for s in cat.specs.iter().filter(|s| ids.contains(&s.asset.id)) {
        for body in s.piece.iter().flat_map(|p| p.on.iter()) {
            if ids.contains(body) && !shared.contains(body) {
                shared.push(body.clone());
            }
        }
    }
    let used: Vec<String> = cat
        .specs
        .iter()
        .filter(|s| ids.contains(&s.asset.id) || shared.contains(&s.asset.id))
        .flat_map(|s| s.parts.iter().filter_map(|p| p.source.from.clone()))
        .collect();
    let mut said = |l: String| say(l);
    crate::production::export_blends_at_once(project, &cfg, &cat, Some(&used), jobs, &mut said)?;
    let cat = crate::load(project, config_file)?;
    let mut rebuilt: Vec<&str> = Vec::new();
    for c in &shared {
        // one the batch names is built whatever its state, as `kiln build` does
        if ids.contains(c) || crate::production::needs_build(project, &cfg, &cat, c, &rebuilt) {
            say(format!("Antes, «{c}», que forma parte de la tanda"));
            crate::production::build_one(project, config_file, c, &mut said)
                .map_err(|e| format!("no se pudo montar «{c}», que forma parte de la tanda: {e}"))?;
            rebuilt.push(c);
        }
    }
    Ok(ids.iter().filter(|id| !shared.contains(id)).cloned().collect())
}

/// The outcome as a table, one asset per line.
pub fn table(out: &[Outcome]) -> String {
    let w = out.iter().map(|o| o.asset.len()).max().unwrap_or(0);
    out.iter()
        .map(|o| {
            let first = o.error.as_deref().map(|e| e.lines().next().unwrap_or(""));
            format!(
                "{:<w$}  {:<8} {}",
                o.asset,
                o.step,
                first.map_or("ok".to_string(), |e| format!("falla: {e}"))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: &str, recipe: bool) -> Spec {
        let generator = if recipe { "\n[generator]\nseed = 1\n" } else { "" };
        toml::from_str(&format!("[asset]\nid = \"{id}\"\nname = \"{id}\"\n{generator}")).unwrap()
    }

    #[test]
    fn select_names_ids_and_globs() {
        let specs = [spec("hair_a", false), spec("hair_b", false), spec("cap", false), spec("rock", true)];
        let s = |p: &[&str]| select(&specs, &p.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        let ok = |v: &[&str]| Ok(v.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(s(&["cap"]), ok(&["cap"]));
        assert_eq!(s(&["hair_*", "cap", "hair_a"]), ok(&["cap", "hair_a", "hair_b"]));
        assert_eq!(s(&["*_b"]), ok(&["hair_b"]));
        assert!(s(&["boot*"]).unwrap_err().contains("no nombra"));
        assert!(s(&[""]).is_err());
        assert!(s(&["r*"]).unwrap_err().contains("receta"));
    }

    #[test]
    fn pool_runs_at_most_n_and_keeps_going() {
        let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let items: Vec<u32> = (0..8).collect();
        let got = run_pool(&items, 2, |i| {
            let n = now.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(n, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(20));
            now.fetch_sub(1, Ordering::SeqCst);
            if *i == 3 { Err(*i) } else { Ok(*i) }
        });
        assert_eq!(most.load(Ordering::SeqCst), 2, "two at once, never more");
        assert_eq!(got.iter().filter(|r| r.is_ok()).count(), 7);
        assert_eq!(got[3], Err(3));
    }
}
