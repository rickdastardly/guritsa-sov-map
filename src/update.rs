//! Self-update. Every hour (and at start-up) the app asks GitHub for the latest release of
//! rickdastardly/guritsa-sov-map; the "Update now" button in the top bar asks straight away.
//! Only when that release is newer does it offer to download the
//! new .exe; the download must match the release's SHA256SUMS.txt, then the app swaps
//! itself in place (Windows lets a running .exe be renamed) and restarts. The old copy is
//! deleted on the next start, so nothing piles up on disk. If GitHub can't be reached, it falls
//! back to the small app/latest.json file on gurista.co.uk.
use sha2::{Digest, Sha256};
use std::io::Read;
use std::time::Duration;

pub const GITHUB_LATEST: &str = "https://api.github.com/repos/rickdastardly/guritsa-sov-map/releases/latest";
pub const LATEST: &str = "https://gurista.co.uk/sov-map/app/latest.json";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub struct Release { pub version: String, pub url: String, pub size: u64, pub notes: String, pub sha256: Option<String> }

#[derive(Debug)]
pub enum UpdMsg { Available(Release), Progress(f32), Failed(String), Ready, UpToDate, CheckFailed }

pub fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| -> Vec<u64> { s.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect() };
    let (a, b) = (p(a), p(b));
    for k in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(k).copied().unwrap_or(0), b.get(k).copied().unwrap_or(0));
        if x != y { return x > y; }
    }
    false
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).user_agent(concat!("GuristaSovMap-desktop/", env!("CARGO_PKG_VERSION"))).build()
}

/// Remove the copy left behind by the last update.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() { let _ = std::fs::remove_file(exe.with_extension("old")); let _ = std::fs::remove_file(exe.with_extension("new")); }
}

/// Self-update only exists for the Windows build (releases are published as a Windows .exe).
pub const SELF_UPDATE: bool = cfg!(windows);

/// The newest release: GitHub first, the gurista.co.uk copy if GitHub can't be reached.
fn latest(a: &ureq::Agent) -> Option<Release> { from_github(a).or_else(|| from_site(a)) }

pub fn spawn_checker(tx: impl Fn(UpdMsg) + Send + 'static) {
    if !SELF_UPDATE { return; }
    std::thread::spawn(move || {
        let a = agent();
        loop {
            if let Some(r) = latest(&a) {
                if newer(&r.version, VERSION) { tx(UpdMsg::Available(r)); }
            }
            // One small request an hour (GitHub allows 60 an hour per address without signing in).
            std::thread::sleep(Duration::from_secs(3600));
        }
    });
}

/// "Update now" in the top bar: ask right away. Answers Available, UpToDate or CheckFailed.
pub fn check_now(tx: impl Fn(UpdMsg) + Send + 'static) {
    if !SELF_UPDATE { tx(UpdMsg::Failed("self-update is only available on Windows".into())); return; }
    std::thread::spawn(move || {
        tx(match latest(&agent()) {
            Some(r) if newer(&r.version, VERSION) => UpdMsg::Available(r),
            Some(_) => UpdMsg::UpToDate,
            None => UpdMsg::CheckFailed,
        });
    });
}

fn get_text(a: &ureq::Agent, url: &str) -> Option<String> {
    a.get(url).set("Accept", "application/vnd.github+json").call().ok().and_then(|r| r.into_string().ok())
}

fn get_json(a: &ureq::Agent, url: &str) -> Option<serde_json::Value> {
    get_text(a, url).and_then(|s| serde_json::from_str(&s).ok())
}

fn from_github(a: &ureq::Agent) -> Option<Release> {
    github_release(&get_json(a, GITHUB_LATEST)?, |u| get_text(a, u))
}

/// A GitHub release: its portable GuristaSovMap-<version>.exe and, from SHA256SUMS.txt, its hash.
fn github_release(v: &serde_json::Value, fetch: impl Fn(&str) -> Option<String>) -> Option<Release> {
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) { return None; }
    let version = v["tag_name"].as_str()?.trim_start_matches('v').to_owned();
    let exe_name = format!("GuristaSovMap-{version}.exe");
    let assets = v["assets"].as_array()?;
    let asset = |name: &str| assets.iter().find(|x| x["name"].as_str() == Some(name));
    let exe = asset(&exe_name)?;
    let sha256 = asset("SHA256SUMS.txt")
        .and_then(|s| s["browser_download_url"].as_str())
        .and_then(|u| fetch(u))
        .and_then(|sums| sum_for(&sums, &exe_name));
    let notes = v["body"].as_str().unwrap_or("").lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .find(|l| !l.is_empty()).unwrap_or("").to_owned();
    Some(Release { version, url: exe["browser_download_url"].as_str()?.to_owned(), size: exe["size"].as_u64().unwrap_or(0), notes, sha256 })
}

