use std::path::PathBuf;
use std::process::Command;
use vergen_gitcl::{BuildBuilder, Emitter, GitclBuilder};

/// 从 crate 目录往上找 .git（本 crate 位于 <repo>/crates/wx-cli，仓库根在上两级）。
fn git_dir() -> Option<PathBuf> {
    let mut dir = std::env::var("CARGO_MANIFEST_DIR").ok().map(PathBuf::from)?;
    loop {
        let candidate = dir.join(".git");
        if candidate.exists() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 不声明 rerun-if-changed 时 cargo 沿用上次 build 脚本的输出，改完代码重编仍会报出
    // 上一个 commit 的 sha 与日期（本机实测：源码已更新，--version 仍显示旧日期）。
    // HEAD 或暂存区一动就重跑，版本串才跟得上。
    if let Some(git) = git_dir() {
        for rel in [".git/HEAD", ".git/index"] {
            if git.join(rel.trim_start_matches(".git/")).exists() {
                println!("cargo:rerun-if-changed={}", git.join(rel).display());
            }
        }
    }

    let build = BuildBuilder::default()
        .build_date(true)
        .use_local(true)
        .build()?;
    let gitcl = GitclBuilder::default().sha(true).build()?;

    Emitter::default()
        .add_instructions(&build)?
        .add_instructions(&gitcl)?
        .emit()?;

    // vergen 只给最后一次 commit 的 sha：工作区有未提交改动时，两个内容不同的二进制会
    // 报出完全相同的版本串，App 与安装脚本无从分辨。这里额外标记脏树。
    let dirty = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| !l.trim().is_empty()))
        .unwrap_or(false);
    println!(
        "cargo:rustc-env=VERGEN_GIT_DIRTY={}",
        if dirty { 1 } else { 0 }
    );

    Ok(())
}