/// Fallback: the small latest.json on gurista.co.uk.
fn from_site(a: &ureq::Agent) -> Option<Release> {
    let v = get_json(a, LATEST)?;
    let version = v["version"].as_str().unwrap_or("").to_owned();
    if version.is_empty() { return None; }
    let url = v["exe"].as_str().map(|e| if e.starts_with("http") { e.to_owned() } else { format!("https://gurista.co.uk/sov-map/app/{e}") })?;
    Some(Release { version, url, size: v["size"].as_u64().unwrap_or(0), notes: v["notes"].as_str().unwrap_or("").to_owned(), sha256: v["sha256"].as_str().map(|s| s.to_lowercase()) })
}

/// The hash for `file` in a `sha256sum`-style list ("<hash>  <file>" per line).
fn sum_for(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let (h, f) = (it.next()?, it.next()?.trim_start_matches('*'));
        (f == file && h.len() == 64).then(|| h.to_lowercase())
    })
}

/// Download and swap in the new exe. Sends Ready when the app should restart.
pub fn install(r: Release, tx: impl Fn(UpdMsg) + Send + 'static) {
    // Guard against ever replacing a non-Windows binary with the downloaded .exe.
    if !cfg!(windows) { tx(UpdMsg::Failed("self-update is only available on Windows".into())); return; }
    std::thread::spawn(move || {
        let res = (|| -> Result<(), String> {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let resp = agent().get(&r.url).call().map_err(|e| e.to_string())?;
            let total = resp.header("Content-Length").and_then(|s| s.parse::<u64>().ok()).unwrap_or(r.size).max(1);
            let mut rd = resp.into_reader().take(200 * 1024 * 1024);
            let mut buf = Vec::with_capacity(total as usize);
            let mut chunk = vec![0u8; 64 * 1024];
            loop {
                let n = rd.read(&mut chunk).map_err(|e| e.to_string())?;
                if n == 0 { break; }
                buf.extend_from_slice(&chunk[..n]);
                tx(UpdMsg::Progress(buf.len() as f32 / total as f32));
            }
            if r.size > 0 && buf.len() as u64 != r.size { return Err(format!("download incomplete ({} of {} bytes)", buf.len(), r.size)); }
            if buf.len() < 1_000_000 || &buf[0..2] != b"MZ" { return Err("download isn't a Windows program".into()); }
            // Never install a download that can't be checked against the release's published hash.
            let want = r.sha256.as_deref().ok_or("this release has no checksum for the app, so it can't be checked")?;
            let got: String = Sha256::digest(&buf).iter().map(|b| format!("{b:02x}")).collect();
            if got != want { return Err("download doesn't match the release checksum".into()); }
            let new = exe.with_extension("new");
            let old = exe.with_extension("old");
            std::fs::write(&new, &buf).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&old);
            std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
            if let Err(e) = std::fs::rename(&new, &exe) { let _ = std::fs::rename(&old, &exe); return Err(e.to_string()); }
            Ok(())
        })();
        tx(match res { Ok(()) => UpdMsg::Ready, Err(e) => UpdMsg::Failed(e) });
    });
}

pub fn restart() -> ! {
    if let Ok(exe) = std::env::current_exe() { let _ = std::process::Command::new(exe).spawn(); }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    #[test]
    fn sums() {
        let s = "6d58  GuristaSovMap-0.2.5.exe\n6d5839fa98d65ef8f57a1c692d38e1c75ecda58c4f0cced8e9e694d6cdc8d685  GuristaSovMap-0.2.5.exe\n";
        assert_eq!(super::sum_for(s, "GuristaSovMap-0.2.5.exe").as_deref(), Some("6d5839fa98d65ef8f57a1c692d38e1c75ecda58c4f0cced8e9e694d6cdc8d685"));
        assert_eq!(super::sum_for(s, "GuristaSovMap-Setup-0.2.5.exe"), None);
    }
    #[test]
    fn versions() { assert!(super::newer("0.2.1", "0.2.0")); assert!(super::newer("0.10.0", "0.9.9")); assert!(!super::newer("0.2.1", "0.2.1")); assert!(!super::newer("0.2.0", "0.2.1")); }
}
